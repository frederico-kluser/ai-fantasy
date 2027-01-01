//! The same refusal, with and without a recorded causal link.
use hermeneutic_core::{
    LocalGpu,
    biography::Book,
    loans::Contract,
    routines::Routine,
    rumors::{Rumors, Version},
    scene::Act,
    stories::{Error, Evidence, Finding, Kind, Query, Reply, Session, Sources},
};
#[path = "check_stories/events.rs"]
mod events;
#[path = "check_stories/sale.rs"]
mod sale;

struct Run<'a>(&'a LocalGpu, u32);

fn query(at: u32) -> Query {
    Query {
        from: 0,
        as_of: at,
        prefer: Kind::Refusal,
    }
}

fn kinds(rows: &[Finding]) -> Vec<Kind> {
    rows.iter().map(|r| r.kind).collect()
}

fn check_dispute(all: &[Finding]) {
    let Evidence::Contested { left, right } = all[0].evidence else {
        panic!("opposing claims")
    };
    assert_eq!(
        (left.version, right.version),
        (Version::Missed, Version::Kept)
    );
    assert_eq!((left.speaker, right.speaker), (Some(1), Some(3)));
    assert_eq!(
        (
            left.diagnostics.unwrap().root,
            right.diagnostics.unwrap().root
        ),
        ((1, 60), (3, 61))
    );
}
fn balance(remaining: u32) -> Evidence {
    Evidence::Balance {
        remaining,
        due: 300,
        origin: None,
    }
}

impl Run<'_> {
    fn find(&self, view: Session<'_>, at: u32) -> Vec<Finding> {
        view.find(self.0, query(at), self.1).unwrap()
    }

    fn conflict(&self, s: Sources<'_>, response: &Reply) {
        let admin = s.diagnostics();
        assert_eq!(response.turn().act, Act::Refuse);
        let before = self.find(admin, 321);
        assert_eq!(before[0].context.unwrap().employer, 8);
        assert_eq!(before[0].context, before[1].context);
        assert_eq!(kinds(&before), [Kind::Debt, Kind::Breach]);
        let at = self.find(admin, 322);
        assert_eq!(kinds(&at), [Kind::Refusal, Kind::Debt, Kind::Breach]);
        let Evidence::Refusal {
            cause,
            delta,
            reply,
        } = at[0].evidence
        else {
            panic!("missing chain")
        };
        assert_eq!((at[0].from, at[0].through), (310, 322));
        assert_eq!((at[0].subject, at[0].observer), (7, 9));
        assert_eq!(at[0].context, at[1].context);
        assert_eq!(at[0].context.unwrap().employer, 8);
        assert_eq!(
            (cause.receipt, cause.version, delta),
            (1, Version::Missed, -1200)
        );
        assert_eq!(cause.diagnostics.unwrap().root, (1, 60));
        assert_eq!(reply, Some(response.turn().id));
        let without = response.without_citation();
        assert_eq!(without.turn(), response.turn());
        let control = Sources {
            replies: &[without],
            ..s
        };
        assert_eq!(self.find(control.diagnostics(), 322), at[1..]);
        self.permute(s, response, &at);
        println!(
            "cause width={} heard=310 reply=322 delta=-1200 cited=1 uncited=0",
            self.1
        );
    }

    fn permute(&self, s: Sources<'_>, reply: &Reply, expected: &[Finding]) {
        let mut shuffled = [reply.without_citation(), reply.clone(), reply.clone()];
        let test = Sources {
            replies: &shuffled,
            ..s
        };
        assert_eq!(self.find(test.diagnostics(), 322), expected);
        shuffled.reverse();
        let other = Sources {
            replies: &shuffled,
            ..s
        };
        assert_eq!(self.find(other.diagnostics(), 322), expected);
    }
    fn privacy(&self, s: Sources<'_>, plain: &Book) {
        let control = Sources {
            history: plain,
            ..s
        };
        let full = self.find(s.diagnostics(), 340);
        let job = full[0].context.unwrap();
        assert_eq!((job.employer, job.place, job.event), (8, 1, Some(12)));
        assert!(self.find(control.diagnostics(), 340)[0].context.is_none());
        let left = self.find(s.reader(9).unwrap(), 340);
        let right = self.find(control.reader(9).unwrap(), 340);
        assert_eq!(left, right);
        assert_eq!(format!("{left:?}"), format!("{right:?}"));
        assert_eq!(left.len(), 4);
        assert!(left.iter().all(|r| r.context.is_none()));
        let Evidence::Refusal { cause, reply, .. } = left[0].evidence else {
            panic!("private cause")
        };
        assert_eq!((cause.diagnostics, reply), (None, None));
        let known = self.find(s.reader(9).unwrap(), 500);
        let disclosed = known[0].context.unwrap();
        assert_eq!((disclosed.employer, disclosed.event), (8, None));
        assert_eq!(self.find(s.reader(9).unwrap(), 340), left);
        let buyer = self.find(s.reader(7).unwrap(), 340);
        assert_eq!(kinds(&buyer), [Kind::Debt, Kind::Breach]);
        assert!(self.find(s.reader(2).unwrap(), 340).is_empty());
        assert_eq!(s.reader(u32::MAX).err(), Some(Error::Scope));
        println!(
            "privacy width={} employment=8 authorized=4 buyer=2 stranger=0 private=equal",
            self.1
        );
    }

    fn contest(&self, s: Sources<'_>) {
        let admin = s.diagnostics();
        let early = self.find(admin, 329);
        assert_eq!(early.len(), 3);
        let q = Query {
            prefer: Kind::Contested,
            ..query(330)
        };
        let all = admin.find(self.0, q, self.1).unwrap();
        assert_eq!(
            kinds(&all),
            [Kind::Contested, Kind::Debt, Kind::Breach, Kind::Refusal]
        );
        check_dispute(&all);
        let reader = s.reader(9).unwrap().find(self.0, q, self.1).unwrap();
        let Evidence::Contested { left, right } = reader[0].evidence else {
            panic!("personal dispute")
        };
        assert_eq!((left.diagnostics, right.diagnostics), (None, None));
        assert_eq!((left.receipt, right.receipt), (1, 2));
        let narrow = admin
            .find(self.0, Query { from: 311, ..q }, self.1)
            .unwrap();
        assert_eq!(kinds(&narrow), [Kind::Debt, Kind::Breach]);
        println!(
            "contest width={} first=310 second=330 versions=2 truth=unresolved",
            self.1
        );
    }

    fn balances(&self, s: Sources<'_>) {
        let reader = s.reader(9).unwrap();
        assert!(self.find(reader, 111).is_empty());
        let open = self.find(reader, 112);
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].evidence, balance(5));
        let partial = self.find(reader, 180);
        assert_eq!(partial[0].evidence, balance(3));
        assert_eq!(kinds(&self.find(reader, 300)), [Kind::Debt]);
        assert_eq!(kinds(&self.find(reader, 301)), [Kind::Debt, Kind::Breach]);
        let closed = self.find(reader, 350);
        assert_eq!(kinds(&closed), [Kind::Refusal, Kind::Debt, Kind::Contested]);
        assert_eq!(closed[1].evidence, balance(0));
        assert_eq!((closed[1].from, closed[1].through), (112, 350));
        assert_eq!(self.find(reader, 112), open);
        assert_eq!(self.find(reader, 180), partial);
        assert_eq!(self.find(reader, 350), closed);
        println!(
            "debt width={} delivered=5 partial=3 paid=0 deadline=300 overdue=301",
            self.1
        );
    }

    fn limits(&self, s: Sources<'_>) {
        let view = s.diagnostics();
        assert!(view.find(self.0, query(501), self.1).is_err());
        assert!(
            view.find(
                self.0,
                Query {
                    from: 341,
                    ..query(340)
                },
                self.1
            )
            .is_err()
        );
        let excess = vec![s.replies[0].clone(); 9];
        let large = Sources {
            replies: &excess,
            ..s
        };
        assert_eq!(
            large.diagnostics().find(self.0, query(340), self.1),
            Err(Error::Capacity)
        );
    }

    fn trial(&self) {
        let routine: Routine<'_> = self.job();
        let history = self.history(true);
        let plain = self.history(false);
        let contract: Contract = self.sale();
        let (news, answer): (Rumors, Reply) = self.discussion(contract.origin());
        let original = (history.save().unwrap(), contract.save(), news.save());
        let sources = Sources {
            history: &history,
            routine: Some(&routine),
            contract: &contract,
            news: &news,
            replies: std::slice::from_ref(&answer),
        };
        self.conflict(sources, &answer);
        self.privacy(sources, &plain);
        self.contest(sources);
        self.balances(sources);
        self.limits(sources);
        self.later(&news);
        assert_eq!(
            original,
            (history.save().unwrap(), contract.save(), news.save())
        );
    }
}
fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        Run(&gpu, width).trial();
    }
}
