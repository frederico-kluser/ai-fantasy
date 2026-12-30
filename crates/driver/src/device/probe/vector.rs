//! Frozen u32 qualification vectors, encoded explicitly in little-endian order.
//! This oracle only checks test bytes. It cannot execute any world rule.

use super::{Difference, Invalid};

const GUARD: usize = 64;
const STRIDE: usize = 16;

/// Validated 1D integer diagnostic. At most 17 blocks, one thread per row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vector {
    pub(super) count: u32,
    pub(super) block: u32,
    pub(super) fault: bool,
}

impl Vector {
    /// Select a fixed test length and a qualified physical block width.
    ///
    /// # Errors
    ///
    /// Reject excessive counts or any unqualified geometry.
    pub fn new(count: u32, block: u32) -> Result<Self, Invalid> {
        if count > 1025 {
            return Err(Invalid::Count);
        }
        if !matches!(block, 64 | 128 | 256) {
            return Err(Invalid::Block);
        }
        Ok(Self {
            count,
            block,
            fault: false,
        })
    }

    /// Request a controlled error at the completion boundary of a real launch.
    ///
    /// # Errors
    ///
    /// Empty operations have no completion event.
    pub fn with_sync_fault(mut self) -> Result<Self, Invalid> {
        if self.count == 0 {
            return Err(Invalid::Command);
        }
        self.fault = true;
        Ok(self)
    }

    pub(super) fn size(self) -> usize {
        if self.count == 0 {
            0
        } else {
            GUARD * 2 + STRIDE * self.count as usize
        }
    }

    fn owner(self, i: u32) -> u32 {
        let grid = self.count.div_ceil(self.block);
        (grid << 24) | (self.block << 13) | ((i / self.block) << 8) | (i % self.block)
    }

    pub(super) fn expected(self) -> Vec<u8> {
        let mut frame = vec![0; self.size()];
        for (j, word) in frame.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let guard = 0xac51_00e7 ^ (j as u32).wrapping_mul(0x0123_4567);
            word.copy_from_slice(&guard.to_le_bytes());
        }
        for i in 0..self.count {
            let start = GUARD + i as usize * STRIDE;
            let x = input_word(i);
            let words = [x, reference(x, i), self.owner(i)];
            frame[start..start + 12].copy_from_slice(words.map(u32::to_le_bytes).as_flattened());
        }
        frame
    }

    pub(in crate::device) fn input(self) -> Vec<u8> {
        let mut frame = self.expected();
        for i in 0..self.count as usize {
            let start = GUARD + i * STRIDE;
            for byte in &mut frame[start + 4..start + 12] {
                *byte = !*byte;
            }
        }
        frame
    }

    pub(in crate::device) fn verify(self, actual: &[u8]) -> Result<(), Difference> {
        if actual.len() != self.size() {
            return Err(Difference::Size);
        }
        let expected = self.expected();
        if let Some(at) = expected.iter().zip(actual).position(|(x, y)| x != y) {
            return Err(self.classify(at));
        }
        Ok(())
    }

    fn classify(self, at: usize) -> Difference {
        if at < GUARD {
            return Difference::Prefix(at);
        }
        if at >= self.size() - GUARD {
            return Difference::Suffix(at);
        }
        match (at - GUARD) % STRIDE {
            0..=3 => Difference::Input(at),
            4..=7 => Difference::Field(at),
            8..=11 => Difference::Owner(at),
            _ => Difference::Gap(at),
        }
    }
}

fn input_word(i: u32) -> u32 {
    match i {
        0 => 0,
        1 => u32::MAX,
        2 => 0x8000_0000,
        3 => 0x55aa_55aa,
        _ => i.wrapping_mul(0x1020_3041) ^ 0xdead_beef,
    }
}

fn reference(x: u32, i: u32) -> u32 {
    // Compute the sum at full width, then keep the low 32 bits.
    let word = (3 * u64::from(x) + u64::from(i) + 0x1357_9bdf) as u32;
    word.rotate_left(7) ^ 0xa5a5_5a5a
}
