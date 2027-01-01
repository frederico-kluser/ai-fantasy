//! HCF1 pins the recipe, including its map, population, actions and timings.
//! Only the day and the HCJ1 journal vary. Each continuation is rebuilt on
//! the GPU, never from resident or account data supplied by the file.
use super::{Chronicle, ChronicleError, LAST};
use crate::{
    LocalGpu,
    journal::{Journal, MAX_BYTES, checksum},
};
use std::io::{Read, Write};

#[cfg(test)]
mod tests;

const MAGIC: &[u8; 8] = b"HCF1LE\r\n";
const LIMIT: usize = MAGIC.len() + 4 + MAX_BYTES + 8;

fn frame(journal: &Journal, day: u32) -> Result<Vec<u8>, ChronicleError> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend(day.to_le_bytes());
    journal.save(&mut bytes)?;
    bytes.extend(checksum(&bytes).to_le_bytes());
    Ok(bytes)
}

fn checked(input: impl Read) -> Result<(u32, Vec<u8>), ChronicleError> {
    use ChronicleError::Format;
    let mut bytes = Vec::new();
    input.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    let (body, stamp) = bytes.split_last_chunk::<8>().ok_or(Format)?;
    if bytes.len() > LIMIT || checksum(body) != u64::from_le_bytes(*stamp) {
        return Err(Format);
    }
    let payload = body.strip_prefix(MAGIC).ok_or(Format)?;
    let (number, journal) = payload.split_first_chunk::<4>().ok_or(Format)?;
    let day = u32::from_le_bytes(*number);
    if !(1..=LAST).contains(&day) || journal.is_empty() {
        return Err(Format);
    }
    Ok((day, journal.to_vec()))
}

impl Chronicle {
    /// Write this cut as a private HCF1 generation to an unpublished stream.
    ///
    /// # Errors
    /// Returns any write or flush error. The stream may contain a prefix.
    pub fn save(&self, mut output: impl Write) -> Result<(), ChronicleError> {
        output.write_all(&frame(&self.journal, self.day())?)?;
        output.flush()?;
        Ok(())
    }

    /// Publish under a fresh name in a trusted local directory. Retain the
    /// previous acknowledged generation until this operation succeeds.
    ///
    /// # Errors
    /// Fails on a name collision or a write, link or synchronization error.
    /// A late sync failure can leave the new name visible.
    #[cfg(unix)]
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Result<(), ChronicleError> {
        crate::checkpoint::persist(path.as_ref(), |file| self.save(file))
    }

    /// Check the bounded HCF1 envelope, replay every [Journal] command on
    /// the GPU and rebuild the village up to the recorded day. The checksum
    /// detects storage damage. It does not authenticate the writer.
    ///
    /// # Errors
    /// Rejects a damaged or inconsistent generation, an unsupported recipe,
    /// a mismatched replay or a failed device submission.
    pub fn reopen(gpu: &LocalGpu, input: impl Read, block: u32) -> Result<Self, ChronicleError> {
        let (day, bytes) = checked(input)?;
        let journal = Journal::replay(gpu, &bytes, block, |origin, records| {
            super::validate(day, origin, records.iter().map(|(command, _)| command))
        })?;
        Self::from_journal(gpu, journal, block)
    }
}
