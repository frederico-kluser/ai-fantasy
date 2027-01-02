//! HCS1 payloads. Only a new receipt carries the private HCB1 tables.
use super::*;
use crate::resident::Signal;

const REPLY: MemoryError = MemoryError::Device(SocietyError::Reply);

fn key(id: Option<u32>) -> Result<u32, MemoryError> {
    if id == Some(NONE) {
        return Err(MemoryError::Format);
    }
    Ok(id.unwrap_or(NONE))
}

fn optional(id: u32) -> Option<u32> {
    (id != NONE).then_some(id)
}

pub(super) fn topic(code: u32) -> Result<Topic, MemoryError> {
    match code {
        1 => Ok(Topic::Debt),
        2 => Ok(Topic::Meal),
        3 => Ok(Topic::Work),
        4 => Ok(Topic::Promise),
        _ => Err(REPLY),
    }
}

// A malformed frame must fail as a whole. The device supplies the precision
// and the projection. The decoder never tries to repair or enrich either.
fn disclosure(fidelity: u32, source: u32, details: &[u32]) -> Result<(), MemoryError> {
    if !(1..=10000).contains(&fidelity)
        || (fidelity < 5000 && source != NONE)
        || (fidelity < 3000 && details != [NONE; 3])
    {
        return Err(REPLY);
    }
    Ok(())
}

impl Memory {
    fn header(&self, book: &Book, mode: u32) -> Result<Vec<u32>, MemoryError> {
        if self.branch != book.evidence(None) || self.revision > book.journal().revision() {
            return Err(MemoryError::Scope);
        }
        Ok(vec![
            mode,
            self.recipient,
            book.journal().latest().clock.now as u32,
        ])
    }

    pub(super) fn receipt(&self, book: &Book, entry: Impression) -> Result<Vec<u32>, MemoryError> {
        let mut words = self.header(book, 0)?;
        words.extend([
            book.journal().revision() as u32,
            self.updated,
            entry.topic as u32,
            key(entry.commitment)?,
            entry.impact as u32,
            entry.event,
            self.episodes.len() as u32,
        ]);
        words.extend(self.episodes.iter().map(|e| e[0]));
        book.evidence(Some(&mut words));
        Ok(words)
    }

    fn private(&self, words: &mut Vec<u32>) {
        words.extend([self.episodes.len() as u32, self.tellings.len() as u32]);
        words.extend_from_slice(self.episodes.as_flattened());
        words.extend_from_slice(self.tellings.as_flattened());
    }

    pub(super) fn question(&self, book: &Book, cue: CueV1) -> Result<Vec<u32>, MemoryError> {
        let mut words = self.header(book, 1)?;
        words.extend([
            cue.as_of,
            cue.topic as u32,
            key(cue.person)?,
            key(cue.place)?,
            key(cue.commitment)?,
            cue.limit,
            1,
        ]);
        self.private(&mut words);
        Ok(words)
    }

    pub(super) fn action(&self, book: &Book, telling: Retell) -> Result<Vec<u32>, MemoryError> {
        let mut words = self.header(book, 2)?;
        let decisions = &book.journal().latest().resolved;
        words.extend([
            telling.episode,
            telling.cause,
            decisions.len() as u32,
            self.updated,
            0,
            0,
            0,
        ]);
        self.private(&mut words);
        for decision in decisions {
            let e = decision.event;
            words.extend([
                e.id as u32,
                (e.id >> 32) as u32,
                e.actor,
                u32::from(decision.granted),
                e.due as u32,
                (e.due >> 32) as u32,
            ]);
        }
        Ok(words)
    }

    pub(super) fn confirm(
        &self,
        reply: &[u32],
        entry: Impression,
        at: u32,
    ) -> Result<([u32; EPISODE], Perception), MemoryError> {
        let Some((&row, [signal])) = reply.split_first_chunk::<EPISODE>() else {
            return Err(REPLY);
        };
        if self.episodes.len() >= LIMIT {
            return Err(REPLY);
        }
        let expected = [entry.event, self.episodes.len() as u32 + 1, at];
        if row[..3] != expected || row[4] != entry.topic as u32 || row[8] != entry.impact as u32 {
            return Err(REPLY);
        }
        disclosure(row[9], row[3], &row[5..8])?;
        if row[10] > 1 || row[11] > 10000 {
            return Err(REPLY);
        }
        let signal = match signal {
            2 => Signal::Loss,
            9 => Signal::Gain,
            10 => Signal::Surprise,
            _ => return Err(REPLY),
        };
        let view = Perception {
            id: row[1].into(),
            recipient: self.recipient,
            source: optional(row[3]),
            subject: row[4],
            signal,
            importance: row[11],
            fidelity: row[9],
            at: at.into(),
        };
        Ok((row, view))
    }
}

fn read(row: &[u32; 14], at: u32) -> Result<Remembered, MemoryError> {
    if !(1..=LIMIT as u32).contains(&row[0])
        || row[1] > at
        || row[12] > TELLINGS as u32
        || row[13] > 1
    {
        return Err(REPLY);
    }
    disclosure(row[8], row[2], &row[4..7])?;
    if row[9..=11].iter().any(|&value| value > 10000) {
        return Err(REPLY);
    }
    Ok(Remembered {
        episode: row[0],
        received: row[1],
        source: optional(row[2]),
        topic: topic(row[3])?,
        commitment: optional(row[4]),
        place: optional(row[5]),
        amount: optional(row[6]),
        impact: row[7] as i32,
        fidelity: row[8],
        recency: row[9],
        relevance: row[10],
        score: row[11],
        reinforcements: row[12],
        direct: row[13] == 1,
    })
}

pub(super) fn projection(reply: &[u32], cue: CueV1) -> Result<Recall, MemoryError> {
    let (&act, body) = reply.split_first().ok_or(REPLY)?;
    let answer = match act {
        2 => Act::Ask,
        11 => Act::Accept,
        12 => Act::Refuse,
        _ => return Err(REPLY),
    };
    let (chunks, tail) = body.as_chunks::<14>();
    if !tail.is_empty() || chunks.len() > cue.limit.min(8) as usize {
        return Err(REPLY);
    }
    let rows = chunks
        .iter()
        .map(|row| read(row, cue.as_of))
        .collect::<Result<_, _>>()?;
    Ok(Recall { rows, answer })
}
