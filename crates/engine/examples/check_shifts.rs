//! VIV-03. A private census, a released contract and a delayed interview.
use hermeneutic_core::{
    LocalGpu, Refusal,
    shifts::*,
    society::{Program, SocietyError},
};

#[path = "check_shifts/map.rs"]
mod map;

const FIRST: Offer = Offer {
    day: 0,
    index: 0,
    call_after: 90,
    minimum_skill: 0,
    release: false,
    available: true,
    access: true,
};
const RENEW: Offer = Offer {
    index: 1,
    release: true,
    ..FIRST
};
const EARLY: Offer = Offer { index: 2, ..RENEW };
const LATE: Offer = Offer {
    call_after: 600,
    ..EARLY
};

fn last(book: &Schedule) -> &Report {
    book.history().last().unwrap()
}

fn employee(book: &Schedule, actor: u32) -> Resident {
    *book
        .people()
        .iter()
        .find(|p| p.account.id == actor)
        .unwrap()
}

fn refused(reason: Refusal) -> Error {
    Error::Device(SocietyError::Refused(reason))
}

fn payroll(book: &Schedule) {
    let report = last(book);
    let paid = report.production.unwrap();
    let selected = report.selected.unwrap();
    let grant = report.grant.unwrap();
    assert_eq!(Some(selected), book.holder());
    assert_eq!(paid.worker.id, selected);
    assert_eq!(
        (paid.seconds, paid.paid, paid.produced, paid.consumed),
        (600, 600, 1, 2)
    );
    assert_eq!(grant.event.actor, selected);
    assert!(grant.granted);
    assert_eq!(grant.event.start, u64::from(report.call + 1));
    assert_eq!(grant.event.due, grant.event.start + 600);
    assert_eq!(report.before.inputs, book.station().inputs + 2);
    assert_eq!(report.before.cash, book.station().cash + 600);
    assert_eq!(
        report.before.food.portions + 1,
        book.station().food.portions
    );
    assert_eq!(report.decisions.len(), 100);
    for record in &report.decisions {
        let current = employee(book, record.before.account.id);
        assert_eq!(current.calendar.debt, record.before.calendar.debt);
        let earned = if current.account.id == selected {
            600
        } else {
            0
        };
        assert_eq!(current.account.cash, record.before.account.cash + earned);
    }
}

fn unchanged(prior: &Schedule, next: &Schedule) {
    let report = last(next);
    assert!(report.production.is_none() && report.grant.is_none());
    assert_eq!(next.station(), prior.station());
    for person in next.people() {
        let old = employee(prior, person.account.id);
        assert_eq!(
            (person.account, person.calendar.debt),
            (old.account, old.calendar.debt)
        );
    }
}

fn count(book: &Schedule, reason: Reason) -> usize {
    last(book)
        .decisions
        .iter()
        .filter(|p| p.reason == reason)
        .count()
}

struct Proof<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Proof<'_> {
    fn step(&self, book: &Schedule, offer: Offer) -> Schedule {
        book.step(self.gpu, offer, self.width).unwrap()
    }

    fn paid(&self, book: &Schedule, offer: Offer) -> Schedule {
        let next = self.step(book, offer);
        payroll(&next);
        next
    }

    fn invalid(&self, base: &Schedule) {
        let width = self.width;
        let late = Offer {
            call_after: 3000,
            ..FIRST
        };
        assert_eq!(
            base.step(self.gpu, late, width),
            Err(refused(Refusal::Time))
        );
        assert_eq!(
            base.step(self.gpu, RENEW, width),
            Err(refused(Refusal::Conflict))
        );
    }

    fn first(&self) -> Schedule {
        let width = self.width;
        let base = map::open(self.gpu, width, false, 5000);
        let first = self.paid(&base, FIRST);
        assert_eq!(last(&first).applicants, 46);
        assert_eq!(count(&first, Reason::Hungry), 8);
        assert_eq!(count(&first, Reason::Worked), 1);
        let best = employee(&first, first.holder().unwrap()).skill;
        assert!(
            last(&first)
                .decisions
                .iter()
                .filter(|d| d.trip.is_some())
                .all(|d| d.before.skill <= best)
        );
        let denied = self.step(
            &base,
            Offer {
                access: false,
                ..FIRST
            },
        );
        assert_eq!(count(&denied, Reason::Denied), 1);
        assert_eq!(last(&denied).selected, first.holder());
        assert_eq!(denied.holder(), None);
        unchanged(&base, &denied);
        self.invalid(&base);
        println!(
            "shifts width={width} people=100 applicants=46 hungry=8 cycles=1 paid=600 blocked=0"
        );
        first
    }

    fn contracts(&self, first: &Schedule) -> Schedule {
        let width = self.width;
        let id = first.holder().unwrap();
        let renewed = self.paid(first, RENEW);
        let failed = self.step(
            first,
            Offer {
                available: false,
                ..RENEW
            },
        );
        let keep = Offer {
            release: false,
            ..RENEW
        };
        let retained = self.paid(first, keep);
        assert_eq!(renewed.holder(), Some(id));
        assert_eq!(retained.holder(), Some(id));
        assert_eq!(last(&retained).applicants, 1);
        assert_eq!(last(&renewed).applicants, 46);
        assert_eq!(last(&renewed).previous, Some(id));
        assert_eq!(last(&failed).previous, Some(id));
        assert_eq!(failed.holder(), None);
        assert_eq!(count(&failed, Reason::Closed), 100);
        assert_eq!(employee(&renewed, id).account.cash, 1200);
        assert_eq!(employee(&failed, id).account.cash, 600);
        assert_eq!(employee(&renewed, id).calendar.debt, 3);
        assert_eq!(employee(&failed, id).calendar.debt, 3);
        assert!(renewed.history()[..1] == failed.history()[..1]);
        assert_eq!(
            last(&renewed).offer,
            Offer {
                available: true,
                ..last(&failed).offer
            }
        );
        unchanged(first, &failed);
        println!("contracts width={width} rehired=1 failed=1 retained=1 earned=1200 debt=3");
        renewed
    }

    fn changed(&self, renewed: &Schedule) {
        let width = self.width;
        let early = self.paid(renewed, EARLY);
        let late = self.paid(renewed, LATE);
        differences(&early, &late);
        let empty = self.step(&early, Offer { index: 3, ..RENEW });
        assert_eq!(empty.station().inputs, 0);
        assert_eq!(count(&empty, Reason::Materials), 92);
        assert_eq!(
            employee(&empty, early.holder().unwrap())
                .calendar
                .hunger
                .points,
            1000
        );
        unchanged(&early, &empty);
        self.tomorrow(&empty);
        assert_eq!(
            late.step(self.gpu, EARLY, width),
            Err(refused(Refusal::Time))
        );
        let reversed = map::open(self.gpu, width, true, 5000);
        let start = self.paid(&reversed, FIRST);
        let again = self.paid(&start, RENEW);
        assert_eq!(&again, renewed);
        assert_eq!(self.paid(&again, EARLY), early);
        assert_eq!(self.paid(&again, LATE), late);
        let unfunded = map::open(self.gpu, width, false, 0);
        let refused = self.step(&unfunded, FIRST);
        assert_eq!(count(&refused, Reason::Funds), 92);
        unchanged(&unfunded, &refused);
        self.corrupt();
        println!(
            "change width={width} permuted=equal call=90,600 trips=92 meetings=92 inputs=0 unfunded=0 next_day_hungry=100"
        );
    }

    fn tomorrow(&self, current: &Schedule) {
        let next = current
            .resume(current.clock(), current.station(), current.people())
            .unwrap();
        let tomorrow = self.step(
            &next,
            Offer {
                day: 86400,
                ..FIRST
            },
        );
        assert_eq!(count(&tomorrow, Reason::Hungry), 100);
        assert_eq!(tomorrow.clock().now, 90000);
        unchanged(&next, &tomorrow);
    }

    fn corrupt(&self) {
        let mut duplicate = vec![
            0, 0, 0, 0, 3600, 42, 0, 0, 0, 1, 1, 0, 90, 600, 2, 1, 6, 5000, 100, 9,
        ];
        for _ in 0..100 {
            duplicate.extend([0, 0, 500, 0, 8000, 0, 0, 40, 51, 0, 3, 0]);
        }
        let mut bad_time = duplicate.clone();
        bad_time[4] = 1;
        let mut short = duplicate.clone();
        short[18] = 99;
        let rows = [vec![], duplicate, bad_time, short];
        let batch = self
            .gpu
            .society(Program::Shifts, &rows, self.width)
            .unwrap();
        assert_eq!(
            batch,
            [
                Err(Refusal::Invalid),
                Err(Refusal::Duplicate),
                Err(Refusal::Time),
                Err(Refusal::Capacity)
            ]
        );
    }
}

fn differences(early: &Schedule, late: &Schedule) {
    assert!(early.history()[..2] == late.history()[..2]);
    assert_ne!(early.holder(), late.holder());
    let (a, b) = (last(early), last(late));
    assert_eq!(
        a.offer,
        Offer {
            call_after: 90,
            ..b.offer
        }
    );
    assert_eq!((a.call, b.call), (7290, 7800));
    assert_eq!((a.applicants, b.applicants), (46, 46));
    let mut moves = 0;
    for (x, y) in a.decisions.iter().zip(&b.decisions) {
        assert!(x.before == y.before && x.hunger == y.hunger);
        match (&x.trip, &y.trip) {
            (Some(t), None) => {
                assert_eq!(y.reason, Reason::Busy);
                verify(t, a.call, 17, 18);
            }
            (None, Some(t)) => {
                assert_eq!(x.reason, Reason::Busy);
                verify(t, b.call, 33, 34);
            }
            (None, None) => {
                assert_eq!((x.reason, y.reason), (Reason::Hungry, Reason::Hungry));
                continue;
            }
            _ => panic!("unexpected application in both shifts"),
        }
        moves += 1;
    }
    assert_eq!(moves, 92);
}

fn verify(trip: &Trip, call: u32, out: u32, back: u32) {
    assert_eq!(trip.outbound.routes, [out]);
    assert_eq!(trip.returning.routes, [back]);
    assert_eq!(trip.meeting.unwrap().at, call);
    assert!(trip.outbound.arrival <= u64::from(call));
    assert!(trip.returning.departure > u64::from(call));
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let proof = Proof { gpu, width };
        let first = proof.first();
        let renewed = proof.contracts(&first);
        proof.changed(&renewed);
    }
}
