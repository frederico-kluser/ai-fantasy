// Disposable VRM-08 diagnostic. No native structs are shared with Metal.
const GUARD: usize = 16;
const ROWS: usize = 257;
const WORDS: usize = 2 * GUARD + 4 * ROWS;
const FILL: u8 = 0xd3;

/// Poison every byte except the little-endian case and empty counter.
pub(super) fn request(case: u32) -> Result<Vec<u8>, ()> {
    if case > 9 {
        return Err(());
    }
    let mut bytes = vec![FILL; WORDS * 4];
    bytes[..4].copy_from_slice(&case.to_le_bytes());
    bytes[4..8].fill(0);
    Ok(bytes)
}

fn check_edges(words: &[[u8; 4]], case: u32) -> Result<(), ()> {
    let count: u32 = match case {
        0..=7 => 0,
        8 => 1,
        9 => 2,
        _ => return Err(()),
    };
    let mut edges = words[2..GUARD].iter().chain(&words[WORDS - GUARD..]);
    if words[0] != case.to_le_bytes() || words[1] != count.to_le_bytes() {
        return Err(());
    }
    edges.all(|word| *word == [FILL; 4]).then_some(()).ok_or(())
}

/// Return the signal from the last row only after checking the complete reply.
pub(super) fn inspect(bytes: &[u8], case: u32) -> Result<u32, ()> {
    if bytes.len() != WORDS * 4 {
        return Err(());
    }
    let words = bytes.as_chunks::<4>().0;
    check_edges(words, case)?;
    let rows = words[GUARD..WORDS - GUARD].as_chunks::<4>().0;
    for (row, entry) in rows.iter().enumerate() {
        let signal = if row == ROWS - 1 && case % 2 == 1 {
            1 << (case / 2)
        } else {
            0
        };
        if entry.map(u32::from_le_bytes) != [row as u32, case, signal, 0xc01a_f00d] {
            return Err(());
        }
    }
    Ok(u32::from_le_bytes(rows[ROWS - 1][2]))
}

// VRM-08 only. The independent vectors exercise the request, ten exact
// replies, unsupported cases, bad lengths, stale counts and every byte.
#[cfg(test)]
mod tests {
    use super::{inspect, request};

    // Expected (counter, row-256 signal) for each control and its fault.
    const VECTORS: [(u32, u32); 10] = [
        (0, 0),
        (0, 1),
        (0, 0),
        (0, 2),
        (0, 0),
        (0, 4),
        (0, 0),
        (0, 8),
        (1, 0),
        (2, 16),
    ];

    fn reply(case: u32, count: u32, code: u32) -> Vec<u8> {
        let mut bytes = vec![0xd3; 64];
        bytes[..4].copy_from_slice(&case.to_le_bytes());
        bytes[4..8].copy_from_slice(&count.to_le_bytes());
        for row in 0u32..257 {
            let value = if row == 256 { code } else { 0 };
            bytes.extend(
                [row, case, value, 0xc01a_f00d]
                    .into_iter()
                    .flat_map(u32::to_le_bytes),
            );
        }
        bytes.extend([0xd3; 64]);
        bytes
    }

    #[test]
    fn given_a_request_when_encoded_then_only_the_case_and_counter_replace_the_fill() {
        let bytes = request(9).unwrap();
        assert_eq!(bytes.len(), 4240);
        assert_eq!(&bytes[..8], &[9, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&bytes[8..], &[0xd3; 4232]);
    }

    #[test]
    fn given_each_control_and_fault_when_all_words_agree_then_report_the_last_row_signal() {
        for (case, (count, code)) in VECTORS.into_iter().enumerate() {
            let case = case as u32;
            assert_eq!(inspect(&reply(case, count, code), case), Ok(code));
            assert_eq!(inspect(&request(case).unwrap(), case), Err(()));
        }
    }

    #[test]
    fn given_a_fault_on_row_zero_when_the_tail_is_clean_then_reject_the_wrong_group() {
        for case in [1, 3, 5, 7, 9] {
            let (count, code) = VECTORS[case];
            let mut bytes = reply(case as u32, count, code);
            // Move the complete signal from the 257th record to the first.
            bytes.copy_within(4168..4172, 72);
            bytes[4168..4172].fill(0);
            assert_eq!(inspect(&bytes, case as u32), Err(()));
        }
    }

    #[test]
    fn given_an_unknown_case_when_encoding_or_inspecting_then_refuse_before_shifting() {
        assert_eq!(request(10), Err(()));
        assert_eq!(request(u32::MAX), Err(()));
        assert_eq!(inspect(&reply(10, 0, 0), 10), Err(()));
        assert_eq!(inspect(&reply(u32::MAX, 0, 0), u32::MAX), Err(()));
    }

    #[test]
    fn given_a_different_size_when_inspecting_then_no_truncation_or_suffix_is_accepted() {
        let mut bytes = reply(9, 2, 16);
        assert_eq!(inspect(&[], 9), Err(()));
        assert_eq!(inspect(&bytes[..4239], 9), Err(()));
        bytes.push(0xd3);
        assert_eq!(inspect(&bytes, 9), Err(()));
    }

    #[test]
    fn given_a_wrong_counter_or_fault_when_inspecting_then_refuse_even_with_valid_guards() {
        assert_eq!(inspect(&reply(8, 0, 0), 8), Err(()));
        assert_eq!(inspect(&reply(9, 1, 16), 9), Err(()));
        assert_eq!(inspect(&reply(7, 0, 0), 7), Err(()));
        assert_eq!(inspect(&reply(4, 0, 4), 4), Err(()));
        assert_eq!(inspect(&reply(0, 0, 0), 2), Err(()));
    }

    #[test]
    fn given_one_modified_byte_anywhere_when_inspecting_then_withhold_the_last_row_signal() {
        let mut bytes = reply(9, 2, 16);
        for at in 0..bytes.len() {
            bytes[at] ^= 1;
            assert_eq!(inspect(&bytes, 9), Err(()), "byte {at}");
            bytes[at] ^= 1;
        }
    }
}
