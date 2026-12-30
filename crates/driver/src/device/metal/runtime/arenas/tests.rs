use super::*;

#[test]
fn given_three_pages_when_all_commands_complete_then_accept_the_counts() {
    assert_eq!(counts(3, 3, 10_002), Ok(()));
}

#[test]
fn given_an_unexpected_allocation_when_the_peak_recovers_then_refuse_the_trial() {
    assert_eq!(counts(3, 4, 10_002), Err(Error::Verification));
    assert_eq!(counts(4, 4, 10_002), Err(Error::Verification));
}

#[test]
fn given_a_missing_step_when_the_last_revision_is_correct_then_refuse_the_trial() {
    assert_eq!(counts(3, 3, 10_001), Err(Error::Verification));
}

#[test]
fn given_changed_bytes_when_the_pages_are_still_live_then_fail_closed() {
    assert_eq!(sample(100, 100 + BYTES, BYTES), Ok(()));
    assert_eq!(sample(100, 101 + BYTES, BYTES), Err(Error::Budget));
    assert_eq!(sample(100, 100 + BYTES, BYTES - 1), Err(Error::Budget));
    assert_eq!(sample(100, 99, BYTES), Err(Error::Budget));
}

#[test]
fn given_a_corrupt_guard_when_the_expected_bytes_are_unchanged_then_reject() {
    let mut page = vec![CANARY; PAGE as usize];
    paint(&mut page).unwrap();
    let epoch = 0x7f4a_7c15_9e37_79b9_u64.rotate_left(13) ^ (64_u64 << 48);
    page[776..784].copy_from_slice(&epoch.to_le_bytes());
    assert_eq!(check_page(&page, 64), Ok(()));
    page[17] ^= 1;
    assert_eq!(check_page(&page, 64), Err(Error::Verification));
}

#[test]
fn given_a_short_or_damaged_transfer_when_the_header_matches_then_reject() {
    let mut page = vec![CANARY; PAGE as usize];
    assert_eq!(transfer(&page, &[CANARY; 112]), Ok(()));
    page[112] ^= 1;
    assert_eq!(transfer(&page, &[CANARY; 112]), Err(Error::Verification));
    assert_eq!(
        transfer(&page[..112], &[CANARY; 112]),
        Err(Error::Verification)
    );
}
