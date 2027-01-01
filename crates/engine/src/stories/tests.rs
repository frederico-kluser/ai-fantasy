//! Fixed query and output frames. Discovery itself is exercised on the device.
use super::*;
use crate::{
    loans::{Address, Outcome, Receipt, State},
    rumors::{Receipt as Heard, Style, Trace},
    turns::Terms,
};

const TRACE: Trace = Trace {
    owner: 9,
    id: 1,
    fact: 0x136_0000_0001,
    at: 310,
    root: (1, 60),
    previous: Some((1, 1)),
    occurrence: Some(CASE),
    style: Some(Style::Quote),
};
const CASE: u64 = 0x5a_0000_0001;
const QUERY: Query = Query {
    from: 0,
    as_of: 340,
    prefer: Kind::Refusal,
};
const KEY: Address = Address {
    observer: 9,
    evaluated: 7,
    proposition: CASE,
};
const TERMS: Terms = Terms {
    debtor: 7,
    creditor: 9,
    account: 7,
    good: 10,
    quantity: 1,
    amount: 5,
    due: 300,
    version: 1,
};
const FIRST: [u32; 14] = [1, 310, 1, 1, 2, 0, 1, 310, 1, 60, 0, 1, 1, 90];
const NEXT: [u32; 14] = [2, 330, 3, 3, 1, 0, 1, 330, 3, 61, 0, 1, 1, 90];

fn input(viewer: u32) -> Vec<u32> {
    let mut w = wire::header(viewer, QUERY, TERMS, CASE, KEY);
    w[6] = 112;
    w[23] = 32;
    w[15..20].copy_from_slice(&[7, 8, 1, 20, 600]);
    w[wire::NEWS..wire::NEWS + 14].copy_from_slice(&FIRST);
    w[wire::NEWS + 14..wire::NEWS + 28].copy_from_slice(&NEXT);
    w
}

fn row(kind: Kind, from: u32, through: u32) -> [u32; SIZE] {
    let mut r = [NONE; SIZE];
    r[..5].copy_from_slice(&[kind as u32, from, through, 7, 9]);
    r
}

fn debt() -> [u32; SIZE] {
    let mut r = row(Kind::Debt, 112, 340);
    r[9..11].copy_from_slice(&[3, 300]);
    r
}

fn rejection() -> [u32; SIZE] {
    let mut r = row(Kind::Refusal, 310, 322);
    r[9] = (-1200i32) as u32;
    r[14..20].copy_from_slice(&FIRST[..6]);
    r
}

fn dispute() -> [u32; SIZE] {
    let mut r = row(Kind::Contested, 310, 330);
    r[14..20].copy_from_slice(&FIRST[..6]);
    r[28..34].copy_from_slice(&NEXT[..6]);
    r
}

fn hire() -> biography::Row {
    biography::Row {
        kind: biography::Kind::Hire,
        at: 20,
        until: 341,
        place: 1,
        actor: Some(7),
        target: Some(8),
        organization: None,
        amount: None,
        origin: None,
    }
}

fn payment() -> Receipt {
    let state = State {
        at: 180,
        revision: 2,
        due: 300,
        debtor_cash: 3,
        creditor_cash: 12,
        payroll: 5,
        debt: 3,
        right: 3,
        first_late: None,
        paid_at: None,
        delivered_at: Some(112),
        overdue: false,
    };
    Receipt {
        id: 1,
        actor: 7,
        outcome: Outcome::Paid,
        state,
        amendment: None,
    }
}

#[test]
fn given_a_signed_cut_when_framed_then_keep_both_namespaces_and_all_postings() {
    let mut w = input(9);
    wire::payments(&mut w, &[payment()]).unwrap();
    wire::roles(&mut w, &[hire()]).unwrap();
    assert_eq!(w.len(), 1176);
    assert_eq!(
        w[..15],
        [9, 0, 340, 3, 7, 9, 112, 5, 300, 1, 90, 9, 7, 1, 90]
    );
    assert_eq!(w[20..24], [1, 1, 0, 32]);
    assert_eq!(w[wire::PAY..wire::PAY + 4], [180, 3, 300, NONE]);
    assert_eq!(w[wire::HIRE..wire::HIRE + 7], [2, 20, 341, 1, 7, 8, NONE]);
    assert_eq!(
        wire::payments(&mut w, &[payment(); 65]),
        Err(Error::Capacity)
    );
    assert_eq!(wire::roles(&mut w, &[hire(); 65]), Err(Error::Capacity));
}

#[test]
fn given_a_public_copy_when_attaching_technical_links_then_preserve_local_number() {
    let receipt = Heard {
        id: 1,
        at: 310,
        speaker: Some(1),
        source: Some(1),
        version: Some(Version::Missed),
        target: None,
        fidelity: 8000,
        weight: 6400,
    };
    assert_eq!(wire::claim(receipt, TRACE), FIRST);
}

#[test]
fn given_a_private_job_when_receiving_then_require_an_authorized_role_row() {
    let mut w = input(9);
    let mut r = debt();
    r[5..8].copy_from_slice(&[8, 1, 20]);
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    wire::roles(&mut w, &[hire()]).unwrap();
    let result = projection::read(&w, &r).unwrap();
    assert_eq!(
        result[0].context,
        Some(Employment {
            employer: 8,
            place: 1,
            hired_at: 20,
            event: None
        })
    );
    r[8] = 12;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r[5] = NONE;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
}

#[test]
fn given_confirmation_when_a_personal_result_includes_sale_ids_then_reject_it() {
    let mut r = debt();
    let expected = Evidence::Balance {
        remaining: 3,
        due: 300,
        origin: None,
    };
    assert_eq!(
        projection::read(&input(7), &r).unwrap()[0].evidence,
        expected
    );
    assert_eq!(projection::read(&input(3), &r), Err(Error::Reply));
    r[11..14].copy_from_slice(&[32, 1, 90]);
    assert_eq!(projection::read(&input(9), &r), Err(Error::Reply));
    let tech = projection::read(&input(NONE), &r).unwrap();
    assert_eq!(
        tech[0].evidence,
        Evidence::Balance {
            remaining: 3,
            due: 300,
            origin: Some(Financing {
                collection: 32,
                request: CASE
            })
        }
    );
    r[13] = 91;
    assert_eq!(projection::read(&input(NONE), &r), Err(Error::Reply));
}

#[test]
fn given_causal_links_when_decoded_then_preserve_only_authorized_names() {
    let mut r = rejection();
    let mine = projection::read(&input(9), &r).unwrap();
    let Evidence::Refusal {
        cause,
        delta,
        reply,
    } = mine[0].evidence
    else {
        panic!("shape")
    };
    assert_eq!((cause.diagnostics, delta, reply), (None, -1200, None));
    r[12..14].copy_from_slice(&[2, 320]);
    r[14..28].copy_from_slice(&FIRST);
    assert_eq!(projection::read(&input(9), &r), Err(Error::Reply));
    let history = projection::read(&input(NONE), &r).unwrap();
    let Evidence::Refusal { cause, reply, .. } = history[0].evidence else {
        panic!("shape")
    };
    assert_eq!(reply, Some(0x140_0000_0002));
    assert_eq!(cause.diagnostics.unwrap().root, (1, 60));
    r[25] = 6;
    assert_eq!(projection::read(&input(NONE), &r), Err(Error::Reply));
}

#[test]
fn given_conflicting_transmissions_when_reading_then_keep_both_hearings() {
    let mut r = dispute();
    let w = input(9);
    let result = projection::read(&w, &r).unwrap();
    let Evidence::Contested { left, right } = result[0].evidence else {
        panic!("shape")
    };
    assert_eq!(
        (left.version, right.version),
        (Version::Missed, Version::Kept)
    );
    assert_eq!((left.receipt, right.receipt), (1, 2));
    assert_eq!((left.diagnostics, right.diagnostics), (None, None));
    r[39] = 1;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = dispute();
    r[2] = 331;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
}

#[test]
fn given_a_malformed_story_when_a_reference_is_foreign_then_drop_the_entire_page() {
    let w = input(9);
    let mut r = rejection();
    r[3] = 6;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[14] = 17;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[15] = 300;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[1] = 308;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = row(Kind::Breach, 301, 341);
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = row(Kind::Breach, 301, 340);
    r[0] = 5;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    assert_eq!(projection::read(&w, &r[..41]), Err(Error::Reply));
    assert_eq!(projection::read(&w, &[0; SIZE * 33]), Err(Error::Reply));
}

#[test]
fn given_device_errors_when_forwarded_then_keep_the_failing_domain() {
    assert_eq!(
        Error::from(SocietyError::Reply),
        Error::Device(SocietyError::Reply)
    );
    assert_eq!(
        Error::from(biography::Error::Scope),
        Error::History(biography::Error::Scope)
    );
}

#[test]
fn given_a_request_when_binding_the_creditor_then_reject_every_crossed_role() {
    let wrong = crate::turns::Will::idle(7);
    let right = crate::turns::Will::idle(9);
    assert_eq!(
        answer::checked(KEY, Some(7), Some(9), Some(&right)),
        Ok(KEY)
    );
    assert_eq!(
        answer::checked(KEY, Some(7), Some(9), None),
        Err(Error::Scope)
    );
    assert_eq!(
        answer::checked(KEY, Some(7), Some(9), Some(&wrong)),
        Err(Error::Scope)
    );
    assert_eq!(
        answer::checked(KEY, Some(4), Some(9), Some(&right)),
        Err(Error::Scope)
    );
    assert_eq!(
        answer::checked(KEY, Some(7), None, Some(&right)),
        Err(Error::Scope)
    );
}

#[test]
fn given_a_credit_answer_when_binding_the_report_then_preserve_each_fact_and_reject_other_owners() {
    use crate::{rumors::Decision, scene::Act, turns::Will};
    let request = 0x140_0000_0001;
    let turn = answer::Answer {
        id: request + 1,
        at: 322,
        speaker: Some(9),
        target: Some(7),
        act: Act::Refuse,
        due: Some(700),
        answered: Some(request),
    };
    let mut actor = Will::idle(9);
    actor.trust = -3200;
    actor.resources = 10;
    let mut row = answer::record(turn, actor, KEY, (320, request));
    let d = Decision {
        receipt: 1,
        before: Act::Accept,
        after: Act::Refuse,
        delta: -1200,
    };
    assert_eq!(
        answer::cite(&mut row, d, Trace { owner: 2, ..TRACE }),
        Err(Error::Scope)
    );
    assert_eq!(
        answer::cite(&mut row, d, Trace { id: 2, ..TRACE }),
        Err(Error::Scope)
    );
    assert_eq!(row[15..22], [0; 7]);
    answer::cite(&mut row, d, TRACE).unwrap();
    assert_eq!(
        row[..15],
        [322, 2, 320, 9, 7, 12, 700, 10, 0, 0, 0, 9, 7, 1, 90]
    );
    assert_eq!(row[15..22], [1, 1, 310, 11, 12, 310, (-1200i32) as u32]);
    assert_eq!(row[22..], [(-3200i32) as u32, 320, 1, 320, 1, 320]);
}

#[test]
fn given_a_private_response_when_actor_or_time_is_crossed_then_reject_the_row() {
    let mut w = input(9);
    let mut r = rejection();
    r[4] = 1;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[1] = 311;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[1] = 323;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    r[19] = 1;
    w[wire::NEWS + 5] = 1;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = rejection();
    w = input(9);
    w[1] = 311;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    assert_eq!(projection::read(&input(7), &r), Err(Error::Reply));
}

#[test]
fn given_a_dispute_when_the_last_receipt_changes_then_reject_swapped_views() {
    let w = input(9);
    let mut r = dispute();
    r[1] = 309;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = dispute();
    r[32] = 4;
    let mut changed = w.clone();
    changed[wire::NEWS + 18] = 4;
    assert_eq!(projection::read(&changed, &r), Err(Error::Reply));
    r = dispute();
    r[32] = 3;
    changed[wire::NEWS + 18] = 3;
    assert_eq!(
        projection::read(&changed, &r).unwrap()[0].kind,
        Kind::Contested
    );
    r[12] = 1;
    assert_eq!(projection::read(&changed, &r), Err(Error::Reply));
}

#[test]
fn given_a_hire_when_technical_provenance_escapes_then_reject_it() {
    let mut w = input(9);
    wire::roles(&mut w, &[hire()]).unwrap();
    let mut r = debt();
    r[5..8].copy_from_slice(&[55, 1, 20]);
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = debt();
    r[11] = 32;
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    w = input(NONE);
    r[11..14].copy_from_slice(&[33, 1, 90]);
    assert_eq!(projection::read(&w, &r), Err(Error::Reply));
    r = debt();
    r[0] = 2;
    assert_eq!(
        projection::read(&input(9), &r).unwrap()[0].kind,
        Kind::Breach
    );
}

#[test]
fn given_a_truncated_third_finding_when_read_then_discard_the_entire_cut() {
    let w = input(9);
    let mut breach = debt();
    breach[..2].copy_from_slice(&[Kind::Breach as u32, 301]);
    let mut broken = [debt(), breach].concat();
    broken.extend_from_slice(&rejection()[..5]);
    assert_eq!(broken.len(), 89);
    assert_eq!(projection::read(&w, &broken), Err(Error::Reply));
}
