//! HCA1 stores only inputs. No predicted reaction crosses a restore boundary.
use super::*;
use crate::journal::checksum;
const HEADER: usize = 16;
const ROW: usize = 21;
const LIMIT: usize = 64;
const BAD: SocietyError = SocietyError::Reply;

impl Reading {
    fn encode(&self) -> Result<[u32; ROW]> {
        let p = self.receipt;
        if p.source == Some(u32::MAX) {
            return Err(SocietyError::Refused(Refusal::Invalid));
        }
        Ok([
            p.id as u32,
            (p.id >> 32) as u32,
            p.recipient,
            p.source.unwrap_or(u32::MAX),
            p.subject,
            p.signal as u32,
            p.importance,
            p.fidelity,
            p.at as u32,
            (p.at >> 32) as u32,
            self.act as u32,
            self.impact as u32,
            self.own,
            self.external,
            self.exposure,
            self.novelty,
            self.confidence,
            self.risk,
            self.exercise,
            self.practice as u32,
            u32::from(self.direct),
        ])
    }
}

impl Mind {
    pub(super) fn append(&self, at: u32, batch: &[Reading]) -> Result<Self> {
        let count = self.words[3] as usize;
        if batch.len() > LIMIT - count {
            return Err(SocietyError::Refused(Refusal::Capacity));
        }
        let start = self.words[2];
        if at < start || batch.iter().any(|item| item.receipt.at < u64::from(start)) {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        let mut words = self.words.clone();
        words[2] = at;
        words[3] += batch.len() as u32;
        for item in batch {
            words.extend(item.encode()?);
        }
        Ok(Self { words })
    }

    /// Store a private HCA1 input journal. Its checksum detects accidental
    /// damage. Use trusted storage bound to the resident and branch.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        let mut bytes = b"HCA1".to_vec();
        bytes.extend(self.words.iter().flat_map(|word| word.to_le_bytes()));
        bytes.extend(checksum(&bytes).to_le_bytes());
        bytes
    }

    /// Check a complete HCA1 journal and replay every reading on the device.
    ///
    /// # Errors
    /// Fails for malformed archives, invalid inputs, transport or reply errors.
    pub fn restore(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        let mind = Self::parse(bytes)?;
        mind.replay(gpu, block)?;
        Ok(mind)
    }

    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        if !(12 + HEADER * 4..=12 + (HEADER + ROW * LIMIT) * 4).contains(&bytes.len()) {
            return Err(BAD);
        }
        let (body, tag) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
        if checksum(body) != u64::from_le_bytes(*tag) {
            return Err(BAD);
        }
        let (raw, tail) = body.strip_prefix(b"HCA1").ok_or(BAD)?.as_chunks::<4>();
        let words: Vec<_> = raw.iter().copied().map(u32::from_le_bytes).collect();
        let count = words[3] as usize;
        if !tail.is_empty() || count > LIMIT || words.len() != HEADER + ROW * count {
            return Err(BAD);
        }
        if words[0] != 1 || words[4] != 0 || words[15] != 0 {
            return Err(BAD);
        }
        Ok(Self { words })
    }

    pub(super) fn decode(&self, reply: &[u32]) -> Result<(Reaction, Option<Cue>)> {
        let (head, rows) = reply.split_first_chunk::<21>().ok_or(BAD)?;
        if head[..4] != self.words[..4] || rows.len() != 13 * head[3] as usize {
            return Err(BAD);
        }
        let cue = match (self.words[4], head[4]) {
            (1, 1) => Some(Cue::Calm),
            (1, 2) => Some(Cue::Tense),
            (0 | 2..=4, 0) => None,
            _ => return Err(BAD),
        };
        let mut reaction = diagnosis(head)?;
        for (row, receipt) in rows
            .as_chunks::<13>()
            .0
            .iter()
            .zip(self.words[HEADER..].as_chunks::<ROW>().0)
        {
            reaction.causes.push(cause(row, receipt)?);
        }
        Ok((reaction, cue))
    }
}

fn diagnosis(head: &[u32; 21]) -> Result<Reaction> {
    let levels: [u32; 10] = head[11..].try_into().map_err(|_| BAD)?;
    if head[8] > head[3] || levels.iter().any(|&level| level > 10000) {
        return Err(BAD);
    }
    if outside(&head[5..8], 10000) || outside(&head[9..11], 1000) {
        return Err(BAD);
    }
    Ok(Reaction {
        resident: head[1],
        at: head[2],
        levels,
        stable: head[5] as i32,
        trend: head[6] as i32,
        effective: head[7] as i32,
        qualifying: head[8],
        goal: head[9] as i32,
        tone: head[10] as i32,
        causes: Vec::with_capacity(head[3] as usize),
    })
}

fn outside(words: &[u32], limit: u32) -> bool {
    words.iter().any(|&v| (v as i32).unsigned_abs() > limit)
}

fn cause(row: &[u32], receipt: &[u32]) -> Result<Cause> {
    if row[..2] != receipt[..2] || row[2] > 10000 || outside(&row[3..], row[2]) {
        return Err(BAD);
    }
    let values: [u32; 10] = row[3..].try_into().map_err(|_| BAD)?;
    Ok(Cause {
        id: u64::from(row[0]) | u64::from(row[1]) << 32,
        strength: row[2],
        contribution: values.map(|v| v as i32),
    })
}
