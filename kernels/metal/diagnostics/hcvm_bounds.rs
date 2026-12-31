//! Oracle used only in the disposable Metal build. Every payload keeps its
//! original byte order, including the padding after each right-hand guard.
use super::Error;

const HEADER: usize = 112;
const MARKS: usize = 132;
const END: [u8; 8] = *b"HCVM_END";
type Check<T> = Result<T, Error>;

fn check(ok: bool) -> Check<()> {
    ok.then_some(()).ok_or(Error::Verification)
}

pub(super) fn physical(slot: usize, rows: u32, logical: usize) -> usize {
    match slot {
        0 => MARKS + 4 * rows as usize + END.len(),
        2 | 4 => logical + 16,
        _ => logical + 48,
    }
}

// Transform only live column addresses. The encoder independently derives
// these again from checked, mutually exclusive physical allocations.
pub(super) fn shift(mut header: [u32; 28]) -> Check<[u32; 28]> {
    for (col, words) in header[6..].chunks_exact_mut(2).enumerate() {
        let base = u64::from(words[0]) | (u64::from(words[1]) << 32);
        if base == 0 {
            continue;
        }
        let field = if col < 9 { col % 3 } else { 0 };
        let target = base
            .checked_add(8 + 16 * field as u64)
            .ok_or(Error::Verification)?;
        words[0] = target as u32;
        words[1] = (target >> 32) as u32;
    }
    Ok(header)
}

#[derive(Clone, Copy)]
struct Column {
    slot: usize,
    field: usize,
    offset: usize,
    bytes: usize,
    pad: usize,
}

fn columns(slot: usize, rows: u32) -> impl Iterator<Item = Column> {
    let widths: &[usize] = match slot {
        2 => &[4],
        4 => &[8],
        _ => &[1, 8, 2],
    };
    let mut offset = 0;
    widths.iter().enumerate().map(move |(field, width)| {
        let bytes = width * rows as usize;
        let pad = if slot == 2 {
            0
        } else {
            bytes.next_multiple_of(8) - bytes
        };
        let column = Column {
            slot,
            field,
            offset,
            bytes,
            pad,
        };
        offset += bytes + pad;
        column
    })
}

fn sentinel(slot: usize, field: usize, side: u8) -> [u8; 8] {
    [b'H', b'C', b'V', b'M', slot as u8, field as u8, side, b'!']
}

impl Column {
    fn data(self) -> usize {
        self.offset + self.field * 16 + 8
    }

    fn guards(self) -> [(usize, [u8; 8]); 2] {
        [
            (self.data() - 8, sentinel(self.slot, self.field, b'L')),
            (
                self.data() + self.bytes,
                sentinel(self.slot, self.field, b'R'),
            ),
        ]
    }

    fn fragments(self) -> [(usize, usize, usize); 2] {
        [
            (self.offset, self.data(), self.bytes),
            (
                self.offset + self.bytes,
                self.data() + self.bytes + 8,
                self.pad,
            ),
        ]
    }
}

pub(super) fn init(slot: usize, rows: u32, raw: &mut [u8]) -> Check<()> {
    if slot == 0 {
        return check(raw.len() == physical(0, rows, HEADER));
    }
    let mut extent = 0;
    for column in columns(slot, rows) {
        for (offset, mark) in column.guards() {
            raw.get_mut(offset..offset + 8)
                .ok_or(Error::Verification)?
                .copy_from_slice(&mark);
        }
        extent = column.data() + column.bytes + 8 + column.pad;
    }
    check(extent == raw.len())
}

pub(super) fn guards(slot: usize, rows: u32, raw: &[u8], fault: u32) -> Check<()> {
    for column in columns(slot, rows) {
        for (offset, mut mark) in column.guards() {
            if slot == 4 && fault == 5 && offset == 0 {
                mark[7] = 0;
            }
            if slot == 4 && fault == 6 && offset != 0 {
                mark[0] = 0;
            }
            check(raw.get(offset..offset + 8) == Some(mark.as_slice()))?;
        }
    }
    Ok(())
}

pub(super) fn upload(rows: u32, raw: &mut [u8], input: &[u8]) -> Check<()> {
    check(raw.len() == physical(1, rows, input.len()))?;
    for (dst, src, len) in columns(1, rows).flat_map(Column::fragments) {
        raw[src..src + len].copy_from_slice(&input[dst..dst + len]);
    }
    Ok(())
}

// At most one temporary host copy of the original column image at a time.
pub(super) fn unpack(slot: usize, rows: u32, raw: &[u8]) -> Check<Vec<u8>> {
    let count = raw
        .len()
        .checked_sub(physical(slot, rows, 0))
        .ok_or(Error::Verification)?;
    let mut result = vec![0; count];
    for (dst, src, len) in columns(slot, rows).flat_map(Column::fragments) {
        result
            .get_mut(dst..dst + len)
            .ok_or(Error::Verification)?
            .copy_from_slice(raw.get(src..src + len).ok_or(Error::Verification)?);
    }
    Ok(result)
}

pub(super) fn start(root: &mut [u8], header: &[u8; HEADER], fault: u32) {
    root[..8].copy_from_slice(&sentinel(0, 0, b'L'));
    root[8..120].copy_from_slice(header);
    root[120..128].copy_from_slice(&sentinel(0, 0, b'R'));
    root[128..MARKS].copy_from_slice(&fault.to_le_bytes());
    let (records, end) = root.split_at_mut(root.len() - END.len());
    records[MARKS..].fill(0);
    end.copy_from_slice(&END);
}

fn records(raw: &[u8], op: u32, fault: u32) -> Check<()> {
    let bits = match op {
        1 => 1,
        2 => 511,
        3 => 63,
        _ => return Err(Error::Verification),
    };
    let flag = match fault {
        0 | 5 | 6 => 0,
        1..=4 => 256 << fault,
        _ => return Err(Error::Verification),
    };
    let (items, rem) = raw.as_chunks::<4>();
    check(rem.is_empty() && !items.is_empty())?;
    for (row, bytes) in items.iter().enumerate() {
        let signal = if row + 1 == items.len() { flag } else { 0 };
        let expected = ((row as u32) << 13) | bits | signal;
        check(u32::from_le_bytes(*bytes) == expected)?;
    }
    Ok(())
}

pub(super) fn marks(root: &[u8], header: &[u8; HEADER], op: u32, fault: u32) -> Check<()> {
    check(root.len() >= MARKS + END.len())?;
    check(root[..8] == sentinel(0, 0, b'L') && root[8..120] == *header)?;
    check(root[120..128] == sentinel(0, 0, b'R') && root[128..MARKS] == fault.to_le_bytes())?;
    let data = root.strip_suffix(&END).ok_or(Error::Verification)?;
    records(&data[MARKS..], op, fault)
}
