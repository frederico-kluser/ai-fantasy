//! HCW1. A private origin plus an ordered log, and the result of replay as
//! comparison bytes. Never decode untrusted bytes into a resident or plan.
use super::*;
use crate::journal::{MAX_BYTES, checksum};
use std::io::{self, Read, Write};

const MAGIC: &[u8] = b"HCW1LE\r\n";
// Two HCJ1 journals, two bounded resident/plan records and at most 256 steps.
const LIMIT: usize = 2 * MAX_BYTES + 8192 + 20 * MAX_RECORDS;

impl From<io::Error> for WalkFailure {
    fn from(error: io::Error) -> Self {
        JournalError::from(error).into()
    }
}

fn identity(bytes: &mut Vec<u8>, key: ActionKey) {
    for n in [key.branch, key.revision, key.id] {
        bytes.extend(n.to_le_bytes());
    }
}

fn plan_words(plan: &MealPlan) -> Vec<u32> {
    let target = match plan.intent() {
        Intent::AskForFood { person } => person,
        _ => 0,
    };
    let mut words = vec![
        plan.actor(),
        plan.at() as u32,
        (plan.at() >> 32) as u32,
        plan.hunger().points,
        plan.hunger().remainder,
        plan.place(),
        plan.building(),
        plan.home(),
        plan.has_portion() as u32,
        plan.locked() as u32,
        plan.intent().tag(),
        target,
    ];
    if let Some(t) = plan.walk() {
        words.extend([
            t.from,
            t.to,
            t.departure as u32,
            (t.departure >> 32) as u32,
            t.arrival as u32,
            (t.arrival >> 32) as u32,
            t.routes.len() as u32,
        ]);
        words.extend(&t.routes);
    }
    words
}

fn continuation(out: &mut Vec<u8>, person: &Resident, plan: &MealPlan) -> Result<(), Error> {
    for words in [crate::resident::wire::checkpoint(person)?, plan_words(plan)] {
        out.extend((words.len() as u32).to_le_bytes());
        out.extend(words.into_iter().flat_map(u32::to_le_bytes));
    }
    Ok(())
}

pub(super) fn source(origin: WalkOrigin<'_>) -> Result<Vec<u8>, WalkFailure> {
    let mut bytes = MAGIC.to_vec();
    identity(&mut bytes, origin.key);
    continuation(&mut bytes, origin.person, origin.plan)?;
    let start = bytes.len();
    origin.journal.save(&mut bytes)?;
    bytes.extend(((bytes.len() - start) as u32).to_le_bytes());
    Ok(bytes)
}

impl Step {
    fn encode(self, bytes: &mut Vec<u8>) {
        let (tag, at, stop) = match self {
            Self::Advance { until, stop } => (0, until, stop),
            Self::Confirm(outcome) => {
                let (tag, at) = wire::observation(outcome);
                (tag, at, 0)
            }
        };
        bytes.extend(tag.to_le_bytes());
        bytes.extend(at.to_le_bytes());
        bytes.extend(stop.to_le_bytes());
    }

    fn read(row: &[u8; 20]) -> Result<Self, WalkFailure> {
        let fields = row.as_chunks::<4>().0;
        let word = |i: usize| u32::from_le_bytes(fields[i]);
        let at = wire::pair(word(1), word(2));
        let stop = wire::pair(word(3), word(4));
        match (word(0), stop) {
            (0, _) => Ok(Self::Advance { until: at, stop }),
            (1, 0) => Ok(Self::Confirm(WalkOutcome::Arrived { at })),
            (2, 0) => Ok(Self::Confirm(WalkOutcome::Blocked { at })),
            (3, 0) => Ok(Self::Confirm(WalkOutcome::DoorLocked { at })),
            _ => Err(WalkFailure::Format),
        }
    }
}

pub(super) fn checked(input: impl Read) -> Result<Vec<u8>, WalkFailure> {
    let mut bytes = Vec::new();
    input.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    let (body, stamp) = bytes.split_last_chunk::<8>().ok_or(WalkFailure::Format)?;
    if bytes.len() > LIMIT
        || !body.starts_with(MAGIC)
        || checksum(body) != u64::from_le_bytes(*stamp)
    {
        return Err(WalkFailure::Format);
    }
    Ok(bytes)
}

pub(super) fn history(source: &[u8]) -> Result<&[u8], WalkFailure> {
    let (body, size) = source.split_last_chunk::<4>().ok_or(WalkFailure::Format)?;
    let start = body
        .len()
        .checked_sub(u32::from_le_bytes(*size) as usize)
        .ok_or(WalkFailure::Format)?;
    Ok(&body[start..])
}

pub(super) fn steps(bytes: &[u8], source: &[u8]) -> Result<Vec<Step>, WalkFailure> {
    let rest = bytes.strip_prefix(source).ok_or(WalkFailure::Origin)?;
    let (count, tail) = rest.split_first_chunk::<4>().ok_or(WalkFailure::Format)?;
    let n = u32::from_le_bytes(*count) as usize;
    if n > MAX_RECORDS || tail.len() < n * 20 + 8 {
        return Err(WalkFailure::Format);
    }
    tail[..n * 20]
        .as_chunks::<20>()
        .0
        .iter()
        .map(Step::read)
        .collect()
}

impl WalkSession {
    fn bytes(&self) -> Result<Vec<u8>, WalkFailure> {
        let mut bytes = self.source.clone();
        bytes.extend((self.steps.len() as u32).to_le_bytes());
        for step in &self.steps {
            step.encode(&mut bytes);
        }
        self.journal.save(&mut bytes)?;
        continuation(&mut bytes, &self.person, &self.plan)?;
        bytes.extend(checksum(&bytes).to_le_bytes());
        Ok(bytes)
    }

    /// Save the origin, simulated cuts, physical observation if any, and
    /// complete current receipts to a new, private stream.
    ///
    /// # Errors
    /// Reports incomplete writes or a flush failure. Keep the prior generation.
    pub fn save(&self, mut output: impl Write) -> Result<(), WalkFailure> {
        output.write_all(&self.bytes()?)?;
        output.flush()?;
        Ok(())
    }

    /// Publish to a fresh private name with the same durability as [Journal::publish].
    ///
    /// # Errors
    /// Fails if the name exists or storage cannot be synchronized.
    #[cfg(unix)]
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Result<(), WalkFailure> {
        crate::checkpoint::persist(path.as_ref(), |file| self.save(file))
    }

    /// Reopen from the same trusted origin. Compare the entire original
    /// key, journal, resident and route before replaying any steps. Compare
    /// the saved journal and continuation to the replay byte for byte.
    ///
    /// # Errors
    /// Rejects malformed or mismatched storage, a substituted origin, or a
    /// failure to reproduce the session. The storage checksum is not authentication.
    pub fn reopen(
        gpu: &LocalGpu,
        origin: WalkOrigin<'_>,
        input: impl Read,
        block: u32,
    ) -> Result<Self, WalkFailure> {
        let bytes = checked(input)?;
        let mut session = Self::issue(origin)?;
        let commands = steps(&bytes, &session.source)?;
        let saved = history(&bytes[..session.source.len()])?;
        session.journal = Journal::reopen(gpu, saved, block)?;
        for step in commands {
            match step {
                Step::Advance { until, stop } => {
                    session.advance(gpu, until, stop, block)?;
                }
                Step::Confirm(outcome) => {
                    session.confirm(
                        gpu,
                        WalkReply {
                            key: origin.key,
                            outcome,
                        },
                        block,
                    )?;
                }
            }
        }
        if session.bytes()? != bytes {
            return Err(WalkFailure::Mismatch);
        }
        Ok(session)
    }
}
