//! Offline checks of the VIV-01 consumer's private handoff and reply envelopes.
use hermeneutic_core::game::{ActionKey, PendingWalk, WalkError, WalkOutcome};

#[path = "../examples/check_futures/handoff.rs"]
mod handoff;

use handoff::{Cut, LIMIT, arrivals, pack, read};

const PRICE: &[u8] = b"HCE1LE\r\nprices";
const WALK: &[u8] = b"HCD1walk";

fn bundle() -> Vec<u8> {
    let mut file = Vec::new();
    for part in [b"HCX1visit".as_slice(), b"day3", b"contract", b"social"] {
        file.extend((part.len() as u32).to_le_bytes());
        file.extend(part);
    }
    file
}

fn packet() -> Vec<u8> {
    pack(bundle(), PRICE, WALK).unwrap()
}

#[test]
fn given_a_cut_when_read_then_the_exact_social_prefix_and_walk_are_separate() {
    let bytes = read(packet().as_slice()).unwrap();
    let cut = Cut::decode(&bytes).unwrap();
    assert_eq!(cut.census, b"HCX1visit");
    assert_eq!(cut.prefix, bundle());
    assert_eq!(cut.prices, PRICE);
    assert_eq!(cut.session, WALK);
}

#[test]
fn given_a_forged_length_when_opened_then_the_reader_refuses_before_slicing() {
    let mut bytes = packet();
    bytes[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Cut::decode(&bytes).is_none());
}

#[test]
fn given_a_truncated_walk_when_read_then_no_partial_cut_escapes() {
    let mut bytes = packet();
    bytes.pop();
    assert!(Cut::decode(&bytes).is_none());
}

#[test]
fn given_a_trailing_byte_when_read_then_no_second_message_is_accepted() {
    let mut bytes = packet();
    bytes.push(0);
    assert!(Cut::decode(&bytes).is_none());
}

#[test]
fn given_swapped_journals_when_packed_then_the_cut_is_refused() {
    assert!(pack(bundle(), WALK, PRICE).is_none());
}

#[test]
fn given_an_empty_social_section_when_packed_then_the_cut_is_refused() {
    let mut prefix = bundle();
    prefix.truncate(prefix.len() - 10);
    prefix.extend(0u32.to_le_bytes());
    assert!(pack(prefix, PRICE, WALK).is_none());
}

#[test]
fn given_an_oversize_channel_when_read_then_only_one_excess_byte_is_consumed() {
    let bytes = vec![0; LIMIT + 2];
    let mut input = bytes.as_slice();
    assert!(read(&mut input).is_none());
    assert_eq!(input.len(), 1);
}

fn walk(branch: u64, seconds: u64) -> PendingWalk {
    let key = ActionKey {
        branch,
        revision: 15403,
        id: 15408,
    };
    PendingWalk::new(key, 7, 1, 1_296_400, seconds).unwrap()
}

#[test]
fn given_siblings_when_both_arrive_then_only_their_own_keys_match() {
    let (a, b) = (walk(3, 8), walk(4, 8));
    let [open, closed] = arrivals(a, b).unwrap();
    let expected = WalkOutcome::Arrived { at: 1_296_408 };
    assert_eq!(a.correlate(open), Ok(expected));
    assert_eq!(b.correlate(closed), Ok(expected));
    assert_eq!(a.correlate(closed), Err(WalkError::WrongBranch));
    assert_eq!(b.correlate(open), Err(WalkError::WrongBranch));
}

#[test]
fn given_the_same_branch_when_paired_then_the_comparison_is_invalid() {
    assert!(arrivals(walk(3, 8), walk(3, 8)).is_none());
}

#[test]
fn given_unequal_travel_when_paired_then_the_comparison_is_invalid() {
    assert!(arrivals(walk(3, 8), walk(4, 9)).is_none());
}

#[test]
fn given_a_foreign_census_when_packed_then_the_cut_is_refused() {
    let mut prefix = bundle();
    prefix[4..8].copy_from_slice(b"HCD1");
    assert!(pack(prefix, PRICE, WALK).is_none());
}

#[test]
fn given_a_stale_issuing_revision_when_paired_then_the_comparison_is_invalid() {
    let current = walk(3, 8);
    let key = ActionKey {
        branch: 4,
        revision: 15402,
        ..current.key()
    };
    let stale = PendingWalk::new(key, 7, 1, 1_296_400, 8).unwrap();
    assert!(arrivals(current, stale).is_none());
}

fn sized_packet(len: usize) -> Vec<u8> {
    let mut bytes = bundle();
    bytes.extend((PRICE.len() as u32).to_le_bytes());
    bytes.extend(PRICE);
    let walk = len - bytes.len() - 4;
    bytes.extend((walk as u32).to_le_bytes());
    bytes.extend(WALK);
    bytes.resize(len, 1);
    bytes
}

#[test]
fn given_a_complete_oversize_packet_when_decoded_directly_then_it_is_refused() {
    let bytes = sized_packet(LIMIT + 1);
    assert!(Cut::decode(&bytes).is_none());
}

#[test]
fn given_a_packet_at_the_limit_when_repacked_then_all_bytes_are_preserved() {
    let bytes = sized_packet(LIMIT);
    let cut = Cut::decode(&bytes).unwrap();
    let rebuilt = pack(cut.prefix.to_vec(), cut.prices, cut.session).unwrap();
    assert!(rebuilt == bytes);
}

#[test]
fn given_two_sections_when_length_prefixes_push_the_total_over_budget_then_append_fails() {
    let part = vec![1; LIMIT - 8];
    assert!(handoff::append(Vec::new(), [&part, &[2]]).is_none());
}
