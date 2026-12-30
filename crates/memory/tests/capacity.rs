//! HCQ6 capacity barriers and complete readback checks.

#[path = "../src/capacity/vectors.rs"]
mod vectors;
use hermeneutic_memory::capacity::{Failure, Reservations, initial, verify};
use vectors::reference;

const BASE: u64 = 0x1_0010;

#[test]
fn given_four_producers_when_uploading_then_every_unwritten_word_is_poisoned() {
    let frame = initial(256, 65, 64);
    assert_eq!(
        &frame[..12],
        &[0x3651_4348, 1, 1, 1, 256, 64, 4, 0, 11, 17, 19, 18]
    );
    assert_eq!(&frame[12..], &[0xd3d3_d3d3; 116]);
}

fn check_readback(width: u32, items: u32, limit: u32, op: u32) {
    let mut frame = reference(width, items, limit, op);
    assert_eq!(verify(width, items, limit, op, &frame), Ok(()));
    for word in 0..128 {
        frame[word] ^= 1;
        assert_eq!(verify(width, items, limit, op, &frame), Err(word));
        frame[word] ^= 1;
    }
}

fn check_width(width: u32) {
    for (items, limit) in [(63, 64), (64, 64), (65, 65)] {
        check_readback(width, items, limit, 1);
        check_readback(width, items, limit, 2);
    }
    check_readback(width, 65, 64, 1);
}

#[test]
fn given_all_reviewed_cases_when_corrupting_any_word_then_identify_its_position() {
    [64, 128, 256].into_iter().for_each(check_width);
}

#[test]
fn given_overflow_when_requesting_emit_then_reject_even_with_an_unchanged_tail() {
    let mut refused = reference(128, 65, 64, 1);
    refused[2] = 2;
    assert_eq!(verify(128, 65, 64, 2, &refused), Err(2));
}

#[test]
fn given_bad_parameters_when_verifying_then_reject_before_inspecting_payload() {
    let frame = [0; 128];
    assert_eq!(verify(32, 63, 64, 1, &frame), Err(4));
    assert_eq!(verify(64, 63, 0, 1, &frame), Err(5));
    assert_eq!(verify(64, 64, 65, 1, &frame), Err(5));
    assert_eq!(verify(64, 63, 64, 3, &frame), Err(2));
    assert_eq!(verify(64, u32::MAX, 64, 1, &frame), Err(11));
    assert_eq!(verify(64, 0, 64, 1, &frame), Err(11));
}

#[test]
fn given_several_discrepancies_when_reading_a_refusal_then_report_the_first_word() {
    let mut frame = reference(64, 65, 64, 1);
    frame[14] = 2;
    frame[32] = 0;
    assert_eq!(verify(64, 65, 64, 1, &frame), Err(14));
}

fn refused(index: u32, requested: u64) -> Failure {
    Failure::Reservation {
        index,
        requested,
        available: 0,
    }
}

fn retry() {
    let mut claims = Reservations::open(BASE, 0).unwrap();
    assert_eq!(claims.output(64, 256), Ok(()));
    assert_eq!(claims.check(BASE, true), Ok(()));
    assert_eq!(claims.finish(), Ok(()));
}

#[test]
fn given_a_failed_count_reservation_when_opening_then_report_the_first_refusal_and_unwind() {
    assert_eq!(Reservations::open(BASE, 2).err(), Some(refused(2, 96)));
    retry();
    assert_eq!(Reservations::open(BASE, 3).err(), Some(refused(3, 32)));
    retry();
}

#[test]
fn given_a_failed_output_reservation_when_emitting_then_release_without_retrying() {
    let mut claims = Reservations::open(BASE, 4).unwrap();
    assert_eq!(claims.check(BASE, false), Ok(()));
    assert_eq!(claims.output(64, 256), Err(refused(4, 256)));
    assert_eq!(claims.output(64, 256), Err(Failure::State));
    assert_eq!(claims.check(BASE, true), Err(Failure::State));
    assert_eq!(claims.finish(), Ok(()));
    retry();
}

#[test]
fn given_pressure_after_count_when_short_one_byte_then_forbid_all_output() {
    let mut claims = Reservations::open(BASE, 0).unwrap();
    assert_eq!(
        claims.output(64, 255),
        Err(Failure::Pressure {
            requested: 256,
            available: 255
        })
    );
    assert_eq!(claims.output(64, 256), Err(Failure::State));
    assert_eq!(claims.opcode(BASE), Err(Failure::State));
    assert_eq!(claims.finish(), Ok(()));
    retry();
}

#[test]
fn given_a_count_refusal_when_quiescent_then_close_without_output() {
    let claims = Reservations::open(BASE, 0).unwrap();
    assert_eq!(claims.check(BASE, false), Ok(()));
    assert_eq!(claims.check(BASE, true), Err(Failure::State));
    assert_eq!(claims.opcode(BASE), Err(Failure::State));
    assert_eq!(claims.finish(), Ok(()));
    retry();
}

#[test]
fn given_the_full_output_when_rearming_then_authorize_only_the_bound_emit_phase() {
    let mut claims = Reservations::open(BASE, 0).unwrap();
    assert_eq!(claims.check(BASE + 16, false), Err(Failure::State));
    assert_eq!(claims.output(65, 260), Ok(()));
    assert_eq!(claims.output(65, 260), Err(Failure::State));
    assert_eq!(claims.check(BASE, false), Err(Failure::State));
    assert_eq!(claims.check(BASE, true), Ok(()));
    assert_eq!(claims.opcode(BASE + 16), Err(Failure::State));
    assert_eq!(claims.opcode(BASE), Ok(BASE + 8));
    assert_eq!(claims.finish(), Ok(()));
}

#[test]
fn given_an_unsound_binding_or_fault_index_when_opening_then_fail_closed() {
    assert_eq!(Reservations::open(0, 0).err(), Some(Failure::State));
    assert_eq!(Reservations::open(BASE + 1, 0).err(), Some(Failure::State));
    assert_eq!(
        Reservations::open(u64::MAX - 511, 0).err(),
        Some(Failure::State)
    );
    assert_eq!(Reservations::open(BASE, 1).err(), Some(Failure::State));
    assert_eq!(Reservations::open(BASE, 5).err(), Some(Failure::State));
}

#[test]
fn given_an_oversized_count_when_reserving_then_never_authorize_truncation() {
    let mut claims = Reservations::open(BASE, 0).unwrap();
    assert_eq!(claims.output(u32::MAX, u64::MAX), Err(Failure::State));
    assert_eq!(claims.check(BASE, true), Err(Failure::State));
    assert_eq!(claims.finish(), Ok(()));
}

#[test]
fn given_a_real_binding_error_when_injecting_a_fault_then_never_count_the_control_as_passing() {
    assert_eq!(Reservations::open(BASE + 1, 2).err(), Some(Failure::State));
}
