//! Only the test fixture writes an index on the host.

use super::*;

#[test]
fn given_a_valid_index_when_opening_step_then_only_the_header_changes() {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 128).unwrap();
    write_index(&mut frame);
    let before = frame;
    assert_eq!(lease.indexed(&mut frame, BASE, 128), Ok(()));
    assert_eq!(frame[8..12], 2u32.to_le_bytes());
    assert_eq!(frame[112..], before[112..]);
}

#[test]
fn given_no_index_command_when_opening_step_then_the_host_never_supplies_missing_rows() {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 64).unwrap();
    let before = frame;
    assert_eq!(
        lease.indexed(&mut frame, BASE, 64),
        Err(Error::Verification)
    );
    assert_eq!(frame, before);
}

fn changed(at: usize) -> Result<(), Error> {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 256).unwrap();
    write_index(&mut frame);
    frame[at] ^= 1;
    let before = frame;
    let result = lease.indexed(&mut frame, BASE, 256);
    assert_eq!(frame, before);
    result
}

#[test]
fn given_a_mutated_header_index_or_neighbour_when_index_completes_then_step_is_denied() {
    // Opcode, reserved fields, first and last published and index bytes,
    // inter-column alignment, next revision, scratch and trailing guard.
    let positions = [
        8, 20, 24, 96, 111, 112, 2951, 2952, 3466, 3976, 3979, 3980, 3983, 3984, 6823, 6824, 8879,
        8895,
    ];
    assert_eq!(positions.map(changed), [Err(Error::Verification); 18]);
}

#[test]
fn given_a_shifted_base_or_width_when_opening_step_then_keep_the_device_evidence_intact() {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 64).unwrap();
    write_index(&mut frame);
    let before = frame;
    assert_eq!(
        lease.indexed(&mut frame, BASE + 8, 64),
        Err(Error::Verification)
    );
    assert_eq!(
        lease.indexed(&mut frame, BASE, 128),
        Err(Error::Verification)
    );
    assert_eq!(
        lease.indexed(&mut frame[..BYTES - 1], BASE, 64),
        Err(Error::Verification)
    );
    assert_eq!(frame, before);
}

#[test]
fn given_a_complete_step_without_an_index_fence_when_reusing_then_reject_the_skipped_phase() {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 64).unwrap();
    frame = completed(64);
    assert_eq!(lease.reuse(&mut frame, BASE, 64), Err(Error::Verification));
    assert_eq!(frame, completed(64));
}

#[test]
fn given_an_already_consumed_index_when_replayed_then_the_lease_cannot_be_reset() {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, 64).unwrap();
    write_index(&mut frame);
    let before = frame;
    lease.indexed(&mut frame, BASE, 64).unwrap();
    frame = before;
    assert_eq!(
        lease.indexed(&mut frame, BASE, 64),
        Err(Error::Verification)
    );
}

#[test]
fn given_a_damaged_resident_index_when_reusing_then_the_host_does_not_repair_it() {
    let (mut lease, _) = indexed(128);
    let mut frame = completed(128);
    frame[3976] ^= 1;
    let prior = frame;
    assert_eq!(lease.reuse(&mut frame, BASE, 128), Err(Error::Verification));
    assert_eq!(frame, prior);
}

#[test]
fn given_a_first_completed_step_when_rearming_then_only_both_outputs_are_cleared() {
    let (mut lease, _) = indexed(256);
    let mut frame = completed(256);
    let prior = frame;
    lease.reuse(&mut frame, BASE, 256).unwrap();
    assert_eq!(frame[..3984], prior[..3984]);
    assert_eq!(frame[3984..8880], [CANARY; 4896]);
    assert_eq!(frame[8880..], prior[8880..]);
}
