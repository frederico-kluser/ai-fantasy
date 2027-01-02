//! Replay one opportunity with and without the first utterance.
use super::*;
use hermeneutic_core::{
    bulletins::{Channel, Circuit, Silence, Version, Window},
    repair::quality::conversation::Assessment,
};

fn trace(guild: &Guild) -> &Circuit {
    guild.conversations().last().unwrap()
}

fn audience(cut: &Cut, informed: &Guild, silent: &Guild) {
    let a = trace(informed);
    let b = trace(silent);
    assert!(a.origin() == b.origin());
    let d = cut.work().delivery;
    let origin = a.origin().unwrap();
    assert_eq!((origin.witness, origin.subject), (d.customer, d.provider));
    assert_eq!(
        (origin.day, origin.index, origin.at),
        (d.day, d.index, d.end)
    );
    assert_eq!(a.turn(1).unwrap().speaker, Some(d.customer));
    assert_eq!(b.turn(1).unwrap().silence, Some(Silence::Closed));
    assert_eq!(b.turn(2).unwrap().silence, Some(Silence::NoSource));
    assert_eq!(b.turn(3).unwrap().silence, Some(Silence::NoSource));
    assert_eq!(a.channel(d.customer, 2), Some(Channel::Echo));
    assert!(a.read(d.customer) == b.read(d.customer));
    assert!(informed.market() == silent.market());
    assert!(informed.inspections() == silent.inspections());
    for r in &cut.day.receipts {
        let id = r.book.actor;
        assert!(a.journey(id) == b.journey(id));
        assert!(a.read_at(id, 0) == b.read_at(id, 0));
        assert!(b.read(id) == b.read_at(id, 0));
        assert_eq!(b.read(id).unwrap().memory.is_some(), id == d.customer);
    }
}

fn knowledge(cut: &Cut, informed: &Guild, silent: &Guild, listener: u32) {
    let a = trace(informed);
    let b = trace(silent);
    let d = cut.work().delivery;
    assert!(cut.home(d.customer) != cut.home(listener));
    assert_eq!(a.channel(listener, 1), Some(Channel::Received));
    assert_eq!(a.channel(listener, 3), Some(Channel::Received));
    assert!(a.read_at(listener, 0).unwrap().memory.is_none());
    assert!(b.read(listener).unwrap().memory.is_none());
    let first = a.read_at(listener, 1).unwrap().memory.unwrap();
    let update = a.read(listener).unwrap().memory.unwrap();
    assert_eq!(first.source, d.customer);
    assert_eq!(first.subject, d.provider);
    assert_eq!(first.context, None);
    assert_eq!(first.version, Version::Heard);
    assert_eq!(update.version, Version::Amended);
    assert_eq!(update.context, Some(cut.work().expected));
    assert_eq!(update.replaces, Some(first.local));
    assert_eq!(update.source, first.source);
    assert!(update.at > first.at);
    assert!(silent.opinion(listener, d.provider).is_none());
    let opinion = informed.opinion(listener, d.provider).unwrap();
    assert_eq!((opinion.day, opinion.index), (d.day, d.index));
    assert_eq!(
        (opinion.witness, opinion.receipt),
        (d.customer, update.local)
    );
    assert_eq!((opinion.at, opinion.weight), (update.at, update.weight));
    assert_eq!(opinion.effect, a.read(listener).unwrap().proposal.effect);
}

fn unaffected(first: &Cut, yes: &Guild, no: &Guild) -> i32 {
    let a = trace(yes);
    let b = trace(no);
    let outsider = first
        .day
        .receipts
        .iter()
        .map(|r| r.book.actor)
        .find(|&id| a.channel(id, 1) == Some(Channel::Outside))
        .unwrap();
    assert!(a.read(outsider) == b.read(outsider));
    assert!(
        yes.opinion(outsider, first.work().delivery.provider)
            .is_none()
    );
    a.read(outsider).unwrap().proposal.effect
}

fn measure(first: &Cut, branches: (&Guild, &Guild), visits: (&Cut, &Guild), data: &mut Indicators) {
    let (next, reverse) = visits;
    let (yes, no) = branches;
    let a = trace(yes);
    let b = trace(no);
    let d = first.work().delivery;
    let listener = next.choice().actor;
    let third = unaffected(first, yes, no);
    let returned = trace(reverse).read(d.customer).unwrap().proposal.effect;
    let witness = a.read(d.customer).unwrap();
    let original = a.read_at(listener, 0).unwrap();
    let heard = a.read_at(listener, 1).unwrap();
    let amended = a.read(listener).unwrap();
    assert_eq!(witness.memory.unwrap().version, Version::Direct);
    assert_ne!(heard.proposal.effect, amended.proposal.effect);
    let bid = next
        .choice()
        .bids
        .iter()
        .find(|b| b.provider == d.provider)
        .unwrap();
    assert_eq!(bid.trust, amended.proposal.effect);
    data.add(
        "trust",
        "hearing",
        &[
            witness.proposal.effect.into(),
            original.proposal.effect.into(),
            heard.proposal.effect.into(),
            amended.proposal.effect.into(),
            b.read(listener).unwrap().proposal.effect.into(),
            third.into(),
            heard.memory.unwrap().weight.into(),
            amended.memory.unwrap().weight.into(),
            returned.into(),
        ],
    );
}

fn return_message(first: &Cut, next: &Cut, reverse: &Guild, last: &Cut) {
    let customer = first.work().delivery.customer;
    let second = next.work().delivery;
    let c = trace(reverse);
    assert_eq!(c.turn(1).unwrap().speaker, Some(second.customer));
    assert_eq!(c.channel(customer, 1), Some(Channel::Received));
    assert_eq!(c.channel(customer, 3), Some(Channel::Received));
    let opinion = reverse.opinion(customer, second.provider).unwrap();
    assert_eq!(opinion.witness, second.customer);
    assert_eq!((opinion.day, opinion.index), (second.day, second.index));
    assert_eq!(last.choice().actor, customer);
    let offer = last
        .choice()
        .bids
        .iter()
        .find(|b| b.provider == second.provider)
        .unwrap();
    assert_eq!(offer.trust, opinion.effect);
}

impl Trial<'_> {
    fn conversation(&self, base: &Guild, branch: &Assessment<'_>, open: bool) -> Guild {
        let normal = Window::default();
        let told = branch
            .step(self.gpu, Window { open, ..normal }, self.width)
            .unwrap();
        let echo = told.step(self.gpu, normal, self.width).unwrap();
        let revised = echo.step(self.gpu, normal, self.width).unwrap();
        assert!(base.with_assessment(&told).is_err());
        let published = base.with_assessment(&revised).unwrap();
        assert!(published.with_assessment(&revised).is_err());
        published
    }

    pub(super) fn unserved(&self, empty: &Cut) {
        let trial = empty
            .guild
            .conversation(self.gpu, &empty.day, self.width)
            .unwrap();
        let published = self.conversation(&empty.guild, &trial, true);
        let c = trace(&published);
        assert!(c.origin().is_none());
        for stage in 1..=3 {
            assert_eq!(c.turn(stage).unwrap().silence, Some(Silence::NoFact));
        }
        for row in &empty.day.receipts {
            let actor = row.book.actor;
            assert!(c.read(actor).unwrap().memory.is_none());
            for b in &empty.choice().bids {
                assert!(
                    published.opinion(actor, b.provider) == empty.guild.opinion(actor, b.provider)
                );
            }
        }
    }

    pub(super) fn news(&self, first: &Cut, data: &mut Indicators) {
        let base = &first.guild;
        let trial = base.conversation(self.gpu, &first.day, self.width).unwrap();
        let informed = self.conversation(base, &trial, true);
        let silent = self.conversation(base, &trial, false);
        audience(first, &informed, &silent);
        let next = self.choice(&informed, &silent, data);
        let listener = next.choice().actor;
        knowledge(first, &informed, &silent, listener);
        let trial = next
            .guild
            .conversation(self.gpu, &next.day, self.width)
            .unwrap();
        let reverse = self.conversation(&next.guild, &trial, true);
        let last = self.day(&reverse);
        return_message(first, &next, &reverse, &last);
        measure(first, (&informed, &silent), (&next, &reverse), data);
        histories::rework(first, &next, &last, "reference", data);
    }
}
