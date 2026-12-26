//! Bounded parsing of the two private tables returned by Minutes.
//! Facts belong to the world. Notices belong to the recipient.
use super::*;

/// One world fact observed in an encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Sequence number within this encounter.
    pub id: u32,
    /// Absolute second of occurrence.
    pub at: u32,
    /// Speaker or actor, absent on an external interruption.
    pub author: Option<u32>,
    /// Bit mask of participating residents.
    pub participants: u32,
    /// Source code, e.g. an act or an external event.
    pub origin: u32,
    /// Source identifier.
    pub source: u32,
}
/// One recipient-specific delivery of a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    /// Sequence number within this encounter.
    pub id: u32,
    /// Referenced fact.
    pub fact: u32,
    /// Village resident receiving this notice.
    pub resident: u32,
    /// Recipient perspective.
    pub perspective: u32,
    /// Absolute second of delivery.
    pub at: u32,
}
#[derive(Clone, Default)]
pub(super) struct Minutes {
    pub facts: Vec<Fact>,
    pub notices: Vec<Notice>,
}
impl Minutes {
    pub fn check(&self, counts: &[u32]) -> Check<()> {
        if counts != [self.facts.len() as u32, self.notices.len() as u32] {
            return Err(Failure::Format);
        }
        Ok(())
    }
    pub fn append(&mut self, block: &[u32]) -> Check<()> {
        let mut r = Reader(block);
        let header = r.take(5)?;
        if header[2] >= 5 || header[3] > 2 || header[4] > 2 {
            return Err(Failure::Format);
        }
        record::read_draws(&mut r)?;
        for _ in 0..r.count()? {
            record::event(&mut r)?;
        }
        r.take(9)?;
        bound(r.table(5)?.len(), 5 * 64)?;
        let counts = r.take(2)?;
        self.entries(r.table(14)?)?;
        self.deliveries(r.table(5)?)?;
        self.check(counts)?;
        r.close()
    }
    fn entries(&mut self, table: &[u32]) -> Check<()> {
        bound(self.facts.len() + table.len() / 14, 2)?;
        for item in table.as_chunks::<14>().0 {
            if item[0] as usize != self.facts.len() {
                return Err(Failure::Format);
            }
            self.facts.push(Fact {
                id: item[0],
                at: item[2],
                author: (item[4] != u32::MAX).then_some(item[4]),
                participants: item[5],
                origin: item[11],
                source: item[12],
            });
        }
        Ok(())
    }
    fn deliveries(&mut self, table: &[u32]) -> Check<()> {
        bound(self.notices.len() + table.len() / 5, 4)?;
        for item in table.as_chunks::<5>().0 {
            if item[0] as usize != self.notices.len() || item[1] as usize >= self.facts.len() {
                return Err(Failure::Format);
            }
            self.notices.push(Notice {
                id: item[0],
                fact: item[1],
                resident: item[2],
                perspective: item[3],
                at: item[4],
            });
        }
        Ok(())
    }
}
