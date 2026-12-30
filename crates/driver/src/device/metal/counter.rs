//! Guarded Philox batches. Only the device computes the four output words.
use super::Error;
const GUARD: usize = 64;
const STRIDE: usize = 44;
pub(super) const LIMIT: usize = 1025;

pub(super) struct Frame {
    pub bytes: Vec<u8>,
    block: u32,
}

impl Frame {
    pub fn new(input: &[[u32; 6]], block: u32) -> Result<Self, Error> {
        if !(1..=LIMIT).contains(&input.len()) || !matches!(block, 64 | 128 | 256) {
            return Err(Error::Input);
        }
        let mut bytes = vec![0xac; GUARD * 2 + STRIDE * input.len()];
        for (i, row) in input.iter().enumerate() {
            let start = GUARD + i * STRIDE;
            bytes[start..start + 24].copy_from_slice(row.map(u32::to_le_bytes).as_flattened());
            bytes[start + 40..start + STRIDE].fill(0);
        }
        Ok(Self { bytes, block })
    }

    pub fn read(&self, output: &[u8]) -> Result<Vec<[u32; 4]>, Error> {
        let end = self.bytes.len() - GUARD;
        if output.len() != self.bytes.len()
            || output[..GUARD] != self.bytes[..GUARD]
            || output[end..] != self.bytes[end..]
        {
            return Err(Error::Verification);
        }
        let mut words = Vec::new();
        for (i, row) in output[GUARD..end]
            .as_chunks::<STRIDE>()
            .0
            .iter()
            .enumerate()
        {
            let mark = 0x8000_0000 | (i as u32) << 16 | self.block;
            let start = GUARD + i * STRIDE;
            if row[..24] != self.bytes[start..start + 24] || row[40..] != mark.to_le_bytes() {
                return Err(Error::Verification);
            }
            let result = row[24..40].as_chunks::<4>().0;
            words.push(std::array::from_fn(|i| u32::from_le_bytes(result[i])));
        }
        Ok(words)
    }
}
