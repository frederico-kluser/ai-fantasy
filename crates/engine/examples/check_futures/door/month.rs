//! Compare the full history, including residents outside the shop.
use super::continuation::settlement;
use super::*;
use crate::{BASE, Census, Order, handoff};
use hermeneutic_core::futures::Month;

pub(super) struct Period<'a> {
    pub visit: &'a Census,
    pub order: Order,
}

fn sealed(month: &Month, paid: &Ledger, at: u32, cursor: u64) {
    let book = month.ledger();
    settlement(book, paid);
    assert_eq!(book.at(), at);
    let claim = book.receipt(HOLD).unwrap().claim.unwrap();
    assert_eq!((claim.stage, claim.changed_at), (Stage::Eaten, at));
    assert_eq!(claim.pending, None);
    assert_eq!((book.lot().custody, book.lot().consumed), (0, 1));
    assert_eq!(month.clock().cursor, cursor);
    assert_eq!(month.clock().now, 30 * 86_400 + 322);
    assert!(month.clock().events.is_empty());
}

fn resolved(open: &Month, closed: &Month, p: &Purchase) {
    sealed(open, &p.ledger, END, 5);
    sealed(closed, &p.ledger, END + 2, 7);
    assert_eq!(open.ledger().balance(7), closed.ledger().balance(7));
    assert!(open.grants().is_empty());
    let grants = closed.grants();
    assert_eq!(grants.len(), 2);
    assert!(grants[0].granted && grants[1].granted);
    assert_eq!(grants[0].event.due, u64::from(END + 1));
    assert_eq!(grants[1].event.due, u64::from(END + 2));
    let collected = closed.ledger().receipt(FINAL + 1).unwrap();
    assert_eq!(collected.entry, Entry::Collect(HOLD));
    assert_eq!(collected.status, Status::Applied);
    let eaten = closed.ledger().receipt(FINAL + 2).unwrap();
    assert_eq!(
        (eaten.entry, eaten.status),
        (Entry::Eat(HOLD), Status::Applied)
    );
}

impl Period<'_> {
    fn compare(&self, a: &Month, b: &Month) {
        for id in 0..BASE.population {
            for day in 1..=30 {
                let row = a.day(id, day).unwrap();
                assert_eq!(Some(row), b.day(id, day));
                let [stock, made, eaten] = row.pantry();
                assert_eq!(stock + eaten, 1 + made);
                assert_eq!(row.cursor().0, (day + 1) * 86_400 + 322);
            }
        }
        for day in 16..=30 {
            assert_eq!(a.day(7, day).unwrap().accounts(), [2, 0, 0]);
            assert_eq!(a.day(9, day).unwrap().accounts(), [18, 0, 0]);
        }
        let prior = self.visit.day(7, 15).unwrap();
        let next = a.day(7, 16).unwrap();
        assert_eq!(next.meal(), (0, 0));
        assert_eq!(next.pantry()[2], prior.pantry()[2]);
        assert_eq!(next.hunger(), prior.hunger());
        assert_eq!(next.cursor().1, prior.cursor().2);
    }

    pub(super) fn finish(
        &self,
        run: &Run<'_>,
        p: &Purchase,
        open: &Session<'_>,
        closed: &Session<'_>,
    ) -> Vec<u8> {
        let left = self
            .visit
            .after_pickup(run.0, open, self.order, run.1)
            .unwrap();
        let right = self
            .visit
            .after_pickup(run.0, closed, self.order, run.1)
            .unwrap();
        resolved(&left, &right, p);
        self.compare(&left, &right);
        let a = handoff::append(Vec::new(), [&p.archive(open), &left.trace()]).unwrap();
        let b = handoff::append(Vec::new(), [&p.archive(closed), &right.trace()]).unwrap();
        assert!(a != b);
        handoff::append(Vec::new(), [&a, &b]).unwrap()
    }
}
