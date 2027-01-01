//! The test owns the archive. A player gets only their own hearing record.
use hermeneutic_core::{
    chronicle::Chronicle,
    encounter::Outcome,
    resident::{Emotion, Perception, Signal},
    scene::{Act, Tone, Topic, Volume, dialogue::Hearing},
    trade::Promise,
};

const DAY: u64 = 86_400;

fn question(cut: &Chronicle, day: u32) -> Perception {
    let turn = cut.on(day).unwrap().encounter().unwrap();
    let Outcome::Spoken { event, speech } = turn.outcome() else {
        panic!("expected a public food inquiry")
    };
    let at = u64::from(day) * DAY;
    assert_eq!((event, turn.at()), (u64::from(day), at));
    assert_eq!(
        (turn.person(speech.author), speech.targets),
        (Some(7), None)
    );
    assert_eq!((speech.fact, speech.tick), (day, at as u32));
    assert_eq!((speech.act, speech.tone), (Act::Ask, Tone::Neutral));
    assert_eq!((speech.topic, speech.object), (Topic::Thing(3), None));
    assert_eq!((speech.volume, speech.intensity), (Volume::Normal, 5000));

    let heard = cut.witness(day, 42, 8).unwrap();
    assert_eq!(
        heard.hearing,
        Hearing::Direct {
            tick: speech.tick,
            fact: day,
            tone: Some(Tone::Neutral),
        }
    );
    assert_eq!(cut.witness(day, 42, 0), None);
    assert_eq!(cut.witness(day, 77, 8), None);
    let copy = heard.perception.unwrap();
    assert_eq!((copy.id, copy.at, copy.subject), (event, at, 3));
    assert_eq!(
        (copy.source, copy.recipient, copy.signal),
        (Some(7), 8, Signal::Surprise)
    );
    copy
}

fn purchase(cut: &Chronicle) {
    let issued = cut.on(10).unwrap();
    let sale = issued.sale().unwrap();
    assert_eq!((sale.event(), sale.owner(), sale.place()), (11, 7, 42));
    assert_eq!(
        (sale.bought_at(), sale.consumed_at()),
        (10 * DAY, Some(10 * DAY))
    );
    assert_eq!(
        (sale.price(), sale.debt(), sale.paid_at()),
        (100, 100, None)
    );
    assert_eq!(sale.due(), Some(12 * DAY));
    assert_eq!(issued.residents()[7].body().hunger.points, 8800);
    assert_eq!(cut.on(12).unwrap().sale(), Some(sale));
    assert_eq!(cut.current().sale(), Some(sale));
    assert_eq!(cut.current().accounts(), issued.accounts());
    assert!(cut.on(20).is_none());
}

pub(super) fn observe(cut: &Chronicle) {
    assert_eq!(cut.day(), 15);
    purchase(cut);
    let initial = question(cut, 10);
    let next = question(cut, 15);
    let reply = cut.current().credit().unwrap();
    assert_eq!(reply.promise, Promise::Broken);
    assert_eq!((reply.trust, reply.answer), (-3000, Act::Refuse));
    let missed = reply.memory.unwrap();
    assert_eq!((missed.id, missed.at, missed.subject), (11, 15 * DAY, 42));
    assert_eq!(
        (missed.source, missed.recipient, missed.signal),
        (Some(7), 8, Signal::Threat)
    );

    let before = &cut.on(14).unwrap().residents()[8];
    let witness = &cut.current().residents()[8];
    assert_eq!(before.memories(), [initial]);
    assert_eq!(witness.memories(), [initial, next, missed]);
    assert_eq!(before.feeling(Emotion::Fear).unwrap().level, 500);
    assert_eq!(witness.feeling(Emotion::Fear).unwrap().level, 3500);
    assert_eq!(witness.traits(), before.traits());
    assert!(cut.current().residents()[0].memories().is_empty());
}

pub(super) fn settled(whole: &Chronicle) {
    assert_eq!(whole.day(), 30);
    let unpaid = whole.on(19).unwrap();
    let paid = whole.on(20).unwrap();
    let sale = paid.sale().unwrap();
    assert_eq!(unpaid.sale().unwrap().debt(), 100);
    assert_eq!((sale.event(), sale.debt()), (11, 0));
    assert_eq!(
        (sale.due(), sale.paid_at()),
        (Some(12 * DAY), Some(20 * DAY))
    );
    let (old_shop, old_buyer) = unpaid.accounts();
    let (shop, buyer) = paid.accounts();
    assert_eq!((old_shop.cash, old_buyer.cash), (13600, 86410));
    assert_eq!((shop.cash, buyer.cash), (13700, 86310));
    assert_eq!(shop.food, old_shop.food);
    assert_eq!(whole.current().accounts(), (shop, buyer));
    assert_eq!(whole.current().sale(), Some(sale));
    let earlier = whole.on(15).unwrap();
    assert_eq!(earlier.credit().unwrap().answer, Act::Refuse);
    assert_eq!(
        whole.current().residents()[8].memories(),
        earlier.residents()[8].memories()
    );
}
