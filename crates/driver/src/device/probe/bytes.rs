//! All offsets are canonical byte offsets. Never cast host memory to a device struct.

use super::{CANONICAL, Pattern, Plan};

const SIZE: usize = 2368;
const INPUT: usize = 192;
const OUTPUT: usize = 1248;
const STRIDE: usize = 32;
const TAIL: usize = 2304;

/// First discrepancy in a complete device readback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    /// Submission, completion or resource evidence is inconsistent.
    Completion,
    /// Unexpected byte count.
    Size,
    /// Leading canary offset.
    Prefix(usize),
    /// Word in the canonical layout table.
    Layout(usize),
    /// Input offset changed.
    Input(usize),
    /// Active row padding offset changed.
    Gap(usize),
    /// Wrong thread at this offset.
    Owner(usize),
    /// A byte outside the active rows changed.
    Unused(usize),
    /// Echoed field offset differs.
    Field(usize),
    /// Trailing canary offset.
    Suffix(usize),
    /// This phase took more device memory than its price.
    Peak(usize),
    /// Free memory ended above the first reading, so no peak is conclusive.
    Baseline,
}

impl Plan {
    pub(crate) fn input(self) -> Vec<u8> {
        if self.count == 0 {
            return Vec::new();
        }
        let mut bytes = vec![0_u8; SIZE];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = (i as u8).wrapping_mul(113).wrapping_add(0x73);
        }
        for i in 0..self.count as usize {
            let source = INPUT + STRIDE * i;
            encode(&mut bytes[source..source + STRIDE], self.pattern, i as u32);
            poison(&mut bytes, i, self.block);
        }
        bytes
    }

    pub(super) fn expected(self) -> Vec<u8> {
        let mut bytes = self.input();
        if bytes.is_empty() {
            return bytes;
        }
        for (index, word) in CANONICAL.into_iter().enumerate() {
            let pos = 64 + 4 * index;
            bytes[pos..pos + 4].copy_from_slice(&word.to_le_bytes());
        }
        for i in 0..self.count as usize {
            let src = INPUT + STRIDE * i;
            let dst = OUTPUT + STRIDE * i;
            bytes[dst] = bytes[src];
            bytes.copy_within(src + 2..src + 28, dst + 2);
            bytes[dst + 28..dst + 30].copy_from_slice(&owner(i, self.block).to_le_bytes());
        }
        bytes
    }

    /// Verify every returned byte, including canaries, gaps and unused rows.
    ///
    /// # Errors
    ///
    /// Reports the first mismatch. A successful comparison never authorizes domain work.
    pub fn verify(self, actual: &[u8]) -> Result<(), Difference> {
        let expected = self.expected();
        if expected.len() != actual.len() {
            return Err(Difference::Size);
        }
        if let Some(at) = expected.iter().zip(actual).position(|(x, y)| x != y) {
            return Err(self.classify(at));
        }
        Ok(())
    }

    fn classify(self, at: usize) -> Difference {
        match at {
            0..64 => Difference::Prefix(at),
            64..INPUT => Difference::Layout((at - 64) / 4),
            INPUT..OUTPUT => Difference::Input(at),
            TAIL.. => Difference::Suffix(at),
            _ if at >= OUTPUT + self.count as usize * STRIDE => Difference::Unused(at),
            _ => output_field(at),
        }
    }
}

fn output_field(at: usize) -> Difference {
    match (at - OUTPUT) % STRIDE {
        1 | 30 | 31 => Difference::Gap(at),
        28 | 29 => Difference::Owner(at),
        _ => Difference::Field(at),
    }
}

// Every expected payload and owner byte starts with a different value.
// An omitted store cannot succeed by coincidence, even for the zero pattern.
fn poison(bytes: &mut [u8], i: usize, block: u32) {
    let src = INPUT + STRIDE * i;
    let dst = OUTPUT + STRIDE * i;
    bytes[dst] = !bytes[src];
    for j in 2..28 {
        bytes[dst + j] = !bytes[src + j];
    }
    bytes[dst + 28..dst + 30].copy_from_slice(&(!owner(i, block)).to_le_bytes());
}

fn owner(row: usize, block: u32) -> u16 {
    (block * 64 + row as u32) as u16
}

fn encode(row: &mut [u8], pattern: Pattern, index: u32) {
    let payload = &mut row[2..28];
    match pattern {
        Pattern::Zero => payload.fill(0),
        Pattern::Max => {
            payload.fill(255);
            payload[18..22].copy_from_slice(&i32::MAX.to_le_bytes());
        }
        Pattern::Alternating => {
            for pair in payload.as_chunks_mut::<2>().0 {
                pair.copy_from_slice(&[0x55, 0xaa]);
            }
        }
        Pattern::Mixed => {
            for (j, byte) in payload.iter_mut().enumerate() {
                *byte = (j as u8).wrapping_mul(13).wrapping_add(index as u8);
            }
            payload[18..22].copy_from_slice(&(i32::MIN + index as i32).to_le_bytes());
            payload[22..26].copy_from_slice(&(0x0123_4567 ^ index).to_le_bytes());
        }
    }
    row[0] = payload[0];
}
