//! Storage only. The clock and all village rules are exercised on the GPU.
use super::*;

#[test]
fn given_a_stream_longer_than_the_limit_when_loading_then_probe_only_one_extra_byte() {
    let mut input = std::io::repeat(0).take(LIMIT as u64 + 7);
    assert!(checked(&mut input).is_err());
    assert_eq!(input.limit(), 6);
}

#[test]
fn given_a_different_version_when_loading_then_reject_a_valid_checksum() {
    let mut bytes = sample();
    bytes[3] = b'0';
    reseal(&mut bytes);
    assert_eq!(checked(&bytes[..]), Err(ChronicleError::Format));
}

fn reseal(bytes: &mut [u8]) {
    let (body, stamp) = bytes.split_at_mut(bytes.len() - 8);
    stamp.copy_from_slice(&crate::journal::checksum(body).to_le_bytes());
}

fn sample() -> Vec<u8> {
    frame(&crate::journal::tests::fixture(), 15).unwrap()
}

#[test]
fn given_a_checkpoint_when_framed_then_preserve_day_and_exact_journal() {
    let bytes = sample();
    let mut journal = Vec::new();
    crate::journal::tests::fixture().save(&mut journal).unwrap();
    assert_eq!(&bytes[..12], b"HCF1LE\r\n\x0f\0\0\0");
    let (day, body) = checked(&bytes[..]).unwrap();
    assert_eq!(day, 15);
    assert_eq!(body, journal);
}

#[test]
fn given_a_changed_day_when_opening_then_detect_damage_before_replay() {
    let mut bytes = sample();
    bytes[8] ^= 1;
    assert_eq!(checked(&bytes[..]), Err(ChronicleError::Format));
}

#[test]
fn given_a_day_beyond_the_month_when_resealed_then_refuse_before_replay() {
    let mut bytes = sample();
    bytes[8] = 31;
    reseal(&mut bytes);
    assert_eq!(checked(&bytes[..]), Err(ChronicleError::Format));
}

#[test]
fn given_a_resealed_day_when_it_disagrees_with_hcj1_then_refuse_before_dispatch() {
    let mut bytes = sample();
    bytes[8] = 14;
    reseal(&mut bytes);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    assert_eq!(
        Chronicle::reopen(&gpu, &bytes[..], 64),
        Err(ChronicleError::Mismatch)
    );
}
