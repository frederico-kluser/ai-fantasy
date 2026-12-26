//! A closed slice contains its private cast, memories and their causes.
//! Reopening submits that immutable campaign to the GPU before any step.
//! A later HCS1 journal keeps this input with the new opening commands.
use super::{wire::Reader, *};

/// A private campaign retained after closing a scene. A fresh scene may
/// use a subset of the cast. The other members remain available later.
#[derive(Clone, PartialEq, Eq)]
pub struct Campaign {
    data: Words,
    members: u8,
}

impl Campaign {
    pub(super) fn read(data: Words) -> Check<Self> {
        let mut r = Reader(&data);
        r.take(3)?;
        let members = session::cast(&mut r)?;
        r.close()?;
        Ok(Self { data, members })
    }
    /// Bit mask of stable IDs, including absent characters.
    #[must_use]
    pub fn members(&self) -> u8 {
        self.members
    }
    /// Index assigned to the next scene by the previous interval.
    #[must_use]
    pub fn next_scene(&self) -> u32 {
        self.data[1]
    }
    /// First free fact ID of the campaign.
    #[must_use]
    pub fn next_fact(&self) -> u32 {
        self.data[2]
    }
    /// Private packed output, including individual memories.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.data
    }
}

/// Initial conditions for another scene of a campaign. All masks use
/// stable IDs. Only participants receive new day states and positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reunion {
    /// Seed of the new scene. The campaign keeps its original cast seed.
    pub seed: u32,
    /// Place, time, weather and player.
    pub venue: Venue,
    /// Participants selected for the opening.
    pub present: u8,
    /// Initial day conditions by stable ID.
    pub days: [Day; 8],
    /// Optional grid coordinates by stable ID.
    pub positions: [Option<[u32; 2]>; 8],
}
const ORIGIN: [u32; 3] = [Rule::Series as u32, 1, 0];
const FIXED: usize = 2 + 8 + 3 * 8;
impl Reunion {
    /// Rested participants, with positions drawn by the device.
    #[must_use]
    pub fn new(seed: u32, venue: Venue, present: u8) -> Self {
        Self {
            seed,
            venue,
            present,
            days: [Day::Rested; 8],
            positions: [None; 8],
        }
    }
    fn recipe(&self, c: &Campaign) -> Check<Words> {
        bound(4 + FIXED + c.data.len(), Mode::Cast.inputs() - 2)?;
        let mut w = vec![c.data[0]];
        w.extend(ORIGIN);
        w.extend([self.seed, u32::from(self.present)]);
        w.extend(self.venue.fields());
        for (day, position) in self.days.into_iter().zip(self.positions) {
            w.push(day as u32);
            w.extend(position.unwrap_or([NONE; 2]))
        }
        w.extend_from_slice(&c.data);
        Ok(w.into())
    }
}

// Word 3 of a generation recipe is always 1. A zero identifies the
// versioned campaign wrapper. Never derive lineage from the new scene seed.
pub(super) fn source(data: &[u32]) -> Check<(Rule, &[u32])> {
    if data.get(3) != Some(&0) {
        return Ok((Rule::Journal, data));
    }
    if data.get(1..4) != Some(ORIGIN.as_slice()) || data.get(FIXED + 4) != data.first() {
        return Err(Failure::Format);
    }
    Ok((Rule::Series, &data[4..]))
}
impl Run<'static> {
    /// Begin the next scene from a confirmed campaign, then execute the
    /// specified commands within the same resident batch.
    ///
    /// # Errors
    /// Returns an error for an oversized cast, campaign or script.
    pub fn recast(campaign: &Campaign, setup: &Reunion, steps: &[Input]) -> Check<Self> {
        Self::prepare(setup.recipe(campaign)?, None, run::commands(steps)?)
    }
}
impl Session {
    pub(super) fn gap(&self, hours: u32, together: &[u8]) -> Check<Call> {
        let n = bound(together.len(), 256)?;
        bound(
            3 + self.state().words().len() + together.len(),
            Mode::Interval.inputs() - 2,
        )?;
        let seed = *self.log.recipe.first().ok_or(Failure::Format)?;
        let mut w = vec![seed];
        w.extend_from_slice(self.state().words());
        w.extend([hours, n]);
        w.extend(together.iter().copied().map(u32::from));
        Ok(Call::new(Rule::Adjourn, &w)?)
    }
}
impl Gpu {
    /// Close a slice on the GPU. Each bit mask names characters together
    /// across the gap. Only completed days age lasting memories.
    ///
    /// # Errors
    /// Fails if the frame or group list exceeds its limits, a character
    /// is unknown, or the supervised dispatch does not confirm its output.
    pub fn adjourn(
        &self,
        source: &Session,
        hours: u32,
        together: &[u8],
        block: u32,
    ) -> Check<Campaign> {
        let response = self.evaluate(&[source.gap(hours, together)?], block)?;
        let out = response.outcome(0).ok_or(Failure::Format)?;
        if out.rule != Rule::Adjourn {
            return Err(Failure::Format);
        }
        if let Some(reason) = out.refusal {
            return Err(Failure::Refused(reason));
        }
        Campaign::read(out.values().collect())
    }
}
