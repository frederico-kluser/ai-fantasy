//! HCL1 stores the ordered private inputs, exact device records and one HCB1.
use super::*;
use crate::{
    biography::BOOK_BYTES,
    journal::{JournalError, checksum},
};
use std::io::Read;

const MAGIC: &[u8; 8] = b"HCL1LE\r\n";
const INPUT: usize = 6 * 4;
const BOUND: usize =
    24 + (LIMIT + TELLINGS) * INPUT + (LIMIT * EPISODE + TELLINGS * 3) * 4 + BOOK_BYTES;
const BAD: HistoryError = HistoryError::Format;

pub(super) struct Packet<'a> {
    pub(super) recipient: u32,
    pub(super) steps: Vec<Step>,
    pub(super) expected: &'a [u8],
    pub(super) book: &'a [u8],
}

impl Step {
    fn words(&self) -> [u32; 6] {
        let revision = self.revision as u32;
        match self.action {
            Experience::Receive(e) => [
                revision,
                0,
                e.event,
                e.topic as u32,
                e.commitment.unwrap_or(NONE),
                e.impact as u32,
            ],
            Experience::Retell(t) => [revision, 1, t.episode, t.cause, 0, 0],
        }
    }

    fn read(bytes: &[u8; INPUT]) -> Result<Self, HistoryError> {
        let mut words = [0; 6];
        for (word, value) in words.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*value);
        }
        let [revision, tag, key, kind, extra, impact] = words;
        let action = match tag {
            0 => Experience::Receive(Impression {
                event: key,
                topic: wire::topic(kind).map_err(|_| BAD)?,
                commitment: (extra != NONE).then_some(extra),
                impact: impact as i32,
            }),
            1 if extra == 0 && impact == 0 => Experience::Retell(Retell {
                episode: key,
                cause: kind,
            }),
            _ => return Err(BAD),
        };
        Ok(Self {
            revision: revision as usize,
            action,
        })
    }
}

fn size(steps: &[Step]) -> Result<usize, HistoryError> {
    let mut previous = 2;
    let mut receipts = 0;
    for step in steps {
        if !(previous..=MAX_RECORDS).contains(&step.revision) {
            return Err(BAD);
        }
        previous = step.revision;
        receipts += usize::from(matches!(step.action, Experience::Receive(_)));
    }
    let tellings = steps.len() - receipts;
    if receipts > LIMIT || tellings > TELLINGS {
        return Err(BAD);
    }
    Ok(4 * (receipts * EPISODE + tellings * 3))
}

pub(super) fn decode(bytes: &[u8]) -> Result<Packet<'_>, HistoryError> {
    if bytes.len() > BOUND {
        return Err(BAD);
    }
    let (body, seal) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
    let (header, payload) = body.split_first_chunk::<16>().ok_or(BAD)?;
    if &header[..8] != MAGIC || checksum(body) != u64::from_le_bytes(*seal) {
        return Err(BAD);
    }
    let recipient = u32::from_le_bytes(header[8..12].try_into().unwrap());
    let count = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
    if recipient == NONE || count > LIMIT + TELLINGS {
        return Err(BAD);
    }
    let (inputs, rest) = payload.split_at_checked(count * INPUT).ok_or(BAD)?;
    let steps = inputs
        .as_chunks::<INPUT>()
        .0
        .iter()
        .map(Step::read)
        .collect::<Result<Vec<_>, _>>()?;
    let (expected, book) = rest.split_at_checked(size(&steps)?).ok_or(BAD)?;
    Ok(Packet {
        recipient,
        steps,
        expected,
        book,
    })
}

impl Memory {
    fn records(&self) -> Vec<u8> {
        self.episodes
            .as_flattened()
            .iter()
            .chain(self.tellings.as_flattened())
            .copied()
            .flat_map(u32::to_le_bytes)
            .collect()
    }
}

impl PersonalHistory {
    /// Save an HCL1 generation to be held privately by the coordinator.
    /// This checksum only detects accidental damage. Retain the previous
    /// generation until a new one has been confirmed and safely stored.
    ///
    /// # Errors
    /// Propagates any underlying journal encoding failure.
    pub fn save(&self) -> Result<Vec<u8>, HistoryError> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(self.memory.recipient.to_le_bytes());
        bytes.extend((self.steps.len() as u32).to_le_bytes());
        for step in &self.steps {
            bytes.extend(step.words().into_iter().flat_map(u32::to_le_bytes));
        }
        bytes.extend(self.memory.records());
        bytes.extend(self.book.save()?);
        bytes.extend(checksum(&bytes).to_le_bytes());
        Ok(bytes)
    }

    /// Replay a bounded HCL1 generation on the device at the original cuts.
    /// Stored private rows only serve to verify the replay result.
    ///
    /// # Errors
    /// Rejects invalid storage, command or receipt failures and replay mismatches.
    pub fn reopen(gpu: &LocalGpu, input: impl Read, block: u32) -> Result<Self, HistoryError> {
        let mut bytes = Vec::new();
        input
            .take(BOUND as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(JournalError::from)
            .map_err(Error::from)?;
        let packet = decode(&bytes)?;
        let book = Book::reopen(gpu, packet.book, block)?;
        let life = Self::replay(gpu, book, packet.recipient, packet.steps, block)?;
        if life.memory.records() != packet.expected {
            return Err(HistoryError::Mismatch);
        }
        Ok(life)
    }
}
