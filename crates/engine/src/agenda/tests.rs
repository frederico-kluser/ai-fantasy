//! Offline transport checks. No domain decisions are made here.
use super::*;
use crate::clock::Event;
const BID: Bid = Bid {
    id: 5,
    expected: 9,
    current: 10,
    price: 7,
    funds: 20,
    stock: 1,
};
const ROW: [u32; 24] = [
    4, 0, 1, 0, 6, 7, 8, 9, 1, 5, 0, 1, 2, 3, 0, 0, 0, 3, 0, 3, 11, 0, 4, 0,
];

fn clock() -> Clock {
    Clock {
        now: 0,
        seed: 1,
        cursor: 0,
        events: vec![Event {
            id: 5,
            actor: 1,
            phase: 2,
            resource: 3,
            priority: 0,
            start: 0,
            due: 3,
        }],
    }
}

fn read(row: &[u32]) -> Result<AgendaCut, SocietyError> {
    decode(
        &clock(),
        &request(&clock(), 4, &[BID]).unwrap(),
        &[BID],
        row,
    )
}

#[test]
fn given_a_quote_when_packing_then_append_the_two_revisions_and_limits() {
    let input = request(&clock(), 4, &[BID]).unwrap();
    assert_eq!(input[19..], [1, 5, 0, 9, 10, 7, 20, 1]);
}

#[test]
fn given_a_denial_when_reading_then_preserve_draw_and_next_decision() {
    let cut = read(&ROW).unwrap();
    assert_eq!(cut.tick.resolved[0].draw, 11);
    assert_eq!(
        cut.receipts,
        [Receipt {
            id: 5,
            fee: 0,
            retry_at: Some(4)
        }]
    );
}

#[test]
fn given_a_denial_with_fee_when_reading_then_refuse_the_entire_cut() {
    let mut forged = ROW;
    forged[21] = 1;
    assert_eq!(read(&forged), Err(SocietyError::Reply));
}

#[test]
fn given_a_replaced_event_when_reading_then_reject_the_echo() {
    let mut forged = ROW;
    forged[9] = 2;
    assert_eq!(read(&forged), Err(SocietyError::Reply));
}

#[test]
fn given_a_truncated_cut_when_reading_then_refuse_all_receipts() {
    assert_eq!(read(&ROW[..23]), Err(SocietyError::Reply));
}

#[test]
fn given_an_invalid_batch_when_submitting_then_never_start_a_worker() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    assert_eq!(gpu.society(Program::Agenda, &[], 64), Err(Error::Shape));
    assert_eq!(
        gpu.society(Program::Agenda, &[vec![0; 1518]], 64),
        Err(Error::Shape)
    );
    assert_eq!(
        gpu.resolve(Program::Agenda, &[0; 1518], 64),
        Err(Error::Shape.into())
    );
    assert_eq!(
        gpu.advance_pages(&clock(), 5, &[BID; 65], 64),
        Err(Error::Shape.into())
    );
    assert_eq!(
        gpu.advance_pages(&clock(), 5, &[BID], 63),
        Err(Error::Shape.into())
    );
}

#[test]
fn given_a_retry_bound_to_the_cut_when_reading_then_reject_the_drift() {
    let mut forged = ROW;
    forged[22] = 5;
    assert_eq!(read(&forged), Err(SocietyError::Reply));
}

#[test]
fn given_a_repriced_grant_when_reading_then_reject_the_fee() {
    let mut forged = ROW;
    forged[19] = 2;
    forged[21] = 8;
    forged[22] = 0;
    assert_eq!(read(&forged), Err(SocietyError::Reply));
}
