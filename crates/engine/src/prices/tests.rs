//! Fixed codec vectors. Domain results are exercised by check_prices on Metal.
use super::*;
use crate::{pickup::Account, resident::Need};

const KEY: Key = Key {
    actor: 7,
    product: 42,
    market: 1,
};
const RULES: Rules = Rules {
    learning: 2500,
    minimum: 175,
};
const BREAD: Listing = Listing {
    product: 42,
    offer: Offer {
        id: 85,
        revision: 3,
        place: 1,
        price: 5,
        opens: 10,
        closes: 700,
        stock: 1,
        seller: 9,
    },
};
const OPEN: [u32; WORDS] = [
    7, 42, 1, 2500, 175, 30, 700, 200, 4780, 10, 5, 0, 0, 0, 0, 0, 5, 7, 2, 85, 4, 1, 4, 10, 700,
    1, 9,
];
const PAID: [u32; WORDS] = [
    7, 42, 1, 2500, 175, 111, 625, 175, 10000, 111, 4, 111, 4, 31, 85, 4, 6, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0,
];

fn bid() -> Signal<'static> {
    let account = Account {
        actor: 7,
        cash: 10,
        hunger: Need {
            points: 8000,
            remainder: 17,
        },
    };
    Signal::Bid(Order {
        listing: BREAD,
        buyer: Balance { account, frozen: 2 },
        limit: 8,
        urgency: 1000,
        travel: 20,
        cost: 1,
        policy: Policy::Adaptive,
    })
}

fn paid() -> Receipt {
    Receipt {
        id: 31,
        actor: 7,
        at: 111,
        entry: Entry::Pay(30),
        status: Status::Applied,
        claim: None,
    }
}

#[test]
fn given_unknown_key_when_initialized_then_no_observation_is_invented() {
    let state = Prices::new(KEY, RULES);
    assert_eq!(state.key(), KEY);
    assert_eq!(state.at(), 0);
    assert_eq!(state.decision(), Decision::Unknown);
    assert_eq!(state.estimate(), None);
    assert_eq!(state.sale(), None);
    assert_eq!(state.observation(), None);
    assert_eq!(state.agreement(), None);
}

#[test]
fn given_distinct_signals_when_encoding_then_only_their_fields_are_present() {
    let profile = Signal::Origin {
        low: 500,
        high: 900,
    };
    assert_eq!(&wire::encode(1, profile).unwrap()[..4], &[1, 1, 500, 900]);
    assert_eq!(
        &wire::encode(10, Signal::Notice(BREAD)).unwrap()[..11],
        &[10, 2, 85, 3, 1, 5, 10, 700, 1, 9, 42]
    );
    assert_eq!(
        wire::encode(30, bid()),
        Ok([
            30, 3, 85, 3, 1, 5, 10, 700, 1, 9, 42, 7, 10, 2, 8, 1000, 20, 1, 1
        ])
    );
    assert_eq!(&wire::encode(80, Signal::Wait).unwrap()[..3], &[80, 5, 0]);
}

#[test]
fn given_ledger_rows_when_packed_then_payment_link_and_status_are_separate() {
    let mut row = [0; COMMAND];
    wire::evidence(&mut row, &paid(), 111, 110);
    assert_eq!(&row[10..17], &[31, 7, 111, 30, 1, 111, 110]);
    let other = Receipt {
        entry: Entry::Eat(30),
        status: Status::Closed,
        ..paid()
    };
    wire::evidence(&mut row, &other, 112, 0);
    assert_eq!(&row[10..17], &[31, 7, 111, 0, 4, 112, 0]);
}

#[test]
fn given_agreement_when_decoded_then_terms_and_private_limits_are_exact() {
    let mut s = Prices::new(KEY, RULES);
    s.accept(wire::encode(30, bid()).unwrap(), &OPEN).unwrap();
    assert_eq!([s.bid(), s.ask()], [7, 2]);
    assert_eq!(
        s.agreement(),
        Some(Offer {
            price: 4,
            revision: 4,
            ..BREAD.offer
        })
    );
    assert_eq!(s.sale(), None);
    assert_eq!(s.observation(), Some(Observation { at: 10, price: 5 }));
}

#[test]
fn given_realized_price_when_decoded_then_keep_the_payment_reference() {
    let mut s = Prices::new(KEY, RULES);
    let mut command = [0; COMMAND];
    command[..2].copy_from_slice(&[111, 4]);
    wire::evidence(&mut command, &paid(), 111, 110);
    s.accept(command, &PAID).unwrap();
    let observation = Observation { at: 111, price: 4 };
    assert_eq!(
        s.sale(),
        Some(Sale {
            observation,
            receipt: 31,
            lot: 85,
            revision: 4
        })
    );
    assert_eq!(s.estimate(), Some(625));
    assert_eq!(s.uncertainty(), 175);
    assert_eq!(s.confidence(), 10000);
}

#[test]
fn given_invalid_fields_when_decoding_then_reject_without_publication() {
    let mut s = Prices::new(KEY, RULES);
    let command = wire::encode(30, bid()).unwrap();
    assert_eq!(s.accept(command, &OPEN[..26]), Err(BAD));
    let mut invalid = OPEN;
    invalid[0] = 8;
    assert_eq!(s.accept(command, &invalid), Err(BAD));
    let mut invalid = OPEN;
    invalid[22] = 15;
    assert_eq!(s.accept(command, &invalid), Err(BAD));
    let mut invalid = OPEN;
    invalid[8] = 10001;
    assert_eq!(s.accept(command, &invalid), Err(BAD));
    let mut invalid = OPEN;
    invalid[9] = 31;
    assert_eq!(s.accept(command, &invalid), Err(BAD));
    let mut invalid = PAID;
    invalid[16] = 99;
    let mut payment = [0; COMMAND];
    payment[0] = 111;
    assert_eq!(s.accept(payment, &invalid), Err(BAD));
    assert_eq!(s, Prices::new(KEY, RULES));
}

#[test]
fn given_journal_when_parsed_then_retain_only_original_commands() {
    let initial = Prices::new(KEY, RULES);
    let mut s = initial.clone();
    let command = wire::encode(30, bid()).unwrap();
    s.accept(command, &OPEN).unwrap();
    let mut bytes = s.save();
    assert_eq!(wire::parse(&bytes), Ok((initial, vec![command])));
    bytes[17] ^= 1;
    assert_eq!(wire::parse(&bytes), Err(BAD));
    assert_eq!(wire::parse(&bytes[..4]), Err(BAD));
}

impl Prices {
    pub(crate) fn recorded_visit() -> Self {
        let mut prices = Self::new(KEY, RULES);
        let mut command = [0; COMMAND];
        command[..2].copy_from_slice(&[1296400, 4]);
        let payment = Receipt {
            id: 15031,
            at: 1296400,
            entry: Entry::Pay(15030),
            ..paid()
        };
        wire::evidence(&mut command, &payment, 1296400, 1296328);
        let mut realized = PAID;
        realized[5] = 1296400;
        realized[9..16].copy_from_slice(&[1296400, 3, 1296400, 3, 15031, 15010, 2]);
        prices.accept(command, &realized).unwrap();
        prices
    }
}

impl Prices {
    pub(crate) fn visit_with_other_lot() -> Self {
        let mut prices = Self::recorded_visit();
        prices.words[14] += 1;
        prices
    }

    pub(crate) fn visit_with_other_buyer() -> Self {
        let mut prices = Self::recorded_visit();
        prices.words[0] = 8;
        prices
    }
}

#[test]
fn given_a_visit_when_price_replay_fails_then_preserve_the_original_journal() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let original = Prices::recorded_visit();
    let bytes = original.save();
    assert_eq!(
        Prices::reopen(&gpu, &bytes, 17),
        Err(SocietyError::Transport(Error::Shape))
    );
    assert!(original.save() == bytes);
}

#[test]
fn given_a_full_price_journal_when_submitting_then_refuse_before_transport() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let mut prices = Prices::recorded_visit();
    prices.journal.resize(wire::LIMIT, prices.journal[0]);
    let before = prices.save();
    assert_eq!(
        prices.advance(&gpu, 1296401, bid(), 17),
        Err(SocietyError::Refused(Refusal::Capacity))
    );
    assert!(prices.save() == before);
}
