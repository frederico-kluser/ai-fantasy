//! Only a new adverse belief incurs the original injury. A corrected
//! forecast may change an action without refunding lost trust.
use super::*;
pub(super) struct Opinion {
    trust: i32,
    injured: bool,
    revisions: [[u32; 2]; 36],
    n: usize,
}
impl Opinion {
    pub(super) fn new(trust: i32) -> Self {
        Self {
            trust,
            injured: false,
            revisions: [[0; 2]; 36],
            n: 0,
        }
    }
    fn revise(&mut self, at: u32, version: u32, adverse: u32) -> Check {
        if self.n != 0 && self.revisions[self.n - 1][1] == version {
            return Ok(());
        }
        require(self.n < self.revisions.len(), Fault::Capacity)?;
        self.revisions[self.n] = [at, version];
        self.n += 1;
        if version == adverse && !self.injured {
            self.trust = (self.trust - 1500).max(-10000);
            self.injured = true
        }
        Ok(())
    }
    pub(super) fn consider(
        &mut self,
        c: &mut Call,
        s: &Setting,
        doc: &mut Journal,
        query: (u32, u32),
    ) -> Check<Decision> {
        let (at, attachment) = query;
        while let Some(when) = doc.advance(at)? {
            let (version, _) = doc.review(None, when, s.want)?;
            self.revise(when, version, s.adverse)?
        }
        c.put(at)?;
        let (version, prob) = doc.review(Some(c), at, s.want)?;
        c.emit([self.trust as u32, self.n as u32])?;
        for &pair in &self.revisions[..self.n] {
            c.emit(pair)?
        }
        let gain = s.stake * attachment as i32 / 10000 - s.cost as i32;
        let utility = (prob as i32 * gain + (10000 - prob as i32) * s.loss) / 10000;
        let task = utility > 0;
        c.emit([prob, utility as u32, 0, u32::from(task)])?;
        Ok(Decision {
            version,
            prob,
            trust: self.trust,
            utility,
            task,
        })
    }
}
