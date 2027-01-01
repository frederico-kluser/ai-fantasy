//! Fixed HCF1 records and replies. All monetary decisions remain on device.
use super::*;
use crate::pickup::Claim;

const PAYMENT: [u32; 20] = [1, 180, 1, 7, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const OUT: [u32; 27] = [
    1, 1, 180, 2, 300, 0, 12, 8, 3, 3, 0, 0, 112, 0, 1, 180, 2, 300, 0, 12, 8, 3, 3, 0, 0, 112, 0,
];
const KEY: Address = Address {
    observer: 9,
    evaluated: 7,
    proposition: 0x4_0000_0001,
};
const VIEW: [u32; 16] = [
    1,
    1,
    301,
    2,
    (-1200i32) as u32,
    (-3000i32) as u32,
    1,
    1,
    0,
    (-1200i32) as u32,
    (-3200i32) as u32,
    (-3200i32) as u32,
    0,
    (-5000i32) as u32,
    (-5000i32) as u32,
    0,
];

fn header() -> Vec<u32> {
    let mut w = vec![0; HEAD];
    w[..30].copy_from_slice(&[
        0, 0, 8, 50, 2, 10, 8, 0, 0, 0, 9, 7, 7, 10, 1, 5, 300, 1, 92, 1, 4, 1, 4, 2, 4, 10, 3, 9,
        5, 1,
    ]);
    w[32..61].copy_from_slice(&[
        1, 112, 2, 10, 8, 0, 0, 0, 10, 3, 9, 5, 1, 30, 7, 110, 1, 1, 10, 3, 5, 300, 4, 5, 32, 7,
        112, 1, 30,
    ]);
    w
}

fn private() -> Vec<u32> {
    let mut w = vec![0; HEAD];
    w[..8].copy_from_slice(&[1, 0, 9, 7, 1, 4, (-2000i32) as u32, 9]);
    let mut r = [0; ROW];
    r[..7].copy_from_slice(&[1, 301, 9, 7, 1, 4, 2]);
    wire::append(&w, r)
}

fn command(action: Action) -> Command {
    Command {
        id: 1,
        actor: 7,
        at: 180,
        revision: 1,
        action,
    }
}

fn posted() -> Contract {
    reply::book(wire::append(&header(), PAYMENT), &OUT)
        .unwrap()
        .0
}

#[test]
fn given_a_sealed_origin_when_read_then_preserve_the_facts_and_accounts() {
    let book = posted();
    assert_eq!(book.origin(), KEY.proposition);
    assert_eq!(book.acceptance(), 0x4_0000_0002);
    assert_eq!(
        book.terms(),
        Terms {
            creditor: 9,
            debtor: 7,
            account: 7,
            good: 10,
            quantity: 1,
            amount: 5,
            due: 300,
            version: 1
        }
    );
    assert_eq!(book.sale(), Some((30, 32)));
    assert_eq!(book.state().delivered_at, Some(112));
    assert_eq!(book.receipts()[0].outcome, Outcome::Paid);
    assert_eq!(wire::parse(&book.save(), 0).unwrap(), book.words);
    assert_eq!(format!("{book:?}"), "Contract { .. }");
}

#[test]
fn given_a_voucher_record_when_encoded_then_preserve_the_original_reference() {
    let mut w = vec![0; HEAD];
    let order = PickupReceipt {
        id: 30,
        actor: 7,
        at: 110,
        status: Status::Applied,
        entry: Entry::Reserve {
            objective: 1,
            plan: 1,
            offer: 10,
            revision: 3,
            price: 5,
            until: 120,
            terms: Price::Credit { due: 300 },
        },
        claim: Some(Claim {
            stage: Stage::Taken,
            changed_at: 112,
            amount: 5,
            pending: None,
        }),
    };
    let collection = PickupReceipt {
        id: 32,
        at: 112,
        entry: Entry::Collect(30),
        claim: None,
        ..order
    };
    wire::evidence(&mut w, order, collection).unwrap();
    assert_eq!(w[45..], header()[45..]);
}

#[test]
fn given_a_resubmission_when_decoded_then_drop_only_the_replay_copy() {
    let original = posted();
    let words = wire::append(&original.words, PAYMENT);
    let (book, receipt) = reply::book(words, &OUT).unwrap();
    assert_eq!(book, original);
    assert_eq!(receipt, Some(original.receipts()[0]));
}

#[test]
fn given_bad_receipt_links_when_replaying_then_reject_the_frame() {
    let w = wire::append(&header(), PAYMENT);
    let mut out = OUT;
    out[1] = 2;
    assert_eq!(reply::book(w.clone(), &out), Err(BAD));
    out[1] = 1;
    out[14] = 3;
    assert_eq!(reply::book(w.clone(), &out), Err(BAD));
    out[14] = 1;
    out[16] = 4;
    assert_eq!(reply::book(w.clone(), &out), Err(BAD));
    assert_eq!(reply::book(w, &out[..26]), Err(BAD));
}

#[test]
fn given_invalid_balances_when_decoding_then_refuse_malformed_state() {
    let w = wire::append(&header(), PAYMENT);
    let mut out = OUT;
    out[8] = 4;
    assert_eq!(reply::book(w.clone(), &out), Err(BAD));
    out[8] = 3;
    out[13] = 2;
    assert_eq!(reply::book(w.clone(), &out), Err(BAD));
    out[13] = 0;
    out[6] = 10;
    assert_eq!(reply::book(w, &out), Err(BAD));
}

#[test]
fn given_an_observation_when_reopened_then_preserve_identity_and_both_profiles() {
    let (opinion, delta) = reply::opinion(private(), &VIEW).unwrap();
    assert_eq!(delta, -1200);
    assert_eq!(opinion.address(), KEY);
    assert_eq!(wire::address(KEY), [9, 7, 1, 4]);
    assert_eq!(opinion.state().legacy.total, -5000);
    assert_eq!(opinion.state().revised.answer, Act::Refuse);
    assert_eq!(wire::parse(&opinion.save(), 1).unwrap(), opinion.words);
    assert_eq!(wire::parse(&opinion.save(), 0), Err(BAD));
}

#[test]
fn given_an_impossible_private_answer_when_decoded_then_return_no_view() {
    let mut v = VIEW;
    v[15] = 9;
    assert_eq!(reply::opinion(private(), &v).err(), Some(BAD));
    v[15] = 1;
    v[14] = 10001;
    assert_eq!(reply::opinion(private(), &v).err(), Some(BAD));
    assert_eq!(reply::opinion(private(), &v[..15]).err(), Some(BAD));
}

#[test]
fn given_a_damaged_or_noncanonical_record_when_parsed_then_refuse_it() {
    let mut bytes = posted().save();
    bytes[12] ^= 1;
    assert_eq!(wire::parse(&bytes, 0), Err(BAD));
    assert_eq!(wire::parse(&[], 0), Err(BAD));
    let mut w = posted().words;
    w[HEAD + 8] = 1;
    assert_eq!(wire::parse(&wire::pack(&w), 0), Err(BAD));
    assert_eq!(wire::parse(&wire::pack(&w[..HEAD + 3]), 0), Err(BAD));
    w[63] = 1;
    assert_eq!(wire::parse(&wire::pack(&w), 0), Err(BAD));
    w[1] = 1;
    assert_eq!(wire::parse(&wire::pack(&w), 0), Err(BAD));
}

#[test]
fn given_command_variants_when_encoded_then_preserve_minor_units_and_tags() {
    assert_eq!(wire::command(command(Action::Pay(2))), PAYMENT);
    let choice = wire::command(command(Action::Decide { protected: 1 }));
    assert_eq!(choice[..7], [1, 180, 1, 7, 2, 1, 0]);
    assert_eq!(wire::command(command(Action::Wage(3)))[4..7], [3, 3, 0]);
    assert_eq!(wire::command(command(Action::Review))[4..7], [5, 0, 0]);
}

#[test]
fn given_an_extension_when_decoded_then_bind_the_new_acceptance() {
    let mut row = PAYMENT;
    row[3..].copy_from_slice(&[9, 4, 9, 7, 7, 10, 1, 5, 500, 1, 180, 1, 12, 1, 12, 2, 12]);
    let w = wire::append(&header(), row);
    let mut out = OUT;
    out[2..].copy_from_slice(&[
        180, 2, 500, 2, 10, 8, 5, 5, 0, 0, 112, 0, 4, 180, 2, 500, 2, 10, 8, 5, 5, 0, 0, 112, 0,
    ]);
    let (book, r) = reply::book(w, &out).unwrap();
    assert_eq!(r.unwrap().amendment, Some(0xc_0000_0002));
    assert_eq!(wire::parse(&book.save(), 0).unwrap(), book.words);
}
