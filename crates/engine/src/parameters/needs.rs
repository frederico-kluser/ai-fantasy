//! A hypothetical authoring probe. No ledger, inventoried item or clock is updated.
use super::*;

/// Activity competing for the single available window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    /// Neither eligible activity fits.
    Wait,
    /// Eat a portion.
    Meal,
    /// Repair the worn tool.
    Repair,
}

/// Hypothesis to test in the preview. Only completed actions give relief.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Outcome {
    /// Decide without completing an activity.
    Observe,
    /// Search for a provider.
    Search,
    /// Pay the agreed price.
    Paid,
    /// Leave the item in custody after a failed pickup.
    Missed,
    /// Actually finish eating.
    Ate,
    /// Actually complete the repair.
    Repaired,
}

/// One independent example for the author. Time is in whole simulated seconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Trial {
    /// Initial food deficit, at most 10,000 points.
    pub hunger: Need,
    /// Initial tool wear on the same scale.
    pub wear: Need,
    /// Elapsed time before choosing, from zero to one day.
    pub elapsed: u32,
    /// Seconds spent using the tool during that interval.
    pub in_use: u32,
    /// Available time for one action, from zero to one hour.
    pub window: u32,
    /// Hypothetical outcome of the selected action.
    pub outcome: Outcome,
}

/// The decision before the requested outcome and deficits following it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preview {
    /// The single activity selected by the device.
    pub choice: Choice,
    /// Seconds required to complete it.
    pub duration: u32,
    /// Remaining food deficit.
    pub hunger: Need,
    /// Remaining tool wear.
    pub wear: Need,
}

fn need(points: u32, remainder: u32) -> Result<Need> {
    if points > 10000 || remainder >= 3600 || (points == 10000 && remainder != 0) {
        return Err(BAD);
    }
    Ok(Need { points, remainder })
}

impl Trial {
    pub(super) fn words(self) -> [u32; 9] {
        [
            3,
            self.hunger.points,
            self.hunger.remainder,
            self.wear.points,
            self.wear.remainder,
            self.elapsed,
            self.in_use,
            self.window,
            self.outcome as u32,
        ]
    }

    pub(super) fn decode(self, reply: &[u32]) -> Result<Preview> {
        let &[tag, duration, h, hr, w, wr] = reply else {
            return Err(BAD);
        };
        if duration > self.window {
            return Err(BAD);
        }
        let choice = match (tag, duration) {
            (0, 0) => Choice::Wait,
            (1, 60) => Choice::Meal,
            (2, 300) => Choice::Repair,
            _ => return Err(BAD),
        };
        Ok(Preview {
            choice,
            duration,
            hunger: need(h, hr)?,
            wear: need(w, wr)?,
        })
    }

    /// Resolve this isolated hypothesis on the active device.
    ///
    /// # Errors
    /// Rejects invalid deficits, intervals, inconsistent completions and failed requests.
    pub fn preview(self, gpu: &LocalGpu, block: u32) -> Result<Preview> {
        let reply = gpu.resolve(Program::Parameters, &self.words(), block)?;
        self.decode(&reply)
    }
}
