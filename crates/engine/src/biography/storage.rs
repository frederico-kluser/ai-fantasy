//! HCB1 encapsulates one HCJ1 journal and the ordered fact and receipt tables.
use super::*;
use crate::journal::{MAX_BYTES, checksum};
use std::io::Read;

const MAGIC: &[u8; 8] = b"HCB1LE\r\n";
const MAX_WORDS: usize = 2 + LIMIT * (14 + 7);
pub(crate) const BOUND: usize = 24 + MAX_WORDS * 4 + MAX_BYTES;

pub(super) fn parse(bytes: &[u8]) -> Result<(u32, Data, &[u8]), Error> {
    let (body, seal) = bytes.split_last_chunk::<8>().ok_or(Error::Format)?;
    if body.len() < 16
        || body.get(..8) != Some(MAGIC)
        || checksum(body) != u64::from_le_bytes(*seal)
    {
        return Err(Error::Format);
    }
    let branch = u32::from_le_bytes(body[8..12].try_into().unwrap());
    let count = u32::from_le_bytes(body[12..16].try_into().unwrap()) as usize;
    if branch == NONE || count > MAX_WORDS || body.len() < 16 + count * 4 {
        return Err(Error::Format);
    }
    let (payload, journal) = body[16..].split_at(count * 4);
    let words = payload
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .collect::<Vec<_>>();
    Ok((branch, Data::decode(&words)?, journal))
}

impl Book {
    /// Encode one private HCB1 generation for storage in a trusted location.
    /// The checksum protects against accidental corruption only.
    ///
    /// # Errors
    /// Propagates any journal encoding failure.
    pub fn save(&self) -> Result<Vec<u8>, Error> {
        let mut words = Vec::new();
        self.root.encode(&mut words);
        let mut bytes = MAGIC.to_vec();
        bytes.extend(self.branch.to_le_bytes());
        bytes.extend((words.len() as u32).to_le_bytes());
        bytes.extend(words.into_iter().flat_map(u32::to_le_bytes));
        self.journal.save(&mut bytes)?;
        bytes.extend(checksum(&bytes).to_le_bytes());
        Ok(bytes)
    }

    /// Read one bounded HCB1 generation and replay clock and history on device.
    ///
    /// # Errors
    /// Rejects incompatible formats, damaged receipts and failed replays.
    pub fn reopen(gpu: &LocalGpu, input: impl Read, block: u32) -> Result<Self, Error> {
        let mut bytes = Vec::new();
        input
            .take(BOUND as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(JournalError::from)?;
        if bytes.len() > BOUND {
            return Err(Error::Format);
        }
        let (branch, data, saved) = parse(&bytes)?;
        let journal = Journal::reopen(gpu, saved, block)?;
        if journal.latest().clock.now >= u64::from(NONE) {
            return Err(Error::Format);
        }
        data.bind(&journal)?;
        let root = data.confirm(gpu, &journal, journal.revision(), block)?;
        Ok(Self {
            branch,
            journal,
            root,
        })
    }
}
