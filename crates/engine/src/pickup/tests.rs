//! Frozen framing examples, no CPU execution of the ledger.
use super::*;

const SHOP: Offer = Offer {
    id: 40,
    revision: 3,
    place: 11,
    price: 2,
    opens: 7,
    closes: 150,
    stock: 1,
    seller: 5,
};
const BUYER: Account = Account {
    actor: 7,
    cash: 5,
    hunger: Need {
        points: 2000,
        remainder: 1,
    },
};
const SELLER: Account = Account {
    actor: 5,
    cash: 10,
    ..BUYER
};
const BASE: [u32; 15] = [1, 0, 0, 0, 0, 7, 5, 0, 2000, 1, 5, 10, 0, 2000, 1];
const REQUEST: [u32; OP] = [
    12, 6, 7, 3, 1, 0, 40, 200, 1, 7, 21, 1, 40, 3, 2, 11, 1, 7, 150, 10,
];
const PAYMENT: [u32; OP] = [13, 7, 7, 3, 2, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const PICKUP: [u32; OP] = [
    14, 8, 7, 3, 3, 6, 11, 1, 1, 7, 7, 0x80000000, 5, 0, 0, 13, 14, 0, 0, 0,
];
const CLAIM: [u32; 7] = [20, 1, 4, 14, 0, 0, 2];
const PAID: [u32; 7] = [40, 1, 0, 0, 0, 0, 0];
const TAKEN: [u32; 7] = [60, 1, 0, 0, 0, 0, 0];
const EVENT: Event = Event {
    id: 0x7_8000_0000,
    actor: 7,
    phase: 5,
    resource: 0,
    priority: 0,
    start: 13,
    due: 14,
};
const GRANT: Resolution = Resolution {
    event: EVENT,
    granted: true,
    draw: 28,
};

fn setup() -> Vec<u32> {
    input::initial(SHOP, &[BUYER, SELLER]).unwrap()
}

fn op(id: u32, action: Action<'static>) -> Operation<'static> {
    Operation {
        id,
        actor: 7,
        revision: 3,
        action,
    }
}

fn request() -> Vec<u32> {
    let mut w = setup();
    w[9] = 14;
    w.extend(REQUEST);
    w.extend(PAYMENT);
    w.extend(PICKUP);
    w
}

fn response() -> Vec<u32> {
    let mut rows = BASE.to_vec();
    rows[..5].copy_from_slice(&[0, 0, 0, 1, 0]);
    rows.extend(CLAIM);
    rows.extend(PAID);
    rows.extend(TAKEN);
    rows
}

fn fixture() -> Ledger {
    reply::decode(&request(), &response()).unwrap()
}

// Quiet lot at the same second as the separate paid fixture below.
pub(crate) fn stocked() -> Ledger {
    let mut words = setup();
    words[9] = 13;
    reply::decode(&words, &BASE).unwrap()
}

// Paid prefix of the same frozen credit pickup for physical transport tests.
pub(crate) fn paid() -> Ledger {
    let mut words = request();
    words.truncate(60);
    words[9] = 13;
    let mut rows = response();
    rows.truncate(29);
    rows[..5].copy_from_slice(&[0, 0, 1, 0, 0]);
    rows[15..22].copy_from_slice(&[20, 1, 2, 13, 7, 14, 2]);
    reply::decode(&words, &rows).unwrap()
}

#[test]
fn given_a_closed_journal_when_reopened_then_restore_the_canonical_input() {
    let ledger = fixture();
    let words = input::parse(&ledger.save()).unwrap();
    assert_eq!(words[10..12], [80, 14]);
    assert_eq!(words[12..], request()[12..]);
    assert_eq!(ledger, reply::decode(&words, &response()).unwrap());
    assert_eq!(ledger.balance(7).unwrap().account, BUYER);
    assert_eq!(ledger.lot().carried, 1);
    assert_eq!(ledger.receipts().len(), 3);
}

#[test]
fn given_a_credit_pickup_when_exported_then_both_rows_are_from_one_cut() {
    let ledger = fixture();
    let v = ledger.voucher(6, 8).unwrap();
    assert_eq!(v.at(), 14);
    assert_eq!(v.offer(), SHOP);
    assert_eq!(
        v.order().claim,
        Some(Claim {
            stage: Stage::Taken,
            amount: 2,
            changed_at: 14,
            pending: None
        })
    );
    assert_eq!(
        v.order().entry,
        Entry::Reserve {
            objective: 21,
            plan: 1,
            offer: 40,
            revision: 3,
            price: 2,
            until: 40,
            terms: Terms::Credit { due: 200 }
        }
    );
    assert_eq!(v.collection().entry, Entry::Collect(6));
    assert_eq!(v.collection().at, 14);
    assert_eq!(ledger.voucher(6, 80), Err(Error::Shape.into()));
}

#[test]
fn given_a_pending_pickup_when_decoded_then_preserve_event_identity() {
    let mut rows = response();
    rows[..5].copy_from_slice(&[0, 0, 1, 0, 0]);
    rows[15..22].copy_from_slice(&[20, 1, 2, 13, 7, 14, 2]);
    rows[30] = 5;
    let ledger = reply::decode(&request(), &rows).unwrap();
    assert_eq!(
        ledger.receipt(6).unwrap().claim.unwrap().pending,
        Some(EVENT)
    );
    assert_eq!(ledger.receipt(8).unwrap().status, Status::Denied);
    rows[20] = 0;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
}

#[test]
fn given_a_partial_or_modified_archive_when_parsed_then_reject_it() {
    let mut bytes = fixture().save();
    assert_eq!(input::parse(&bytes[..8]), Err(BAD));
    bytes[12] ^= 1;
    assert_eq!(input::parse(&bytes), Err(BAD));
    let mut words = fixture().words;
    words[79] = 1;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[79] = 0;
    words[10] = 81;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[10] = 79;
    assert_eq!(input::parse(&input::pack(&words[..79])), Err(BAD));
}

#[test]
fn given_unknown_tags_or_stray_claims_when_decoded_then_refuse_the_response() {
    let mut rows = response();
    rows[16] = 9;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[16] = 1;
    rows[17] = 8;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[17] = 4;
    rows[24] = 1;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
}

#[test]
fn given_a_misaligned_or_reused_record_when_decoded_then_refuse_the_response() {
    let mut rows = response();
    rows[22] = 20;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[22] = 21;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[22] = u32::MAX;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    assert_eq!(reply::decode(&request(), &rows[..35]), Err(BAD));
    assert_eq!(reply::decode(&request(), &rows[..29]), Err(BAD));
    assert_eq!(reply::decode(&request(), &rows[..4]), Err(BAD));
}

#[test]
fn given_the_wrong_account_or_a_malformed_need_when_decoded_then_refuse_the_response() {
    let mut rows = BASE;
    rows[5] = 0;
    assert_eq!(reply::decode(&setup(), &rows), Err(BAD));
    rows[5] = 7;
    rows[9] = 3600;
    assert_eq!(reply::decode(&setup(), &rows), Err(BAD));
}

#[test]
fn given_collection_and_payment_when_encoded_then_preserve_all_references() {
    let payment = op(7, Action::Pay(6));
    let collect = op(
        8,
        Action::Collect {
            order: 6,
            grant: GRANT,
            place: 11,
            access: true,
        },
    );
    let mut w = setup();
    w.extend(REQUEST);
    let a = input::append(&w, 13, &[payment]).unwrap();
    assert_eq!(a[40..], PAYMENT);
    let b = input::append(&a, 14, &[collect]).unwrap();
    assert_eq!(b[60..], PICKUP);
}

#[test]
fn given_multiple_commands_when_encoded_then_keep_padding_zero() {
    let batch = [
        op(
            9,
            Action::Cancel {
                order: 6,
                authorized: true,
            },
        ),
        op(10, Action::Retry(6)),
        op(11, Action::Eat(6)),
        op(12, Action::Repay(6)),
        op(13, Action::Send { to: 5, amount: 4 }),
    ];
    let mut w = input::append(&setup(), 15, &batch).unwrap();
    assert_eq!(w[24..28], [5, 6, 1, 0]);
    assert_eq!(w[44..47], [4, 6, 0]);
    assert_eq!(w[64..67], [6, 6, 0]);
    assert_eq!(w[84..87], [7, 6, 0]);
    assert_eq!(w[104..108], [8, 5, 4, 0]);
    w[10] = 120;
    w[11] = 15;
    assert_eq!(input::parse(&input::pack(&w)).unwrap(), w);
}

#[test]
fn given_capacity_or_time_overflow_when_encoded_then_fail_before_submission() {
    let full = Err(SocietyError::Refused(Refusal::Capacity));
    assert_eq!(input::initial(SHOP, &[BUYER; 17]), full);
    assert_eq!(
        input::append(&setup(), 11, &[op(1, Action::Eat(1)); 65]),
        full
    );
    let grant = Resolution {
        event: Event {
            due: u64::MAX,
            ..EVENT
        },
        ..GRANT
    };
    let collect = op(
        8,
        Action::Collect {
            order: 6,
            grant,
            place: 11,
            access: true,
        },
    );
    assert_eq!(
        input::append(&setup(), 15, &[collect]),
        Err(Error::Shape.into())
    );
}

// Independently frozen HCP1 opening and two operations for EXE-01 framing.
impl Ledger {
    pub(crate) fn recorded_visit() -> Self {
        let words = [
            2, 15010, 2, 1, 3, 1296323, 1296600, 1, 9, 1296400, 20, 0, 7, 5, 0, 0, 9, 15, 0, 0,
            1296328, 15030, 7, 2, 1, 0, 1296450, 0, 0, 7, 15020, 1, 15010, 2, 3, 1, 7, 1296327,
            1296400, 0, 1296400, 15031, 7, 2, 2, 15030, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let reply = [
            0, 0, 1, 0, 0, 7, 2, 0, 0, 0, 9, 18, 0, 0, 0, 20, 1, 2, 1296400, 15031, 1296401, 0, 40,
            1, 0, 0, 0, 0, 0,
        ];
        reply::decode(&words, &reply).unwrap()
    }
}

impl Ledger {
    pub(crate) fn visit_receipt_mut(&mut self, id: u32) -> &mut Receipt {
        self.receipts.iter_mut().find(|r| r.id == id).unwrap()
    }
}

#[test]
fn given_a_paid_journal_when_checking_the_opening_then_require_all_original_accounts() {
    let ledger = paid();
    assert!(ledger.began_with(&[BUYER, SELLER]));
    assert!(!ledger.began_with(&[]));
    assert!(!ledger.began_with(&[BUYER, SELLER, Account { actor: 8, ..BUYER }]));
    assert!(!ledger.began_with(&[SELLER, BUYER]));
}

#[test]
fn given_resealed_non_boolean_claim_or_pickup_flags_when_parsing_then_refuse() {
    let mut words = fixture().words;
    words[25] = 1;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[25] = 0;
    words[28] = 2;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[28] = 1;
    words[67] = 2;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[67] = 1;
    words[68] = 2;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
}

#[test]
fn given_a_resealed_ledger_when_the_account_count_or_cut_time_diverges_then_refuse() {
    let mut words = fixture().words;
    words[0] = 1;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
    words[0] = 2;
    words[11] += 1;
    assert_eq!(input::parse(&input::pack(&words)), Err(BAD));
}

#[test]
fn given_a_claim_reply_when_time_or_principal_exceeds_the_cut_then_refuse() {
    let mut rows = response();
    rows[18] += 1;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[18] -= 1;
    rows[21] += 1;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
}

#[test]
fn given_a_balance_reply_when_frozen_cash_or_hunger_is_impossible_then_refuse() {
    let mut rows = response();
    rows[7] = rows[6] + 1;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
    rows[7] = 0;
    rows[8] = 10001;
    assert_eq!(reply::decode(&request(), &rows), Err(BAD));
}
