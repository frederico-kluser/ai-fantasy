//! VIV-01. Keep the pre-arrival handoff distinct from the month-end control.
use super::month::Period;
use super::*;
use crate::{BASE, Census, Order, Policy, Trial, bundle, handoff, io, receipt, same, social};
use hermeneutic_core::{Refusal, society::SocietyError};
use std::io::Write;

impl Trial<'_> {
    fn visit(&self) -> (Census, social::Social) {
        let root = Census::found(self.gpu, BASE, self.width).unwrap();
        let choice = root.propose(self.gpu, Policy::Retain, self.width).unwrap();
        let story = self.speak(choice);
        let branch = root.bind(receipt(choice, &story)).unwrap();
        let visit = branch
            .advance(self.gpu, 15, Order::Forward, self.width)
            .unwrap();
        (visit, story)
    }

    pub(crate) fn pickup(&self) -> Vec<Vec<u8>> {
        let (visit, story) = self.visit();
        let input = Input::from_visit(&visit, story.quote);
        let run = Run(self.gpu, self.width);
        let p = run.purchase(&input);
        paid(&input, &p);
        let pause = run.pause(p.source());
        let prefix = bundle(&visit, &story);
        let file = handoff::pack(prefix, &p.prices.save(), &pause.save()).unwrap();
        let period = Period {
            visit: &visit,
            order: Order::Forward,
        };
        let direct = run.complete(&p, &input, &pause, period);
        same(
            handoff::Cut::decode(&file).unwrap().prefix,
            &bundle(&visit, &story),
        );
        same(&direct, &self.transfer(&file, Some("pickup")));
        println!(
            "pickup width={} pause=1296407 arrival=1296408 follow=1296409 branches=3/4 restart=equal",
            self.width
        );
        println!(
            "month width={} days=30 retry=1296410 eaten=1296409/1296411 cash=2/18 daily=equal absent=98 histories=distinct",
            self.width
        );
        vec![file, direct]
    }

    pub(crate) fn reopen_pickup(&self) {
        let bytes = handoff::read(io::stdin().lock()).unwrap();
        let file = handoff::Cut::decode(&bytes).unwrap();
        let visit = Census::reopen(self.gpu, file.census, self.width).unwrap();
        let market = visit.market().unwrap();
        let story = self.speak(market.choice);
        assert_eq!(market, receipt(market.choice, &story));
        same(&bundle(&visit, &story), file.prefix);
        let input = Input::from_visit(&visit, story.quote);
        let run = Run(self.gpu, self.width);
        let p = run.purchase(&input);
        paid(&input, &p);
        same(&p.prices.save(), file.prices);
        let pause = Session::reopen(self.gpu, p.source(), file.session, self.width).unwrap();
        same(&pause.save(), file.session);
        let period = Period {
            visit: &visit,
            order: Order::Reverse,
        };
        let output = run.complete(&p, &input, &pause, period);
        io::stdout().lock().write_all(&output).unwrap();
    }
}

impl Run<'_> {
    fn complete(
        &self,
        p: &Purchase,
        input: &Input,
        pause: &Session<'_>,
        period: Period<'_>,
    ) -> Vec<u8> {
        let original = pause.save();
        assert_eq!(p.ledger.balance(9).unwrap().account.cash, 18);
        assert_eq!(pause.pending().unwrap().key(), KEY);
        assert_eq!(
            (pause.clock().now, pause.clock().cursor),
            (u64::from(ARRIVE - 1), 3)
        );
        let mut open = self.child(pause, 3);
        let mut closed = self.child(pause, 4);
        let issued = closed.pending().unwrap();
        closed.lock(self.0, GATE, self.1).unwrap();
        assert_eq!(closed.revision(), open.revision() + 1);
        assert_eq!(closed.pending(), Some(issued));
        assert_eq!(closed.clock(), open.clock());
        assert_eq!(closed.next_draw(), open.next_draw());
        assert_eq!(closed.ledger(), open.ledger());
        let [a, b] = handoff::arrivals(open.pending().unwrap(), issued).unwrap();
        self.once(&mut open, a, b);
        self.once(&mut closed, b, a);
        consequences(&open, &closed);
        at_counter(&open, &p.ledger, Stage::Taken, 0);
        at_counter(&closed, &p.ledger, Stage::Blocked, 1);
        self.follow(&mut open, &mut closed);
        continued(input, &open, &closed);
        self.finished(&mut open, &p.ledger);
        self.finished(&mut closed, &p.ledger);
        same(&original, &pause.save());
        period.finish(self, p, &open, &closed)
    }

    fn child<'a>(&self, pause: &Session<'a>, branch: u64) -> Session<'a> {
        let s = pause.fork(self.0, branch, self.1).unwrap();
        assert_eq!(s.parent(), Some(KEY));
        assert_eq!(s.revision(), pause.revision() + 1);
        let expected = ActionKey {
            branch,
            revision: s.revision(),
            ..KEY
        };
        assert_eq!(s.pending().unwrap().key(), expected);
        assert_eq!(s.ledger(), pause.ledger());
        assert_eq!(s.clock(), pause.clock());
        assert_eq!(s.next_draw(), pause.next_draw());
        assert_eq!(s.resolutions(), pause.resolutions());
        s
    }

    fn once(&self, s: &mut Session<'_>, own: WalkReply, other: WalkReply) {
        let at = u64::from(ARRIVE);
        let receipt = self.answer(s, own);
        assert_eq!(receipt.report, own);
        assert_eq!(receipt.collection.id, PICKUP);
        assert_eq!(receipt.collection.at, ARRIVE);
        let before = s.clone();
        assert_eq!(self.answer(s, own), receipt);
        let changed = WalkReply {
            outcome: WalkOutcome::Blocked { at },
            ..own
        };
        let conflict = Err(SocietyError::Refused(Refusal::Conflict));
        assert_eq!(s.reply(self.0, changed, self.1), conflict);
        assert_eq!(s.reply(self.0, other, self.1), conflict);
        assert_eq!(s, &before);
    }

    fn finished(&self, s: &mut Session<'_>, paid: &Ledger) {
        settlement(s.ledger(), paid);
        assert_eq!(s.ledger().receipts().len(), paid.receipts().len() + 2);
        let before = s.clone();
        let receipt = s.receipt().unwrap();
        assert_eq!(self.answer(s, receipt.report), receipt);
        assert_eq!(
            s.follow(self.0, self.1),
            Err(SocietyError::Refused(Refusal::Conflict))
        );
        assert_eq!(s, &before);
    }
}

pub(super) fn settlement(current: &Ledger, paid: &Ledger) {
    assert_eq!(current.receipt(PAYMENT), paid.receipt(PAYMENT));
    assert_eq!(current.balance(9), paid.balance(9));
    let buyer = current.balance(7).unwrap();
    let prior = paid.balance(7).unwrap();
    assert_eq!(
        (buyer.account.cash, buyer.frozen),
        (prior.account.cash, prior.frozen)
    );
}

fn at_counter(s: &Session<'_>, paid: &Ledger, stage: Stage, custody: u32) {
    let ledger = s.ledger();
    settlement(ledger, paid);
    assert_eq!(ledger.receipts().len(), paid.receipts().len() + 1);
    let claim = ledger.receipt(HOLD).unwrap().claim.unwrap();
    assert_eq!((claim.stage, claim.changed_at), (stage, ARRIVE));
    assert_eq!(ledger.lot().custody, custody);
    assert_eq!(ledger.lot().consumed, 0);
    assert_eq!(hunger(s), paid.balance(7).unwrap().account.hunger);
}
