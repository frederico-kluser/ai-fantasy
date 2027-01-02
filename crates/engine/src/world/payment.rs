//! Bind the paid command to the day-fifteen visit, then annotate that same
//! command in each private biography. These clocks have no payment authority.
use super::*;
use crate::{
    biography::{Change, Fact, Kind, Notice},
    clock::{Clock, Event},
    journal::Command,
    pickup::{Account, Receipt},
    recall::{Experience, Impression, Topic},
};

fn accounts(census: &Census) -> Result<[Account; 2]> {
    let buyer = census.day(7, 15).ok_or(Error::Mismatch)?;
    let seller = census.day(9, 15).ok_or(Error::Mismatch)?;
    Ok([
        Account {
            actor: 7,
            cash: buyer.accounts()[0],
            hunger: buyer.hunger(),
        },
        Account {
            actor: 9,
            cash: seller.accounts()[0],
            hunger: Default::default(),
        },
    ])
}

impl Purchase<'_> {
    fn payment(&self) -> Result<Receipt> {
        let book = self.origin.ledger;
        let sale = self.prices.sale().ok_or(Error::Mismatch)?;
        let offer = book.offer();
        let paid = *book.receipt(sale.receipt).ok_or(Error::Mismatch)?;
        if (
            sale.lot,
            sale.revision,
            sale.observation.price,
            sale.observation.at,
        ) != (offer.id, offer.revision, offer.price, paid.at)
        {
            return Err(Error::Mismatch);
        }
        if (
            self.prices.key().actor,
            self.prices.key().market,
            offer.seller,
        ) != (7, offer.place, 9)
        {
            return Err(Error::Mismatch);
        }
        if (paid.entry, paid.actor, paid.at, paid.status)
            != (Entry::Pay(self.origin.order), 7, book.at(), Status::Applied)
        {
            return Err(Error::Mismatch);
        }
        let hold = book.receipt(self.origin.order).ok_or(Error::Mismatch)?;
        let claim = hold.claim.ok_or(Error::Mismatch)?;
        if (claim.stage, book.lot().custody, hold.actor) != (Stage::Paid, 1, paid.actor)
            || claim.pending.is_none()
        {
            return Err(Error::Mismatch);
        }
        Ok(paid)
    }

    fn grants(&self) -> Result<Vec<u8>> {
        let [service, home] = self.grants;
        let clock = self.origin.clock;
        if !service.granted || !home.granted || (service.event.actor, home.event.actor) != (7, 7) {
            return Err(Error::Mismatch);
        }
        if service.event.id == home.event.id || !clock.events.is_empty() {
            return Err(Error::Mismatch);
        }
        if service.event.due > home.event.start || home.event.due != clock.now || clock.cursor != 2
        {
            return Err(Error::Mismatch);
        }
        let mut words = Vec::new();
        for g in self.grants {
            words.extend(g.event.words());
            words.extend([g.granted.into(), g.draw]);
        }
        Ok(words.into_iter().flat_map(u32::to_le_bytes).collect())
    }

    fn linked(&self) -> bool {
        let recipe = self.market.choice.recipe();
        let o = self.origin;
        self.market.choice.kept()
            && o.key.branch == 2
            && o.clock.seed == u64::from(recipe.seed)
            && o.map.scenario().population == recipe.population
            && !o.map.scenario().crisis
            && (o.order, o.operation, o.objective, o.from) == (15030, 15040, 15021, 3)
            && self.prices.at() == o.ledger.at()
    }

    pub(super) fn confirm(&self, profile: u64, census: &Census) -> Result<Vec<u8>> {
        let o = self.origin;
        if profile == 0
            || self.records.len() < 3
            || o.pass.is_some()
            || o.control != Control::Delegated
        {
            return Err(Error::Format);
        }
        if !self.linked() || census.market() != Some(self.market) || census.day(7, 16).is_some() {
            return Err(Error::Mismatch);
        }
        if !o.ledger.began_with(&accounts(census)?) || o.clock.now != u64::from(self.payment()?.at)
        {
            return Err(Error::Mismatch);
        }
        let grants = self.grants()?;
        let size = self.records.iter().try_fold(grants.len() + 16, |n, part| {
            n.checked_add(8)?.checked_add(part.len())
        });
        if size.is_none_or(|n| n > MARKET_LIMIT) {
            return Err(Error::Format);
        }
        wire::records(&[wire::records(&self.records)?, grants])
    }

    pub(super) fn histories(&self, gpu: &LocalGpu, block: u32) -> Result<[PersonalHistory; 2]> {
        let p = self.payment()?;
        let o = self.origin;
        let branch = u32::try_from(o.key.branch).map_err(|_| Error::Format)?;
        let clock = Clock {
            now: 0,
            seed: o.clock.seed,
            cursor: 0,
            events: vec![],
        };
        let remember = |reader, fields, impact| -> Result<PersonalHistory> {
            let mut life = PersonalHistory::start(gpu, clock.clone(), branch, reader, block)?;
            let disclosure = Notice {
                event: p.id,
                reader,
                fields,
                fidelity: 10000,
                direct: true,
            };
            let impression = Impression {
                event: p.id,
                topic: Topic::Meal,
                commitment: Some(o.order),
                impact,
            };
            life.advance(
                gpu,
                visit(o, p, disclosure)?,
                &[Experience::Receive(impression)],
                block,
            )?;
            Ok(life)
        };
        Ok([
            remember(p.actor, Notice::ACTOR | Notice::AMOUNT, -1000)?,
            remember(o.ledger.offer().seller, Notice::ACTOR, 1000)?,
        ])
    }
}

fn visit(o: Origin<'_>, p: Receipt, receipt: Notice) -> Result<Change> {
    let event = Event {
        id: p.id.into(),
        actor: p.actor,
        phase: 1,
        resource: 0,
        priority: 1,
        start: p.at.into(),
        due: p.at.into(),
    };
    let fact = Fact {
        event: p.id,
        kind: Kind::Stay,
        place: o.from,
        actor: p.actor,
        until: p.at.checked_add(1).ok_or(Error::Format)?,
        target: Some(o.ledger.offer().seller),
        organization: None,
        amount: Some(o.ledger.offer().price),
        cause: None,
    };
    Ok(Change {
        command: Command {
            until: event.due,
            events: vec![event],
        },
        facts: vec![fact],
        notices: vec![receipt],
    })
}
