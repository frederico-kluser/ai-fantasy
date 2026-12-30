// Independent host oracle for the disposable HCVM store recorder.
// Columns are published, next and queue triples, then index and scratch.
const SIZES: [u64; 11] = [1, 8, 2, 1, 8, 2, 1, 8, 2, 4, 8];
const WRITER: [u32; 11] = [0, 0, 0, 2, 2, 2, 3, 3, 3, 1, 2];
const SLOTS: usize = SIZES.len();
const ROW_BYTES: usize = SLOTS * 24;
const ROWS: usize = 257;

// Bind writes to disjoint, aligned, end-exclusive column ranges. A zero
// pointer is allowed only for a column that receives no store in this phase.
fn destinations(header: &[u8; 112], rows: u32, op: u32) -> Result<[u64; SLOTS], ()> {
    let mut output = [0; SLOTS];
    let mut ranges = [(0, 0); SLOTS];
    for (j, bytes) in header[24..].as_chunks::<8>().0.iter().enumerate() {
        let start = u64::from_le_bytes(*bytes);
        if start == 0 && WRITER[j] != op {
            continue;
        }
        if start == 0 || !start.is_multiple_of(SIZES[j]) {
            return Err(());
        }
        let end = start.checked_add(SIZES[j] * u64::from(rows)).ok_or(())?;
        if ranges[..j].iter().any(|&(lo, hi)| start < hi && lo < end) {
            return Err(());
        }
        ranges[j] = (start, end);
        if WRITER[j] == op {
            output[j] = start;
        }
    }
    Ok(output)
}

fn record(address: u64, bytes: u64, owner: u64) -> [[u8; 4]; 6] {
    [
        1,
        bytes as u32,
        address as u32,
        (address >> 32) as u32,
        owner as u32,
        (owner >> 32) as u32,
    ]
    .map(u32::to_le_bytes)
}

fn check_row(
    bytes: &[u8; ROW_BYTES],
    bases: &[u64; SLOTS],
    row: u64,
    width: u64,
) -> Result<usize, ()> {
    let owner = (width << 48) | ((row / width) << 16) | (row % width);
    let mut count = 0;
    for (j, slot) in bytes.as_chunks::<24>().0.iter().enumerate() {
        if bases[j] == 0 {
            if *slot != [0xd3; 24] {
                return Err(());
            }
            continue;
        }
        // The entire range including this row was checked by destinations.
        let target = bases[j] + SIZES[j] * row;
        if slot != record(target, SIZES[j], owner).as_flattened() {
            return Err(());
        }
        count += 1;
    }
    Ok(count)
}

/// Confirm the full HCVM header and the record of every attempted store.
/// Neither the result nor a failure reveals a device address.
pub(super) fn inspect(
    frame: &[u8],
    header: &[u8; 112],
    rows: u32,
    width: u32,
    op: u32,
) -> Result<usize, ()> {
    if !(1..=257).contains(&rows) || !matches!(width, 64 | 128 | 256) || !(1..=3).contains(&op) {
        return Err(());
    }
    let expected = [u32::from_le_bytes(*b"HCVM"), 1, op, rows, width, 0];
    if !header.starts_with(expected.map(u32::to_le_bytes).as_flattened()) {
        return Err(());
    }
    let slots = frame.strip_prefix(header).ok_or(())?;
    if slots.len() != ROWS * ROW_BYTES {
        return Err(());
    }
    let bases = destinations(header, rows, op)?;
    let (active, padding) = slots.split_at(rows as usize * ROW_BYTES);
    if padding.iter().any(|byte| *byte != 0xd3) {
        return Err(());
    }
    let mut count = 0;
    for (row, data) in active.as_chunks::<ROW_BYTES>().0.iter().enumerate() {
        count += check_row(data, &bases, row as u64, u64::from(width))?;
    }
    Ok(count)
}

// A generic rejection is insufficient. Normalize only the exact repeated
// index counters in a private copy, then check every other byte as usual.
pub(super) fn duplicate_index(
    frame: &[u8],
    header: &[u8; 112],
    rows: u32,
    width: u32,
    op: u32,
) -> bool {
    if rows != 257 || op != 1 || frame.len() != 112 + ROWS * ROW_BYTES {
        return false;
    }
    let mut copy = frame.to_vec();
    for row in copy[112..].as_chunks_mut::<ROW_BYTES>().0 {
        let counter = &mut row[9 * 24..9 * 24 + 4];
        if counter != 2u32.to_le_bytes() {
            return false;
        }
        counter.copy_from_slice(&1u32.to_le_bytes());
    }
    inspect(&copy, header, rows, width, op) == Ok(ROWS)
}

// VRM-08 independent host check. Test all operations and widths, metadata,
// counts, address and owner words, stale slots, alignment, alias and overflow.
#[cfg(test)]
mod tests {
    use super::inspect;

    struct Sample {
        header: [u8; 112],
        frame: Vec<u8>,
        rows: u32,
        width: u32,
        op: u32,
    }

    impl Sample {
        fn new(rows: u32, width: u32, op: u32) -> Self {
            let mut sample = Self {
                header: [0; 112],
                frame: vec![0xd3; 112 + 257 * 264],
                rows,
                width,
                op,
            };
            sample.header[..4].copy_from_slice(b"HCVM");
            for (part, word) in sample.header[4..24]
                .chunks_mut(4)
                .zip([1, op, rows, width, 0])
            {
                part.copy_from_slice(&word.to_le_bytes());
            }
            sample.frame[..112].copy_from_slice(&sample.header);
            let targets: &[(usize, u32)] = match op {
                1 => &[(9, 4)],
                2 => &[(10, 8), (3, 1), (4, 8), (5, 2)],
                3 => &[(6, 1), (7, 8), (8, 2)],
                _ => &[],
            };
            for &(column, bytes) in targets {
                sample.column(column, bytes, 0x1234_0000_0000 + column as u64 * 4096);
            }
            sample
        }

        fn column(&mut self, column: usize, bytes: u32, base: u64) {
            let addr = 24 + column * 8;
            self.header[addr..addr + 8].copy_from_slice(&base.to_le_bytes());
            self.frame[..112].copy_from_slice(&self.header);
            for row in 0..self.rows {
                let at = 112 + row as usize * 264 + column * 24;
                let dest = base.wrapping_add(u64::from(row * bytes));
                let owner = [row % self.width, row / self.width, 0, self.width];
                self.frame[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
                self.frame[at + 4..at + 8].copy_from_slice(&bytes.to_le_bytes());
                self.frame[at + 8..at + 16].copy_from_slice(&dest.to_le_bytes());
                for (pair, value) in self.frame[at + 16..at + 24].chunks_mut(2).zip(owner) {
                    pair.copy_from_slice(&(value as u16).to_le_bytes());
                }
            }
        }

        fn check(&self) -> Result<usize, ()> {
            inspect(&self.frame, &self.header, self.rows, self.width, self.op)
        }
    }

    #[test]
    fn given_index_repetition_when_metadata_also_changes_then_reject_the_diagnosis() {
        let mut sample = Sample::new(257, 128, 1);
        let check = |s: &Sample| super::duplicate_index(&s.frame, &s.header, 257, 128, 1);
        assert!(!check(&sample));
        for row in 0..257 {
            sample.frame[112 + row * 264 + 9 * 24] = 2;
        }
        assert!(check(&sample));
        sample.frame[112 + 9 * 24 + 8] ^= 1;
        assert!(!check(&sample));
        sample.frame[112 + 9 * 24 + 8] ^= 1;
        sample.frame[112 + 256 * 264 + 9 * 24] = 1;
        assert!(!check(&sample));
    }

    #[test]
    fn given_all_operations_when_the_last_block_is_partial_then_count_only_actual_writes() {
        for width in [64, 128, 256] {
            for rows in [1, 31, 32, 33, width, width + 1, 257] {
                assert_eq!(Sample::new(rows, width, 1).check(), Ok(rows as usize));
                assert_eq!(Sample::new(rows, width, 2).check(), Ok(4 * rows as usize));
                assert_eq!(Sample::new(rows, width, 3).check(), Ok(3 * rows as usize));
            }
        }
    }

    #[test]
    fn given_bad_metadata_when_even_both_headers_agree_then_reject_the_frame() {
        for at in [0, 4, 8, 12, 16, 20] {
            let mut sample = Sample::new(1, 64, 1);
            sample.header[at] ^= 1;
            sample.frame[at] ^= 1;
            assert_eq!(sample.check(), Err(()));
        }
        assert_eq!(Sample::new(0, 64, 1).check(), Err(()));
        assert_eq!(Sample::new(1, 63, 1).check(), Err(()));
        assert_eq!(Sample::new(1, 64, 4).check(), Err(()));
        let sample = Sample::new(257, 64, 1);
        assert_eq!(inspect(&sample.frame, &sample.header, 258, 64, 1), Err(()));
    }

    #[test]
    fn given_the_wrong_extent_or_changed_header_when_inspecting_then_require_an_exact_match() {
        let mut sample = Sample::new(1, 64, 1);
        sample.frame[111] ^= 1;
        assert_eq!(sample.check(), Err(()));
        sample.frame[111] ^= 1;
        sample.frame.push(0xd3);
        assert_eq!(sample.check(), Err(()));
        sample.frame.truncate(112 + 257 * 264 - 1);
        assert_eq!(sample.check(), Err(()));
        sample.frame.clear();
        assert_eq!(sample.check(), Err(()));
    }

    #[test]
    fn given_a_corrupt_count_width_address_or_owner_when_inspecting_then_refuse_the_last_lane() {
        let mut sample = Sample::new(257, 128, 2);
        let at = 112 + 256 * 264 + 10 * 24;
        for byte in at..at + 24 {
            sample.frame[byte] ^= 1;
            assert_eq!(sample.check(), Err(()));
            sample.frame[byte] ^= 1;
        }
        sample.frame[at] = 2;
        assert_eq!(sample.check(), Err(()));
        sample.frame[at..at + 24].fill(0xd3);
        assert_eq!(sample.check(), Err(()));
    }

    #[test]
    fn given_a_stale_or_inactive_slot_when_any_byte_changes_then_refuse_the_frame() {
        let mut sample = Sample::new(33, 64, 3);
        for byte in [112, 112 + 33 * 264 + 6 * 24, sample.frame.len() - 1] {
            sample.frame[byte] ^= 1;
            assert_eq!(sample.check(), Err(()));
            sample.frame[byte] ^= 1;
        }
    }

    #[test]
    fn given_matching_records_when_the_writable_ranges_overlap_then_only_adjacency_is_valid() {
        let mut sample = Sample::new(32, 64, 2);
        sample.column(3, 1, 4096);
        sample.column(4, 8, 4128);
        assert_eq!(sample.check(), Ok(128));
        sample.column(4, 8, 4120);
        assert_eq!(sample.check(), Err(()));
        sample.column(4, 8, 4096);
        assert_eq!(sample.check(), Err(()));
    }

    #[test]
    fn given_a_read_only_source_when_the_destination_would_overwrite_it_then_refuse_even_one_byte()
    {
        let mut sample = Sample::new(32, 64, 3);
        sample.column(6, 1, 4096);
        sample.header[24..32].copy_from_slice(&4127u64.to_le_bytes());
        sample.frame[..112].copy_from_slice(&sample.header);
        assert_eq!(sample.check(), Err(()));
    }

    #[test]
    fn given_consistent_logs_when_a_base_is_null_misaligned_or_wraps_then_reject_the_column() {
        let mut sample = Sample::new(2, 64, 1);
        for base in [0, 2, u64::MAX - 3, u64::MAX - 7] {
            sample.column(9, 4, base);
            assert_eq!(sample.check(), Err(()));
        }
    }
}
