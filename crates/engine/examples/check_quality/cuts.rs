//! Keep the complete market and employment cut at each comparison.
use super::*;

const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: false,
};

pub(super) struct Cut {
    pub(super) guild: Guild,
    pub(super) day: Day,
}

impl Cut {
    pub(super) fn report(&self) -> &Inspection {
        self.guild.inspection().unwrap()
    }
    pub(super) fn choice(&self) -> &Choice {
        self.report().choice.as_ref().unwrap()
    }
    pub(super) fn work(&self) -> &Work {
        self.report().work.as_ref().unwrap()
    }

    pub(super) fn home(&self, id: u32) -> Home {
        self.day
            .receipts
            .iter()
            .find(|r| r.book.actor == id)
            .unwrap()
            .quote
            .resident
            .home
    }

    fn audit(&self, round: &Round) {
        self.day.audit().unwrap();
        assert_eq!(self.report().day, self.day.start);
        let station = self.guild.market().schedule().station();
        let count = round.deliveries.len() as u32;
        assert_eq!(count, u32::from(self.report().work.is_some()));
        assert_eq!(station.revision, self.day.after.revision + count);
        assert_eq!(station.inputs + count, self.day.after.inputs);
        assert_eq!(station.cash, self.day.after.cash);
        assert_eq!(station.food, self.day.after.food);
        let people = self.guild.market().schedule().people();
        for (r, p) in self.day.receipts.iter().zip(people) {
            assert_eq!(r.book.actor, p.account.id);
            let cash = u64::from(r.cash);
            let paid = u64::from(p.account.cash);
            if let Some(job) = round.deliveries.first() {
                let price = u64::from(job.price);
                let debit = price * u64::from(job.customer == r.book.actor);
                let credit = price * u64::from(job.provider == r.book.actor);
                assert_eq!(cash + credit, paid + debit);
            } else {
                assert_eq!(cash, paid);
            }
        }
    }

    fn evidence(&self, round: &Round) {
        let Some(d) = round.deliveries.first() else {
            return;
        };
        let w = self.work();
        assert!(w.delivery == *d);
        assert_eq!(self.choice().actor, d.customer);
        assert_eq!(self.choice().provider, Some(d.provider));
        let bid = self
            .choice()
            .bids
            .iter()
            .find(|b| b.provider == d.provider)
            .unwrap();
        assert_eq!(
            (w.expected, d.price, d.wait),
            (bid.expected, bid.price, bid.wait)
        );
        assert_eq!(d.day, self.day.start);
        assert_eq!(d.end - d.start, 300);
        assert!(d.receipt.correct && d.receipt.precision == d.precision);
        assert_eq!(d.receipt.end, d.end);
        assert_eq!(w.produced, w.observed);
        assert!(w.durability > 0);
    }
}

impl Trial<'_> {
    pub(super) fn reserve(&self, guild: &Guild) -> Counter {
        guild.reserve(self.gpu, TERMS, self.width).unwrap()
    }
    pub(super) fn settle(&self, counter: Counter, terms: Conditions) -> Cut {
        let (guild, day, round) = counter
            .close_quality(self.gpu, Response::Arrived, terms, self.width)
            .unwrap();
        let cut = Cut { guild, day };
        assert!(cut.report().conditions == terms);
        cut.audit(&round);
        cut.evidence(&round);
        cut
    }
    pub(super) fn day(&self, guild: &Guild) -> Cut {
        self.settle(self.reserve(guild), Conditions::default())
    }

    pub(super) fn guards(&self) {
        let pages = [
            vec![0],
            vec![1, 86400, 42, 3, 3, 108900, 6, 4800, 3200, 5000],
            vec![1, 86400, 42, 3, 5, 108900, 6, 4800, 3200, 10001],
            vec![1, 86400, 42, 3, 5, 108899, 6, 4800, 3200, 5000],
        ];
        let replies = self
            .gpu
            .society(Program::Quality, &pages, self.width)
            .unwrap();
        assert_eq!(
            replies,
            vec![
                Err(Refusal::Invalid),
                Err(Refusal::Conflict),
                Err(Refusal::Range),
                Err(Refusal::Time)
            ]
        );
    }
}
