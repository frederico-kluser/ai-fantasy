//! Bounded private HCM1 journals. Imported records are replay constraints,
//! never a source of trusted actions or a confirmed month.
use super::*;
use std::io::{Read, Write};

const MAGIC: &[u8; 8] = b"HCM1LE\r\n";
const LIMIT: usize = Mode::Month.values() + 2 * Mode::Play.values() + 32;

impl Month {
    pub(super) fn body(&self) -> Vec<u32> {
        let mut words = self.plan.words().to_vec();
        packet(&mut words, &self.calendar.words);
        words.push(self.speech.len() as u32);
        for event in &self.speech {
            packet(&mut words, event.words());
        }
        words
    }

    /// Write this revision, including private observations, to a new stream.
    /// The checksum detects storage damage. It cannot identify the writer.
    ///
    /// # Errors
    /// Rejects a failed write, a failed flush or an oversized archive.
    pub fn save(&self, to: impl Write) -> Check<()> {
        archive::store(to, MAGIC, LIMIT, self.body())
    }

    /// Synchronize a private file and publish it under a new name in a
    /// trusted directory supporting hard links and directory synchronization.
    ///
    /// # Errors
    /// Existing targets and file system failures return [Failure::Io].
    /// The new name may be visible if the final directory sync fails.
    #[cfg(unix)]
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Check<()> {
        crate::checkpoint::persist(path.as_ref(), |output| self.save(output))
    }
}
impl Plan {
    fn read(r: &mut Reader<'_>) -> Check<Self> {
        let flags = r.word()?;
        let seed = [r.word()?, r.word()?];
        let rent = r.word()?;
        let wage = r.word()?;
        if flags >= 32 || !(1..=10_000).contains(&rent) || !(1..=10_000).contains(&wage) {
            return Err(Failure::Format);
        }
        let spontaneous = (flags & 16 != 0).then_some(seed);
        if spontaneous.is_none() && seed != [11, 23] {
            return Err(Failure::Format);
        }
        Ok(Self {
            late: flags & 1 != 0,
            correction: flags & 2 != 0,
            reverse: flags & 4 != 0,
            grid: flags & 8 != 0,
            spontaneous,
            rent,
            wage,
        })
    }
}
impl Trial {
    /// Validate private HCM1 storage before requesting GPU replay. The
    /// device must reproduce the day-15 prefix to continue. A saved full
    /// month must also reproduce the calendar and both exchange records.
    ///
    /// # Errors
    /// Rejects malformed, damaged, oversized or unreadable archives.
    pub fn reopen(from: impl Read) -> Check<Self> {
        let body = archive::data(from, MAGIC, LIMIT)?;
        let mut r = Reader(&body);
        let plan = Plan::read(&mut r)?;
        let words = r.block()?;
        bound(words.len(), Mode::Month.values())?;
        let data = Calendar::read(words.into())?;
        data.contract(plan)?;
        if r.count()? != data.requests.len() {
            return Err(Failure::Format);
        }
        for _ in &data.requests {
            let bytes = r.block()?;
            bound(bytes.len(), Mode::Play.values())?;
            Encounter::read(bytes.into())?;
        }
        r.close()?;
        let expected = (data.current.days == 30).then(|| body.into());
        Ok(Self {
            plan,
            stage: 3,
            prior: data.prefix().into(),
            expected,
        })
    }
}
