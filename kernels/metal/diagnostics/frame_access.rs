//! Independent checks for a single bounded diagnostic root.
#[path = "frame_order.rs"]
mod order;
use order::{W, publication, queue};
const CANARY: u32 = 0xd3d3_d3d3;
const DATA: usize = 136;
const LOG: usize = 268;
const SIZE: usize = 940;

fn extra(code: u32, n: usize) -> Option<(u32, u32)> {
    let last = if n == 64 { W + 8 } else { W + 15 };
    match code {
        1 => Some((1024 + n as u32, 0)),
        2 => Some((512, 0)),
        3 => Some((last, 0)),
        5 => Some((2048 + last, 1)),
        _ => None,
    }
}

fn header(root: &[u32], n: usize, width: u32, expected: &[u32]) -> Result<u32, ()> {
    if root.len() != SIZE
        || !matches!(n, 64 | 128)
        || !matches!(width, 64 | 128 | 256)
        || expected.len() > 194
    {
        return Err(());
    }
    let code = root[1];
    if code > 5 || root[0] != n as u32 {
        return Err(());
    }
    Ok(code)
}

fn inspect(root: &[u32], n: usize, width: u32, expected: &[u32]) -> Result<u8, ()> {
    let code = header(root, n, width, expected)?;
    let mut check = [CANARY; SIZE];
    check[..2].copy_from_slice(&[n as u32, code]);
    check[4..4 + n].fill(1);
    if code == 2 {
        check[4] = 0;
    }
    if code == 4 {
        check[DATA + n] ^= 1;
    }
    let marks = expected.iter().map(|&word| (word, 0)).chain(extra(code, n));
    check[2] = (expected.len() + usize::from(extra(code, n).is_some())) as u32;
    for (slot, (word, owner)) in check[LOG..].chunks_exact_mut(3).zip(marks) {
        slot.copy_from_slice(&[word, owner, width << 16]);
    }
    if check[..DATA] != root[..DATA] || check[DATA + n..] != root[DATA + n..] {
        return Err(());
    }
    Ok(code as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn observed() -> Vec<u32> {
        let mut root = vec![0xd3d3_d3d3; 940];
        root[0] = 64;
        root[1] = 0;
        root[2] = 2;
        root[4..68].fill(1);
        root[LOG..LOG + 6].copy_from_slice(&[9, 0, 64 << 16, W + 8, 0, 64 << 16]);
        root
    }
    fn signal(root: &[u32]) -> Result<u8, ()> {
        inspect(root, 64, 64, &[9, W + 8])
    }
    #[test]
    fn given_a_valid_pair_when_auditing_then_check_owner_and_direction() {
        let mut root = observed();
        assert_eq!(signal(&root), Ok(0));
        root[LOG + 4] = 1;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_the_same_values_when_reordered_then_reject_the_trace() {
        let mut root = observed();
        root.swap(LOG, LOG + 3);
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_a_truncated_or_overfull_record_when_inspecting_then_reject() {
        let mut root = observed();
        assert_eq!(signal(&root[..SIZE - 1]), Err(()));
        root[2] = 225;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_an_unused_log_slot_when_mutated_then_reject() {
        let mut root = observed();
        root[LOG + 6] = 8;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_a_missing_initialization_bit_when_unclaimed_then_reject() {
        let mut root = observed();
        root[4 + 9] = 0;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_outer_guards_when_changed_then_reject_the_command() {
        let mut root = observed();
        root[135] = 0;
        assert_eq!(signal(&root), Err(()));
        root = observed();
        root[200] = 0;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_a_negative_when_unobserved_then_never_accept_the_intended_signal() {
        let mut root = observed();
        root[1] = 1;
        assert_eq!(signal(&root), Err(()));
    }
    fn extra(code: u32, mark: u32) -> Vec<u32> {
        let mut root = observed();
        root[1] = code;
        root[2] = 3;
        root[LOG + 6..LOG + 9].copy_from_slice(&[mark, 0, 64 << 16]);
        root
    }
    #[test]
    fn given_a_boundary_fault_when_prevented_then_require_its_exact_mark() {
        assert_eq!(signal(&extra(1, 1024 + 64)), Ok(1));
        assert_eq!(signal(&extra(1, 1024 + 63)), Err(()));
    }
    #[test]
    fn given_an_uninitialized_read_when_prevented_then_require_the_shadow_change() {
        let mut root = extra(2, 512);
        assert_eq!(signal(&root), Err(()));
        root[4] = 0;
        assert_eq!(signal(&root), Ok(2));
    }
    #[test]
    fn given_an_identical_write_when_repeated_then_detect_a_second_attempt() {
        assert_eq!(signal(&extra(3, W + 8)), Ok(3));
        assert_eq!(signal(&extra(0, W + 8)), Err(()));
    }
    #[test]
    fn given_a_guard_fault_when_observed_then_require_the_exact_boundary() {
        let mut root = observed();
        root[1] = 4;
        root[200] ^= 1;
        assert_eq!(signal(&root), Ok(4));
        root[201] ^= 1;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_a_foreign_owner_when_denied_then_keep_its_identity() {
        let mut root = extra(5, 2048 + W + 8);
        root[LOG + 7] = 1;
        assert_eq!(signal(&root), Ok(5));
        root[LOG + 7] = 2;
        assert_eq!(signal(&root), Err(()));
    }
    #[test]
    fn given_begin_when_resetting_then_keep_both_private_and_token_writes() {
        let marks = publication(4);
        assert!(marks.ends_with(&[
            W + 11,
            W + 12,
            W + 13,
            W + 14,
            W + 15,
            W + 11,
            9,
            W + 15,
            W + 8
        ]));
        assert!(publication(64).ends_with(&[16, W + 56, 17, W + 57, W + 58, W + 8]));
    }
    #[test]
    fn given_a_count_when_reporting_then_keep_the_eight_metadata_stores() {
        assert!(queue(1, 65).ends_with(&[280, 281, 282, 283, 269, 270, 271, 268]));
    }
    #[test]
    fn given_a_full_queue_when_emitting_then_check_every_guard_and_final_count() {
        let marks = queue(2, 65);
        assert_eq!(marks.len(), 194);
        assert_eq!(&marks[127..130], &[127, W + 32, W + 33]);
        assert!(marks.ends_with(&[W + 96, W + 15]));
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    #[test]
    fn given_a_queue_when_logging_then_both_guards_are_outside_the_trace() {
        assert!(std::hint::black_box(DATA) >= 4 + 128 + 4);
        assert!(std::hint::black_box(LOG) >= DATA + 128 + 4);
        assert_eq!(SIZE - LOG, 224 * 3);
    }
    #[test]
    fn given_a_queue_when_mutating_its_guard_then_preserve_the_first_logged_word() {
        let mut raw = [CANARY; SIZE];
        raw[0] = 128;
        raw[1] = 4;
        raw[2] = 1;
        raw[4..132].fill(1);
        raw[DATA + 128] ^= 1;
        raw[LOG..LOG + 3].copy_from_slice(&[0, 0, 256 << 16]);
        assert_eq!(inspect(&raw, 128, 256, &[0]), Ok(4));
        assert_eq!(raw[DATA + 128], CANARY ^ 1);
        raw[LOG] = 1;
        assert_eq!(inspect(&raw, 128, 256, &[0]), Err(()));
    }
}
