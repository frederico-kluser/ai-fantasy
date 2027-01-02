//! Verify a chain of observation, receipt and later use. No proposal is generated here.
use super::*;
use hermeneutic_core::{
    bulletins::{Channel, Circuit, Silence, Version},
    households::Issue,
    repair::{
        Delivery, Guild,
        quality::{Choice, Failure, Inspection, Work},
    },
};

const PROFILE: u64 = 0x4341_4c30_3200_0001;

fn change_payment(copy: &mut [Day]) -> (usize, u32, Issue) {
    let (index, r) = copy
        .iter_mut()
        .enumerate()
        .find_map(|(n, day)| {
            day.receipts
                .iter_mut()
                .find(|r| r.delivered && r.payment > 0)
                .map(|r| (n, r))
        })
        .unwrap();
    let original = r.payment;
    r.payment += 1;
    let expected = Issue::Payment {
        buyer: r.book.actor,
        seller: r.quote.merchant.unwrap(),
        cash_before: r.quote.cash,
        cash_after: r.cash,
        expected: original,
        observed: r.payment,
    };
    (index, original, expected)
}

pub(super) fn incident(month: &Month) -> [u64; 3] {
    let witness = month.witness(PROFILE).unwrap();
    month.confirm(PROFILE, &witness).unwrap();
    assert!(month.confirm(PROFILE, &witness[1..]).is_err());
    let mut copy = month.days().to_vec();
    assert_eq!(month.first(&copy), None);
    let (index, original, expected) = change_payment(&mut copy);
    assert!(copy[index].audit().is_err());
    let found = month.first(&copy).unwrap();
    assert_eq!(found.index, index);
    assert_eq!(found.start, Some(copy[index].start));
    assert_eq!(found.issue, expected);
    copy[index] = month.days()[index].clone();
    assert_eq!(month.first(&copy), None);
    month.confirm(PROFILE, &witness).unwrap();
    [
        index as u64 + 1,
        u64::from(original),
        u64::from(original) + 1,
    ]
}

fn read(c: &Circuit, id: u32, d: Delivery) -> u64 {
    let mut before = c.read_at(id, 0).unwrap();
    assert_eq!(before.memory.is_some(), id == d.customer);
    let mut heard = false;
    for stage in 1..=3 {
        let after = c.read_at(id, stage).unwrap();
        if c.channel(id, stage) == Some(Channel::Received) {
            let m = after.memory.unwrap();
            let turn = c.turn(stage).unwrap();
            let trip = c.journey(id).unwrap();
            assert!(trip.arrive <= m.at && m.at <= trip.back);
            assert_eq!((m.at, m.speaker), (turn.at, turn.speaker));
            assert_eq!((m.source, m.subject), (d.customer, d.provider));
            assert_eq!(m.replaces, before.memory.map(|old| old.local));
            assert_ne!(m.version, Version::Direct);
            assert_ne!(id, d.customer);
            heard = true;
        } else {
            assert!(before == after);
        }
        before = after;
    }
    u64::from(heard)
}

fn listeners(c: &Circuit, day: &Day, work: Option<Work>) -> u64 {
    let Some(work) = work else {
        assert!(c.origin().is_none());
        for stage in 1..=3 {
            assert_eq!(c.turn(stage).unwrap().silence, Some(Silence::NoFact));
        }
        for r in &day.receipts {
            assert!(c.read(r.book.actor).unwrap().memory.is_none());
        }
        return 0;
    };
    let d = work.delivery;
    let origin = c.origin().unwrap();
    assert!(origin.repair);
    assert_eq!((origin.day, origin.index), (d.day, d.index));
    assert_eq!((origin.witness, origin.subject), (d.customer, d.provider));
    assert_eq!(
        (origin.at, origin.place, origin.price),
        (d.end, d.place, d.price)
    );
    let direct = c.read_at(d.customer, 0).unwrap().memory.unwrap();
    assert_eq!(direct.version, Version::Direct);
    assert_eq!(
        (direct.detail, direct.context),
        (work.observed, Some(work.expected))
    );
    day.receipts.iter().map(|r| read(c, r.book.actor, d)).sum()
}

fn trace_choice(circuits: &[Circuit], choice: Choice) {
    for bid in choice.bids {
        let latest = circuits.iter().rev().find_map(|c| {
            let view = c.read(choice.actor)?;
            (view.memory?.subject == bid.provider).then_some(view.proposal.effect)
        });
        assert_eq!(bid.trust, latest.unwrap_or_default());
    }
}

fn fault(guild: &Guild, index: usize, f: Failure) {
    let source = (f.day / 86400) as usize;
    assert!(source < index && f.usage >= f.durability);
    let original = guild.inspections()[source].work.unwrap();
    let d = original.delivery;
    assert_eq!((d.day, d.index, d.customer), (f.day, f.index, f.customer));
    assert_eq!(
        (d.provider, original.durability),
        (f.provider, f.durability)
    );
    let usage = guild.history()[source + 1..=index]
        .iter()
        .map(|r| {
            r.usage
                .iter()
                .find(|u| u.actor == f.customer)
                .unwrap()
                .worked
        })
        .sum::<u32>();
    assert_eq!(usage, f.usage);
}

fn rework(history: &[Inspection], work: Work) {
    let d = work.delivery;
    assert_eq!(d.end - d.start, 300);
    assert!(d.price > 0);
    if let Some(f) = work.rework {
        assert_eq!(d.customer, f.customer);
        assert!(history.iter().any(|i| i.failures.contains(&f)));
        let source = (f.day / 86400) as usize;
        let between = &history[source + 1..history.len() - 1];
        assert!(
            !between
                .iter()
                .filter_map(|i| i.work)
                .any(|w| w.delivery.customer == d.customer)
        );
    }
}

pub(super) fn workshop(guild: &Guild, index: usize, day: &Day) -> u64 {
    let history = &guild.inspections()[..=index];
    let inspection = &history[index];
    let round = &guild.history()[index];
    let circuits = guild.conversations();
    assert_eq!((inspection.day, round.day), (day.start, day.start));
    let demand = round.usage.iter().filter(|u| u.requested).count();
    assert_eq!(round.demand as usize, demand);
    if let Some(choice) = inspection.choice {
        trace_choice(&circuits[..index], choice);
        assert_eq!(
            choice.provider,
            inspection.work.map(|w| w.delivery.provider)
        );
    }
    for &f in &inspection.failures {
        fault(guild, index, f);
    }
    assert_eq!(
        round.deliveries.len(),
        usize::from(inspection.work.is_some())
    );
    if let Some(work) = inspection.work {
        assert!(round.deliveries[0] == work.delivery);
        assert_eq!(inspection.choice.unwrap().actor, work.delivery.customer);
        rework(history, work);
    }
    listeners(&circuits[index], day, inspection.work)
}
