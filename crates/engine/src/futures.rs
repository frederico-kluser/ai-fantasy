//! Diagnostic histories for the local two-futures experiment.
//!
//! This is a fixed exercise with residents 7 (buyer), 8 (employer) and
//! 9 (merchant). Only the coordinator may see this data. Archive the loan
//! and private conversations together with the census. Authenticate the
//! sources externally before supplying a [Market] or reopening an archive.
use crate::{
    LocalGpu, Refusal,
    resident::Need,
    society::{Program, SocietyError},
};
mod archive;
mod dispatch;
mod settlement;
pub use settlement::Month;
#[cfg(test)]
mod tests;

const WORDS: usize = 25;
const BAD: SocietyError = SocietyError::Reply;
type Result<T> = std::result::Result<T, SocietyError>;

/// Fixed geography and the inputs that vary across trials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Between ten and three hundred people, numbered from zero.
    pub population: u32,
    /// Low Philox key, with high word zero.
    pub seed: u32,
    /// Gather at one service point instead of eight separate queues.
    pub fair: bool,
}

/// Conditions before the first shift on day five.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Policy {
    /// The position is due to close. A witness has an opportunity to speak.
    Scheduled,
    /// Authorize retention with the same payroll and encounter.
    Retain,
    /// Let the device resolve the job and the encounter independently.
    Autonomous,
}

/// The GPU's staffing and encounter decision with its complete draw.
///
/// ```compile_fail
/// fn replace(mut c: hermeneutic_core::futures::Choice) {
///     c.draw[0] ^= 1;
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    recipe: Recipe,
    policy: Policy,
    /// Offer the existing shift to the worker.
    kept: bool,
    /// Give a witness a chance to tell the merchant.
    report: bool,
    /// Four words from the registered decision address.
    draw: [u32; 4],
}

impl Choice {
    pub(crate) fn recipe(self) -> Recipe {
        self.recipe
    }

    /// Confirmed retention of the position.
    #[must_use]
    pub fn kept(self) -> bool {
        self.kept
    }
    /// Registered encounter with the witness.
    #[must_use]
    pub fn report(self) -> bool {
        self.report
    }
    /// Full Philox block for this decision.
    #[must_use]
    pub fn draw(self) -> [u32; 4] {
        self.draw
    }
}

/// Trusted receipts from the credit, speech and private assessment programs.
/// Amounts refer to the same purchase and actor IDs as [Census].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Market {
    /// Decision that preceded the visit.
    pub choice: Choice,
    /// Confirmed wage from the shift receipt.
    pub wage: u32,
    /// Buyer, creditor and employer cash after the deadline.
    pub balances: [u32; 3],
    /// Outstanding principal, also the creditor's right.
    pub debt: u32,
    /// The second request was declined.
    pub refused: bool,
    /// Amount requested on day fifteen.
    pub quote: u32,
    /// Private assessment used by the creditor.
    pub judgment: i32,
    /// Tone of the reply.
    pub tone: u32,
    /// Number of authorized listeners.
    pub listeners: u32,
}

/// Transport order of the independent lanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ascending resident ID.
    Forward,
    /// Descending resident ID. Recorded order stays canonical.
    Reverse,
}

/// One private record from the daily cut at second 322.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day([u32; WORDS]);

impl Day {
    /// Resident ID and day, starting at day one.
    #[must_use]
    pub fn key(self) -> (u32, u32) {
        (self.0[1], self.0[0])
    }
    /// Stall and number of people there, including this resident.
    #[must_use]
    pub fn queue(self) -> (u32, u32) {
        (self.0[2], self.0[3])
    }
    /// Deficit after the private meal decision.
    #[must_use]
    pub fn hunger(self) -> Need {
        Need {
            points: self.0[4],
            remainder: self.0[5],
        }
    }
    /// Household portions on hand, produced and eaten since formation.
    #[must_use]
    pub fn pantry(self) -> [u32; 3] {
        [self.0[6], self.0[7], self.0[8]]
    }
    /// Wait (0), eat (1) or failed attempt (2) and occupied seconds.
    #[must_use]
    pub fn meal(self) -> (u32, u32) {
        (self.0[9], self.0[10])
    }
    /// Anger in basis points.
    #[must_use]
    pub fn anger(self) -> u32 {
        self.0[11]
    }
    /// Cash, outstanding debt and amount receivable.
    #[must_use]
    pub fn accounts(self) -> [u32; 3] {
        [self.0[12], self.0[13], self.0[14]]
    }
    /// Whether the trial job is held by this resident.
    #[must_use]
    pub fn employed(self) -> bool {
        self.0[15] == 1
    }
    /// Receipt of the original report and personal assessment at the request.
    #[must_use]
    pub fn memory(self) -> (bool, i32) {
        (self.0[16] == 1, self.0[17] as i32)
    }
    /// Refusal, principal requested, tone and listener count for the principals.
    #[must_use]
    pub fn negotiation(self) -> (bool, u32, u32, u32) {
        (self.0[18] == 1, self.0[19], self.0[20], self.0[21])
    }
    /// Pending decision second, draw used and first draw at the next address.
    #[must_use]
    pub fn cursor(self) -> (u32, u32, u32) {
        (self.0[22], self.0[23], self.0[24])
    }
}

/// Opaque per-resident histories. No partial batch can replace an earlier cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Census {
    recipe: Recipe,
    through: u32,
    market: Option<Market>,
    rows: Vec<Vec<Day>>,
}

impl Census {
    /// Verify housing, stock and both routes, then run the common first four days.
    ///
    /// # Errors
    /// Rejects unsupported populations, failed geometry or incomplete histories.
    pub fn found(gpu: &LocalGpu, recipe: Recipe, block: u32) -> Result<Self> {
        dispatch::admit(gpu, recipe, block)?;
        let initial = Self {
            recipe,
            through: 0,
            market: None,
            rows: vec![vec![]; recipe.population as usize],
        };
        initial.submit(gpu, 4, Order::Forward, block)
    }

    /// Attached credit and conversation summary at a closed visit.
    #[must_use]
    pub fn market(&self) -> Option<Market> {
        self.market
    }

    /// Return the complete private row recorded at a closed cut.
    #[must_use]
    pub fn day(&self, actor: u32, day: u32) -> Option<Day> {
        self.rows
            .get(actor as usize)?
            .get(day.checked_sub(1)? as usize)
            .copied()
    }

    /// Ask the device about the next shift without modifying the common cut.
    ///
    /// # Errors
    /// Fails outside the common prefix or on an invalid device reply.
    pub fn propose(&self, gpu: &LocalGpu, policy: Policy, block: u32) -> Result<Choice> {
        if self.through != 4 {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        let w = gpu.resolve(
            Program::Futures,
            &[0, self.recipe.seed, policy as u32],
            block,
        )?;
        dispatch::choice(self.recipe, policy, &w)
    }

    /// Bind a single settlement and visit to the common cut. The coordinator
    /// checks the full private transcripts against this same branch.
    ///
    /// # Errors
    /// Rejects a second attachment or a foreign recipe.
    pub fn bind(&self, market: Market) -> Result<Branch<'_>> {
        if self.through != 4 || market.choice.recipe != self.recipe {
            return Err(SocietyError::Refused(Refusal::Conflict));
        }
        Ok(Branch { base: self, market })
    }

    /// Continue from the previous day using the existing receipts.
    ///
    /// # Errors
    /// Rejects backdating, missing receipts or any failed row.
    pub fn advance(&self, gpu: &LocalGpu, until: u32, order: Order, block: u32) -> Result<Self> {
        if self.market.is_none() {
            return Err(SocietyError::Refused(Refusal::Missing));
        }
        self.submit(gpu, until, order, block)
    }
}

/// Unpublished branch with a visit attached to the common prefix.
pub struct Branch<'a> {
    base: &'a Census,
    market: Market,
}

impl Branch<'_> {
    /// Run through the visit or beyond. Keep the original unchanged.
    ///
    /// # Errors
    /// Rejects a cut before the visit or any invalid device or receipt.
    pub fn advance(&self, gpu: &LocalGpu, until: u32, order: Order, block: u32) -> Result<Census> {
        if until < 15 {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        let mut bound = self.base.clone();
        bound.market = Some(self.market);
        bound.submit(gpu, until, order, block)
    }
}
