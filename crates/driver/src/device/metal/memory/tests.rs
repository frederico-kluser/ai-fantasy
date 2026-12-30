//! Layout, relocation and oracle checks with a fixed diagnostic vector.

use super::{BYTES, Error, ROWS, prepare, verify};
use crate::device::probe::{Difference, Probe, memory::Trace};
use hermeneutic_schema::batch::CANARY;

pub(super) const BASE: u64 = 0x1_ffff_ff00;

mod index;

fn write_index(frame: &mut [u8; BYTES]) {
    let words = frame[2952..3980].as_chunks_mut::<4>().0;
    for (entry, row) in words.iter_mut().zip((0..257u32).rev()) {
        *entry = row.to_le_bytes();
    }
}

pub(super) fn indexed(width: u32) -> (super::lease::Lease, [u8; BYTES]) {
    let mut frame = [0; BYTES];
    let mut lease = prepare(&mut frame, BASE, width).unwrap();
    write_index(&mut frame);
    lease.indexed(&mut frame, BASE, width).unwrap();
    (lease, frame)
}

#[test]
fn given_an_address_crossing_four_gib_when_prepared_then_every_column_is_relocated() {
    let (_, frame) = indexed(64);

    let words = frame[..24].as_chunks::<4>().0;
    let header: Vec<_> = words.iter().copied().map(u32::from_le_bytes).collect();
    assert_eq!(header, [u32::from_le_bytes(*b"HCVM"), 1, 2, 257, 64, 0]);
    let addresses = frame[24..112].as_chunks::<8>().0;
    let actual: Vec<_> = addresses.iter().copied().map(u64::from_le_bytes).collect();
    assert_eq!(
        actual,
        [
            BASE + 112,
            BASE + 376,
            BASE + 2432,
            BASE + 3984,
            BASE + 4248,
            BASE + 6304,
            0,
            0,
            0,
            BASE + 2952,
            BASE + 6824,
        ]
    );
    assert_eq!(frame[2952..2956], 256_u32.to_le_bytes());
    assert_eq!(frame[3976..3980], 0_u32.to_le_bytes());
    assert_eq!(frame[3980..], [CANARY; 4916]);
}

#[test]
fn given_an_invalid_extent_or_address_when_preparing_then_no_bytes_change() {
    let mut frame = [0x5a; BYTES];
    assert_eq!(
        prepare(&mut frame[..BYTES - 1], BASE, 64).err(),
        Some(Error::Input)
    );
    assert_eq!(prepare(&mut frame, BASE, 32).err(), Some(Error::Input));
    assert_eq!(prepare(&mut frame, 0, 64).err(), Some(Error::Input));
    assert_eq!(prepare(&mut frame, BASE + 4, 64).err(), Some(Error::Input));
    assert_eq!(
        prepare(&mut frame, u64::MAX - 7, 64).err(),
        Some(Error::Input)
    );
    assert_eq!(frame, [0x5a; BYTES]);
}

pub(super) fn completed(width: u32) -> [u8; BYTES] {
    let (_, mut frame) = indexed(width);
    let probe = Probe::new(ROWS, width, false).unwrap();
    let result = probe.answer(Trace::default());
    frame[3984..6824].copy_from_slice(&result[Trace::BYTES..]);
    frame.copy_within(4248..6304, 6824);
    frame
}

#[test]
fn given_the_last_row_of_a_partial_group_when_verifying_then_the_width_must_match() {
    assert_eq!(verify(&completed(64)[112..], 64), Ok(()));
    assert_eq!(verify(&completed(128)[112..], 128), Ok(()));
    assert_eq!(verify(&completed(256)[112..], 256), Ok(()));
    assert_eq!(verify(&completed(256)[112..], 64), Err(Error::Verification));
}

#[test]
fn given_unwritten_or_truncated_columns_when_verifying_then_the_reply_is_refused() {
    let mut frame = [0; BYTES];
    prepare(&mut frame, BASE, 128).unwrap();
    assert_eq!(verify(&frame[112..], 128), Err(Error::Verification));
    assert_eq!(verify(&frame[113..], 128), Err(Error::Verification));
}

#[test]
fn given_a_partial_revision_when_checking_columns_then_no_missing_byte_is_read() {
    let probe = Probe::new(ROWS, 64, false).unwrap();
    assert_eq!(
        probe.verify_next(&completed(64)[3984..6823]),
        Err(Difference::Size)
    );
}

#[test]
fn given_a_changed_byte_in_any_region_when_verifying_then_the_reply_is_refused() {
    let answer = completed(64);
    let corrupted = |index: usize| {
        let mut frame = answer;
        frame[index] ^= 1;
        verify(&frame[112..], 64)
    };
    let offsets = [
        112, 2952, 3980, 3984, 4241, 4248, 6304, 6823, 6824, 8879, 8895,
    ];
    assert_eq!(offsets.map(corrupted), [Err(Error::Verification); 11]);
}

#[test]
fn given_a_completed_step_when_reusing_the_same_buffer_then_both_generations_are_checked() {
    let (mut lease, mut frame) = indexed(64);
    let answer = completed(64);
    frame.copy_from_slice(&answer);
    lease.reuse(&mut frame, BASE, 64).unwrap();
    assert_eq!(verify(&frame[112..], 64), Err(Error::Verification));
    frame.copy_from_slice(&answer);
    assert_eq!(
        lease.finish(&frame, BASE, 64),
        Ok([4, 6824, u64::MAX - 1, u64::MAX])
    );
}

#[test]
fn given_another_backing_when_preparing_b_then_refuse_before_touching_it() {
    let (mut lease, _) = indexed(64);
    let mut answer = completed(64);
    assert_eq!(
        lease.reuse(&mut answer, BASE + 8, 64),
        Err(Error::Verification)
    );
    assert_eq!(answer, completed(64));
}

#[test]
fn given_a_damaged_guard_when_reusing_the_page_then_never_reset_the_evidence() {
    let (mut lease, _) = indexed(64);
    let mut answer = completed(64);
    answer[BYTES - 1] ^= 1;
    let prior = answer;
    assert_eq!(lease.reuse(&mut answer, BASE, 64), Err(Error::Verification));
    assert_eq!(answer, prior);
}

#[test]
fn given_no_second_grant_when_reporting_retirement_then_completion_is_refused() {
    let (lease, _) = indexed(64);
    assert_eq!(
        lease.finish(&completed(64), BASE, 64),
        Err(Error::Verification)
    );
}

#[test]
fn given_a_new_frame_when_submitting_index_then_the_gpu_is_the_only_permutation_writer() {
    let mut frame = [0; BYTES];
    prepare(&mut frame, BASE, 64).unwrap();
    let words = frame[..24].as_chunks::<4>().0;
    let header: Vec<_> = words.iter().copied().map(u32::from_le_bytes).collect();

    assert_eq!(header, [u32::from_le_bytes(*b"HCVM"), 1, 1, 257, 64, 0]);
    assert_eq!(frame[24..96], [0; 72]);
    assert_eq!(frame[96..104], (BASE + 2952).to_le_bytes());
    assert_eq!(frame[104..112], [0; 8]);
    assert_eq!(frame[2952..], [CANARY; BYTES - 2952]);
}
