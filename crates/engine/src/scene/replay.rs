//! Replay always submits the original commands to the real device.
//! Only the result of a confirmed launch may be used as a new input.
use super::{session::Log, *};
use std::io::Read;

impl Log {
    pub fn compare(&self, actual: &Session, start: usize) -> Check<()> {
        if actual.log.opening != self.opening || actual.log.recipe != self.recipe {
            return Err(Failure::Diverged { step: 0 });
        }
        for (i, entry) in actual.steps().enumerate().skip(start) {
            if self.steps.get(i) != Some(entry) {
                return Err(Failure::Diverged { step: i + 1 });
            }
        }
        Ok(())
    }
    fn group(&self, begin: usize, end: usize) -> Vec<Words> {
        // Leave room for both full state pages, each with a size field.
        let mut used = 2 * 32769 + 1;
        if begin == 0 {
            used += self.opening.len()
        }
        let mut chosen = Vec::new();
        for step in self.steps[begin..end].iter().take(STEPS as usize) {
            used += step.body.len() + 1;
            if used > Mode::Play.values() && !chosen.is_empty() {
                break;
            }
            chosen.push(step.input.clone())
        }
        chosen
    }
    pub fn next<'a>(&self, base: Option<&'a Session>, end: usize) -> Check<Run<'a>> {
        let start = base.map_or(0, Session::len);
        if end > self.steps.len() || end < start {
            return Err(Failure::Format);
        }
        Run::prepare(self.recipe.clone(), base, self.group(start, end))
    }
    fn replay(&self, gpu: &Gpu, end: usize, block: u32) -> Check<Session> {
        let mut prior = None;
        loop {
            let run = self.next(prior.as_ref(), end)?;
            let current = gpu.scene(run, block)?;
            self.compare(&current, prior.as_ref().map_or(0, Session::len))?;
            if current.len() == end {
                return Ok(current);
            }
            prior = Some(current)
        }
    }
}

impl Gpu {
    /// Check the envelope, reconstruct from the recorded recipe and require
    /// agreement with the opening, every event and draw, every device marker
    /// and the entire final state. See [Session::save].
    ///
    /// # Errors
    /// Any invalid data, refusal, replay divergence or supervisor failure.
    pub fn reopen_scene(&self, from: impl Read, block: u32) -> Check<Session> {
        let expected = archive::read(from)?;
        let n = expected.log.steps.len();
        let actual = expected.log.replay(self, n, block)?;
        if actual.state().words() != &*expected.final_state {
            return Err(Failure::Diverged { step: n });
        }
        Ok(actual)
    }
    /// Reconstruct through an inclusive step number, or through the
    /// opening alone at zero. The source revision keeps its future intact.
    ///
    /// # Errors
    /// Returns an error if the cut is out of range or replay fails.
    pub fn fork_scene(&self, source: &Session, at: usize, block: u32) -> Check<Session> {
        source.log.replay(self, at, block)
    }
    /// Advance a playback cursor through a single saved step, checking
    /// its entire record and keeping both source sessions unchanged.
    ///
    /// # Errors
    /// Rejects a mismatched prefix, end of log, refused or divergent step.
    pub fn replay_step(&self, source: &Session, prior: &Session, block: u32) -> Check<Session> {
        source.log.compare(prior, 0)?;
        let run = source.log.next(Some(prior), prior.len() + 1)?;
        let result = self.scene(run, block)?;
        source.log.compare(&result, prior.len())?;
        Ok(result)
    }
}
