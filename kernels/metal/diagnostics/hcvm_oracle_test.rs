//! Host-only HCVM layout and evidence checks. No Metal APIs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Error {
    Verification,
}

#[path = "hcvm_bounds.rs"]
mod bounds;

#[test]
fn given_contiguous_epochs_when_guarded_then_columns_are_separated_and_padding_survives() {
    let input: Vec<u8> = (0..40).collect();
    let mut guarded = vec![0; 88];
    bounds::init(1, 3, &mut guarded).unwrap();
    bounds::upload(3, &mut guarded, &input).unwrap();
    assert_eq!(&guarded[8..11], &input[..3]);
    assert_eq!(&guarded[32..56], &input[8..32]);
    assert_eq!(&guarded[72..78], &input[32..38]);
    assert_eq!(bounds::unpack(1, 3, &guarded).unwrap(), input);
    assert!(bounds::guards(1, 3, &guarded, 0).is_ok());
    assert!(bounds::guards(3, 3, &guarded, 0).is_err());
    guarded[56] ^= 1;
    assert!(bounds::guards(1, 3, &guarded, 0).is_err());
}

#[test]
fn given_a_corrupt_guard_when_classifying_then_only_the_exact_byte_and_side_match() {
    let mut scratch = vec![0; 2072];
    bounds::init(4, 257, &mut scratch).unwrap();
    scratch[7] = 0;
    assert!(bounds::guards(4, 257, &scratch, 5).is_ok());
    assert!(bounds::guards(4, 257, &scratch, 6).is_err());
    assert!(bounds::guards(4, 257, &scratch, 0).is_err());
    scratch[2064] = 0;
    assert!(bounds::guards(4, 257, &scratch, 5).is_err());
}

#[test]
fn given_step_records_when_a_mark_is_missing_or_the_owner_is_wrong_then_refuse() {
    let mut root = vec![0; 148];
    bounds::start(&mut root, &[0; 112], 0);
    root[132..136].copy_from_slice(&511u32.to_le_bytes());
    root[136..140].copy_from_slice(&(8192u32 + 511).to_le_bytes());
    assert!(bounds::marks(&root, &[0; 112], 2, 0).is_ok());
    root[136] ^= 1;
    assert!(bounds::marks(&root, &[0; 112], 2, 0).is_err());
    root[136..140].copy_from_slice(&511u32.to_le_bytes());
    assert!(bounds::marks(&root, &[0; 112], 2, 0).is_err());
}

#[test]
fn given_an_initialization_violation_when_a_bounds_fault_was_expected_then_refuse() {
    let mut root = vec![0; 144];
    bounds::start(&mut root, &[0; 112], 2);
    root[132..136].copy_from_slice(&(1024u32 + 511).to_le_bytes());
    assert!(bounds::marks(&root, &[0; 112], 2, 2).is_ok());
    root[132..136].copy_from_slice(&(512u32 + 511).to_le_bytes());
    assert!(bounds::marks(&root, &[0; 112], 2, 2).is_err());
}

#[test]
fn given_addresses_when_guards_are_inserted_then_skip_absent_columns_and_check_overflow() {
    let mut header = [0; 28];
    header[6] = 120;
    header[8] = 128;
    header[10] = 152;
    header[26] = 512;
    let moved = bounds::shift(header).unwrap();
    assert_eq!(moved[6..13], [128, 0, 152, 0, 192, 0, 0]);
    assert_eq!(moved[26], 520);
    header[6..8].fill(u32::MAX);
    assert!(bounds::shift(header).is_err());
}
