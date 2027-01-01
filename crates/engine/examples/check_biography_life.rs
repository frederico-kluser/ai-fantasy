//! VIV-02. One resident's durable facts and selective memory under Metal.
use hermeneutic_core::{
    LocalGpu, Refusal,
    biography::{Error, Filter, Query, Role, Row},
    recall::{CueV1, HistoryError, MemoryError, PersonalHistory, Recall, Topic},
    society::SocietyError,
};
use std::{
    ffi::OsStr,
    io::{self, Read, Write},
    process::{Command, Stdio},
};

#[path = "check_biography_life/fixture.rs"]
mod fixture;

const DAY: u32 = 86400;

struct Proof<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn query(filter: Filter, day: u32) -> Query {
    let as_of = day * DAY;
    Query {
        filter,
        from: 0,
        until: as_of + 1,
        as_of,
        limit: 64,
    }
}

fn events(rows: &[Row]) -> Vec<u32> {
    rows.iter().map(|row| row.origin.unwrap().event).collect()
}

impl Proof<'_> {
    fn recall(&self, life: &PersonalHistory, topic: Topic, person: Option<u32>) -> Recall {
        let as_of = life.book().journal().latest().clock.now as u32;
        let cue = CueV1 {
            as_of,
            topic,
            person,
            place: None,
            commitment: None,
            limit: 2,
        };
        life.inspect(self.gpu, cue, self.width).unwrap()
    }

    fn debt(&self, life: &PersonalHistory) -> Recall {
        self.recall(life, Topic::Debt, Some(74))
    }

    fn rows(&self, life: &PersonalHistory, q: Query) -> Vec<Row> {
        let page = life
            .book()
            .diagnostics(self.gpu, self.width)
            .page(q, None)
            .unwrap();
        assert!(page.next.is_none());
        page.rows
    }

    fn receipt_pages(&self, life: &PersonalHistory, all: Query) {
        let reader = life.book().reader(self.gpu, 7, self.width).unwrap();
        let first = reader.page(all, None).unwrap();
        let end = reader.page(all, first.next.as_ref()).unwrap();
        assert_eq!((first.rows.len(), end.rows.len()), (64, 4));
        assert!(end.next.is_none());
        let mut rows = first.rows.iter().chain(&end.rows);
        assert!(rows.clone().map(|r| r.actor).eq((11..=78).map(Some)));
        assert!(rows.all(|r| r.origin.is_none()));
    }

    fn pages(&self, life: &PersonalHistory) {
        let all = query(Filter::Role(Role::Target, 7), 31);
        let view = life.book().diagnostics(self.gpu, self.width);
        for limit in [63, 64] {
            let q = Query { limit, ..all };
            let first = view.page(q, None).unwrap();
            let end = view.page(q, first.next.as_ref()).unwrap();
            assert!(end.next.is_none());
            assert_eq!(events(&first.rows), (1..=limit).collect::<Vec<_>>());
            assert_eq!(events(&end.rows), (limit + 1..=68).collect::<Vec<_>>());
        }
        self.receipt_pages(life, all);
        let dates = Query {
            from: 15 * DAY,
            until: 17 * DAY,
            ..all
        };
        assert_eq!(events(&self.rows(life, dates)), [64, 65]);
        assert_eq!(
            events(&self.rows(life, query(Filter::Place(42), 31))),
            [64, 65]
        );
        assert_eq!(events(&self.rows(life, query(Filter::Cause(63), 31))), [64]);
        assert_eq!(events(&self.rows(life, query(Filter::Cause(64), 31))), [65]);
        assert_eq!(self.recall(life, Topic::Meal, None).rows[0].episode, 68);
        let width = self.width;
        println!(
            "history width={width} facts=68 receipts=68 episodes=68 pages=63+5,64+4 edge=64>65"
        );
    }

    fn forgotten(&self, life: &PersonalHistory) {
        let before = life.save().unwrap();
        let next = life.book().journal().latest().next;
        let memory = self.debt(life);
        let lost = memory.rows[0];
        assert_eq!(
            (lost.episode, lost.source, lost.reinforcements),
            (64, None, 1)
        );
        assert!(lost.fidelity < 5000);
        assert_eq!(lost.relevance, 5000);
        assert_eq!(
            (memory.rows[1].episode, memory.rows[1].place),
            (65, Some(42))
        );
        for _ in 0..10 {
            let audit = self.rows(life, query(Filter::Cause(63), 31));
            assert_eq!(audit[0].actor, Some(74));
            assert_eq!(self.debt(life), memory);
        }
        assert_eq!(life.book().journal().latest().next, next);
        assert_eq!(life.save().unwrap(), before);
        let width = self.width;
        println!("recall width={width} episode=64 audit=74 source=hidden reads=10 next=equal");
    }

    fn prefix(&self, original: &PersonalHistory, other: &PersonalHistory) {
        let prefix = query(Filter::All, 15);
        let rows = self.rows(original, prefix);
        assert_eq!(events(&rows), (1..=64).collect::<Vec<_>>());
        assert!(rows.iter().all(|row| row.origin.unwrap().branch == 1));
        assert_eq!(self.rows(other, prefix), rows);
    }

    fn sites(&self, original: &PersonalHistory, other: &PersonalHistory) {
        let future = self.rows(other, query(Filter::Cause(64), 16));
        assert_eq!(events(&future), [65]);
        assert_eq!(future[0].origin.unwrap().branch, 2);
        assert_eq!(future[0].place, 77);
        let memory = self.debt(other);
        assert_eq!(
            (memory.rows[0].episode, memory.rows[0].source),
            (64, Some(74))
        );
        assert_eq!(
            (memory.rows[1].episode, memory.rows[1].place),
            (65, Some(77))
        );
        let first = self.rows(original, query(Filter::Cause(64), 31));
        assert_eq!(events(&first), [65]);
        assert_eq!(first[0].origin.unwrap().branch, 1);
        assert_eq!(first[0].place, 42);
    }

    fn fork(&self, original: &PersonalHistory) -> Vec<u8> {
        let before = original.save().unwrap();
        let mut other = original.fork(self.gpu, 2, 6, self.width).unwrap();
        self.prefix(original, &other);
        assert_eq!(self.debt(&other).rows[0].source, Some(74));
        self.alternative(&mut other);
        self.sites(original, &other);
        assert_eq!(original.save().unwrap(), before);
        other.save().unwrap()
    }

    fn check(&self, worker: &OsStr) {
        let mut original = self.original();
        let control = original.save().unwrap();
        self.pages(&original);
        self.forgotten(&original);
        let other = self.fork(&original);
        self.refuse(&mut original);
        assert_eq!(original.save().unwrap(), control);
        let resumed = self.transfer(worker, &control, &other);
        self.resume(&mut original);
        let direct = original.save().unwrap();
        let (first, second) = resumed.split_at(direct.len());
        assert_eq!(first, direct);
        assert_eq!(second, other);
        let width = self.width;
        println!(
            "fork width={width} prefix=64 sites=42,77 excess=refused recovery=equal child=true reopened=2"
        );
    }

    fn transfer(&self, worker: &OsStr, bytes: &[u8], other: &[u8]) -> Vec<u8> {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg(worker)
            .arg(self.width.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        let size = u32::try_from(bytes.len()).unwrap();
        input.write_all(&size.to_le_bytes()).unwrap();
        input.write_all(bytes).unwrap();
        input.write_all(other).unwrap();
        drop(input);
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        result.stdout
    }

    fn child(&self) {
        let mut input = io::stdin().lock();
        let mut size = [0; 4];
        input.read_exact(&mut size).unwrap();
        let mut first = input.by_ref().take(u32::from_le_bytes(size).into());
        let mut life = PersonalHistory::reopen(self.gpu, &mut first, self.width).unwrap();
        assert_eq!(first.limit(), 0);
        self.resume(&mut life);
        let memory = self.debt(&life);
        assert_eq!(
            (memory.rows[0].source, memory.rows[0].reinforcements),
            (None, 1)
        );
        assert_eq!(
            (memory.rows[1].episode, memory.rows[1].reinforcements),
            (65, 1)
        );
        let other = PersonalHistory::reopen(self.gpu, input, self.width).unwrap();
        self.prefix(&life, &other);
        self.sites(&life, &other);
        let mut output = io::stdout().lock();
        output.write_all(&life.save().unwrap()).unwrap();
        output.write_all(&other.save().unwrap()).unwrap();
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let gpu = &LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    if let Some(arg) = args.next() {
        let width = arg.to_str().unwrap().parse().unwrap();
        Proof { gpu, width }.child();
        return;
    }
    for width in [64, 128, 256] {
        Proof { gpu, width }.check(&worker);
    }
}
