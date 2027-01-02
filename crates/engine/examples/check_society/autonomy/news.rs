//! One observed delivery. Resolve two conversations from a single pre-speech
//! cut, then advance only the branch that lost the first chance to speak.
use super::*;
use hermeneutic_core::{
    bulletins::{Channel, Circuit, Memory, Reading, Silence, Version, Window},
    repair::{month::Gathering, quality::Work},
};

fn same_source(m: Memory, d: Memory) -> bool {
    (m.source, m.subject, m.detail) == (d.source, d.subject, d.detail)
        && m.speaker == Some(d.source)
        && m.local != d.local
}

fn relayed(d: Memory, h: Memory) -> bool {
    (d.version, d.speaker, d.replaces) == (Version::Direct, None, None)
        && d.context.is_some()
        && (h.version, h.context, h.replaces) == (Version::Heard, None, None)
        && same_source(h, d)
}

pub(crate) fn linked(d: Memory, h: Memory, c: Memory) -> bool {
    relayed(d, h)
        && c.version == Version::Amended
        && same_source(c, d)
        && c.replaces == Some(h.local)
        && c.local != h.local
        && c.context == d.context
        && d.at < h.at
        && h.at < c.at
}

fn circuit(m: &Month) -> &Circuit {
    m.guild().conversations().last().unwrap()
}

fn windows(a: &Circuit, b: &Circuit, witness: u32) {
    let normal = Window::default();
    let muted = Window {
        open: false,
        ..normal
    };
    for stage in 1..=3 {
        let t = a.turn(stage).unwrap();
        let quiet = b.turn(stage).unwrap();
        assert_eq!(t.at, quiet.at);
        assert!(t.window == normal);
        assert!(quiet.window == if stage == 1 { muted } else { normal });
        assert_eq!(t.silence, None);
        assert!(quiet.speaker.is_none() && quiet.previous.is_none());
        assert_eq!(
            quiet.silence,
            Some(if stage == 1 {
                Silence::Closed
            } else {
                Silence::NoSource
            })
        );
    }
    assert_eq!(a.turn(1).unwrap().speaker, Some(witness));
    assert_eq!(a.turn(3).unwrap().speaker, Some(witness));
    assert_eq!(a.channel(witness, 2), Some(Channel::Echo));
}

fn audience(before: &Gathering, yes: &Month, no: &Month, witness: u32) {
    let (a, b) = (circuit(yes), circuit(no));
    let initial = before.circuit();
    assert!(a.origin() == initial.origin() && b.origin() == initial.origin());
    assert!(initial.turn(1).is_none());
    windows(a, b, witness);
    let x = yes.guild();
    let y = no.guild();
    assert!(x.market() == y.market() && x.market() == before.guild().market());
    assert!(x.history() == y.history() && x.history() == before.guild().history());
    assert!(x.inspections() == y.inspections() && x.inspections() == before.guild().inspections());
    assert!(yes.days() == no.days() && yes.accounts() == no.accounts());
    assert!(yes.food(1) == no.food(1) && yes.closed(1) == no.closed(1));
    for book in x.market().books() {
        let id = book.actor;
        let base = initial.read(id).unwrap();
        assert_eq!(base.memory.is_some(), id == witness);
        assert!(a.read_at(id, 0) == Some(base) && b.read_at(id, 0) == Some(base));
        assert!(initial.journey(id) == a.journey(id) && a.journey(id) == b.journey(id));
        for stage in 1..=3 {
            assert!(b.read_at(id, stage) == Some(base));
        }
    }
}

fn uninformed(a: &Circuit, b: &Circuit, day: &Day) -> u32 {
    let outsider = day
        .receipts
        .iter()
        .map(|r| r.book.actor)
        .find(|&id| {
            a.channel(id, 1) == Some(Channel::Outside) && a.read(id).unwrap().memory.is_none()
        })
        .expect("no unaffected observer");
    for stage in 0..=3 {
        let view = a.read_at(outsider, stage).unwrap();
        assert!(view.memory.is_none() && b.read_at(outsider, stage) == Some(view));
        assert_eq!(view.proposal.effect, 0);
    }
    outsider
}

fn service(w: Work, day: &Day, out: &mut String) {
    let d = w.delivery;
    writeln!(
        out,
        "service day={} index={} client={} home={} provider={} place={} start={} end={} paid={}",
        day.start / 86400 + 1,
        d.index,
        d.customer,
        activity::home(day, d.customer),
        d.provider,
        d.place,
        d.start,
        d.end,
        d.price
    )
    .unwrap();
    writeln!(
        out,
        "quality precision={} material={} produced={} observed={} expected={} durability={}",
        d.precision, w.material, w.produced, w.observed, w.expected, w.durability
    )
    .unwrap();
}

fn memory(out: &mut String, label: &str, r: Reading) {
    let m = r.memory.unwrap();
    let version = match m.version {
        Version::Direct => 1,
        Version::Heard => 2,
        Version::Amended => 3,
    };
    write!(
        out,
        "{label} version={version} source={} subject={} at={} receipt={} replaces={}",
        m.source,
        m.subject,
        m.at,
        m.local,
        m.replaces.unwrap_or_default()
    )
    .unwrap();
    writeln!(
        out,
        " detail={} context={} expected={} weight={} effect={}",
        m.detail,
        u8::from(m.context.is_some()),
        m.context.unwrap_or_default(),
        m.weight,
        r.proposal.effect
    )
    .unwrap();
}

fn versions(yes: &Month, no: &Month, w: Work, listener: u32, out: &mut String) -> i32 {
    let d = w.delivery;
    let (a, b) = (circuit(yes), circuit(no));
    let witness = a.read_at(d.customer, 0).unwrap();
    let heard = a.read_at(listener, 1).unwrap();
    let amended = a.read(listener).unwrap();
    let direct = witness.memory.unwrap();
    assert_eq!(
        (direct.source, direct.subject, direct.at),
        (d.customer, d.provider, d.end)
    );
    assert_eq!(
        (direct.detail, direct.context),
        (w.observed, Some(w.expected))
    );
    assert!(linked(
        direct,
        heard.memory.unwrap(),
        amended.memory.unwrap()
    ));
    assert!(a.read(d.customer) == Some(witness));
    assert!(a.read_at(listener, 2) == Some(heard));
    assert_eq!(a.turn(1).unwrap().previous, Some(direct.local));
    assert_eq!(a.turn(3).unwrap().previous, Some(direct.local));
    assert!(no.guild().opinion(listener, d.provider).is_none());
    assert!(b.read(listener).unwrap().memory.is_none());
    let effect = confirmed(yes, w, listener, amended);
    assert_ne!(heard.proposal.effect, effect);
    memory(out, "witness", witness);
    memory(out, "heard", heard);
    memory(out, "amended", amended);
    effect
}

fn confirmed(yes: &Month, w: Work, listener: u32, amended: Reading) -> i32 {
    let d = w.delivery;
    let opinion = yes.guild().opinion(listener, d.provider).unwrap();
    let m = amended.memory.unwrap();
    assert_eq!(
        (opinion.day, opinion.index, opinion.version),
        (d.day, d.index, 3)
    );
    assert_eq!((opinion.witness, opinion.receipt), (d.customer, m.local));
    assert_eq!((opinion.weight, opinion.at), (m.weight, m.at));
    assert_eq!(opinion.effect, amended.proposal.effect);
    opinion.effect
}

fn access(yes: &Month, no: &Month, w: Work, listener: u32, out: &mut String) {
    let d = w.delivery;
    let day = &yes.days()[1];
    let (a, b) = (circuit(yes), circuit(no));
    let outsider = uninformed(a, b, day);
    assert!(yes.guild().opinion(outsider, d.provider).is_none());
    assert_ne!(
        activity::home(day, d.customer),
        activity::home(day, listener)
    );
    let first = a.turn(1).unwrap();
    let before = a.read_at(listener, 0).unwrap();
    assert!(before.memory.is_none() && before == b.read(listener).unwrap());
    assert!(a.read_at(listener, 1).unwrap().memory != b.read_at(listener, 1).unwrap().memory);
    let trip = a.journey(listener).unwrap();
    for stage in [1, 3] {
        let at = a.turn(stage).unwrap().at;
        assert!(trip.arrive <= at && at <= trip.back);
        assert_eq!(a.channel(listener, stage), Some(Channel::Received));
    }
    let third = a.read(outsider).unwrap().proposal;
    let speaker = a.journey(d.customer).unwrap();
    writeln!(
        out,
        "access listener={} home={} outsider={} initial={} silent={} outside={} first={} at={}",
        listener,
        activity::home(day, listener),
        outsider,
        before.proposal.effect,
        b.read(listener).unwrap().proposal.effect,
        third.effect,
        first.stage,
        first.at
    )
    .unwrap();
    writeln!(out,"journey arrived={} back={} witness_seat={} listener_seat={} outsider_seat={} relay={} correction={}",
        trip.arrive,trip.back,speaker.seat,trip.seat,a.journey(outsider).unwrap().seat,
        a.turn(2).unwrap().speaker.unwrap(),a.turn(3).unwrap().speaker.unwrap()).unwrap();
}

pub(super) fn contrast(gpu: &LocalGpu, width: u32, opening: &Month, end: &Month, out: &mut String) {
    let first = end
        .guild()
        .inspections()
        .iter()
        .position(|i| i.work.is_some())
        .unwrap();
    assert_eq!(first, opening.days().len());
    let work = end.guild().inspections()[first].work.unwrap();
    let pending = opening.reserve(gpu, width).unwrap();
    let before = pending.settle(gpu, Response::Arrived, width).unwrap();
    let origin = before.circuit().origin().expect("delivery has no witness");
    assert_eq!(origin.witness, work.delivery.customer);
    assert_eq!(origin.subject, work.delivery.provider);
    let normal = Window::default();
    let yes = before.finish(gpu, normal, width).unwrap();
    prefix(&yes, end);
    let no = before
        .finish(
            gpu,
            Window {
                open: false,
                ..normal
            },
            width,
        )
        .unwrap();
    audience(&before, &yes, &no, origin.witness);
    let negative = no.advance(gpu, width).unwrap();
    let listener = end.guild().inspections()[first + 1].choice.unwrap().actor;
    service(work, &end.days()[first], out);
    access(&yes, &no, work, listener, out);
    let effect = versions(&yes, &no, work, listener, out);
    choice::compare(end, &negative, origin.subject, effect, out);
}
