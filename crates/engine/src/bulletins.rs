//! One local conversation from an audited day. The trusted coordinator
//! retains the trace. Export only a resident's own [Reading](crate::bulletins::Reading)
//! when a client has permission to inspect that resident.
use crate::{
    LocalGpu,
    households::{Day, Market},
    society::{Program, SocietyError},
};
use std::fmt;

mod input;
mod receipt;
#[cfg(test)]
mod tests;

const HEAD: usize = 40;
const ROW: usize = 14;
const SIZE: usize = HEAD + 100 * ROW;
const DAY: u32 = 86400;
const BAD: Error = Error::Device(SocietyError::Reply);
type Result<T> = std::result::Result<T, Error>;

/// A refused operation never modifies the preceding cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Invalid commercial reference, repair, window or attempt beyond turn three.
    Reference,
    /// Access, device refusal or malformed receipt.
    Device(SocietyError),
}

/// One completed service, supplied by the trusted coordinator together
/// with its assessment. The list must match all current-day service imports.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RepairNotice {
    /// Absolute midnight of the day.
    pub day: u32,
    /// Consecutive delivery number, starting at one.
    pub index: u32,
    /// Tool owner who paid.
    pub customer: u32,
    /// Paid repairer.
    pub provider: u32,
    /// Shared workshop site.
    pub place: u32,
    /// Absolute start of the operation.
    pub start: u32,
    /// Absolute completion before the return.
    pub end: u32,
    /// Actual payment in coins.
    pub price: u32,
    /// Customer's observation in points, up to 10,000.
    pub observed: u32,
    /// Prior expectation in the same units.
    pub expected: u32,
}

/// Opportunity to speak. The meeting, intent, author and listeners are
/// selected on the device, independently of client queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    /// Whether speech is possible at the gathering.
    pub open: bool,
    /// Available seconds in this five-second slot.
    pub seconds: u32,
    /// Maximum intelligible range in metres, from zero to nine.
    pub reach: u32,
    /// Minimum interest in reporting, in points from zero to 10,000.
    pub minimum_interest: u32,
}
impl Default for Window {
    fn default() -> Self {
        Self {
            open: true,
            seconds: 5,
            reach: 6,
            minimum_interest: 3000,
        }
    }
}

/// Kind of knowledge held locally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// Witnessed the event personally.
    Direct,
    /// Incomplete account from another person.
    Heard,
    /// Heard the witness's supplementary explanation.
    Amended,
}

/// A single supported origin, visible to its owner only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    /// Receipt within this conversation.
    pub local: u32,
    /// Kind of testimony.
    pub version: Version,
    /// Absolute time of observation or reception.
    pub at: u32,
    /// Last speaker, absent for a direct observation.
    pub speaker: Option<u32>,
    /// Original observer, even on retransmission.
    pub source: u32,
    /// Merchant or repairer under consideration.
    pub subject: u32,
    /// Down payment in coins or observed service quality in points.
    pub detail: u32,
    /// Full price or prior expectation, only if known.
    pub context: Option<u32>,
    /// Strength of this single observation in points.
    pub weight: u32,
    /// Receipt explicitly superseded by a correction.
    pub replaces: Option<u32>,
}

/// Private willingness to make a subsequent offer. No money is transferred.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Proposal {
    /// Signed assessment against the known subject, zero if uninformed.
    pub effect: i32,
    /// Maximum cash offer for the item, in whole coins.
    pub limit: u32,
}

/// Detached reading with no access to another person's books or private turns.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// No subject, source or price is exposed if the resident learned nothing.
    pub memory: Option<Memory>,
    /// Personal offer using only the evidence known at this cut.
    pub proposal: Proposal,
}

/// Private link for reconciling a conversation with the original delivery.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Origin {
    /// Midnight in absolute seconds.
    pub day: u32,
    /// True for a service, false for a food purchase.
    pub repair: bool,
    /// One-based delivery index for repairs or census position for sales.
    pub index: u32,
    /// Absolute time of delivery.
    pub at: u32,
    /// Workshop and forecourt.
    pub place: u32,
    /// Direct observer.
    pub witness: u32,
    /// Assessed merchant or repairer.
    pub subject: u32,
    /// Actual total charge.
    pub price: u32,
    /// Interest in reporting the event.
    pub interest: u32,
}

/// Physical attendance, available only to the coordinator.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Journey {
    /// Absolute departure from home.
    pub depart: u32,
    /// Absolute arrival at the forecourt.
    pub arrive: u32,
    /// Position in the queue, spaced one metre apart.
    pub seat: u32,
    /// Absolute return home.
    pub back: u32,
}

/// Why a scheduled slot had no speech.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silence {
    /// No eligible source event.
    NoFact,
    /// The speaking opportunity was closed.
    Closed,
    /// Insufficient speaking time.
    Short,
    /// The origin was absent or nobody could relay or correct a report.
    NoSource,
    /// Interest fell short of the threshold.
    Unmotivated,
}

/// Coordinator's record of an attempted turn, including silent intervals.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    /// One for reporting, two for retransmission, three for correction.
    pub stage: u32,
    /// Nominal time of reception, even for an empty slot.
    pub at: u32,
    /// Source of the utterance, if any.
    pub speaker: Option<u32>,
    /// Speaker's own receipt referenced by this utterance.
    pub previous: Option<u32>,
    /// Reason if nobody spoke.
    pub silence: Option<Silence>,
    /// Conditions submitted to the device.
    pub window: Window,
}

/// Physical and causal reception of one utterance, for the coordinator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Not in the queue.
    Absent,
    /// Spoke during this slot.
    Speaking,
    /// Too far away.
    Outside,
    /// Heard an unintelligible fragment.
    Fragment,
    /// Gained a new account or a correction.
    Received,
    /// Already knows this origin.
    Echo,
    /// No matching receipt for this correction.
    Unrelated,
}

/// Immutable private conversation, including all preceding receipts.
#[derive(Clone, PartialEq, Eq)]
pub struct Circuit {
    frames: Vec<Vec<u32>>,
    windows: Vec<Window>,
}

impl fmt::Debug for Circuit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Circuit").finish_non_exhaustive()
    }
}

impl Circuit {
    /// Open a conversation after the market return, before the first meal.
    ///
    /// # Errors
    /// Rejects an unrelated market, invalid day or device failure.
    pub fn market(gpu: &LocalGpu, market: &Market, day: &Day, block: u32) -> Result<Self> {
        Self::open(gpu, input::encode(market, day, None)?, block)
    }

    /// Open a conversation after all workshop trips, before the second meal.
    /// The coordinator attests the observed and expected quality.
    ///
    /// # Errors
    /// Rejects unmatched service imports, an invalid day or device failure.
    pub fn repair(
        gpu: &LocalGpu,
        market: &Market,
        day: &Day,
        notices: &[RepairNotice],
        block: u32,
    ) -> Result<Self> {
        Self::open(gpu, input::encode(market, day, Some(notices))?, block)
    }

    fn open(gpu: &LocalGpu, request: Vec<u32>, block: u32) -> Result<Self> {
        let reply = gpu
            .resolve(Program::Bulletins, &request, block)
            .map_err(Error::Device)?;
        receipt::open(&request, reply)
    }

    /// Attempt the next slot without modifying the common prefix.
    ///
    /// # Errors
    /// Rejects impossible windows, a fourth turn and malformed device replies.
    pub fn step(&self, gpu: &LocalGpu, window: Window, block: u32) -> Result<Self> {
        let request = self.request(window)?;
        let reply = gpu
            .resolve(Program::Bulletins, &request, block)
            .map_err(Error::Device)?;
        receipt::advance(self, window, reply)
    }

    fn request(&self, w: Window) -> Result<Vec<u32>> {
        if self.windows.len() >= 3 || w.seconds > 5 || w.reach > 9 || w.minimum_interest > 10000 {
            return Err(Error::Reference);
        }
        let mut page = self.current().to_vec();
        page[32..36].copy_from_slice(&[w.open.into(), w.seconds, w.reach, w.minimum_interest]);
        Ok(page)
    }
    fn current(&self) -> &[u32] {
        &self.frames[self.windows.len()]
    }
}

fn rows(page: &[u32]) -> impl Iterator<Item = &[u32]> {
    page[HEAD..]
        .as_chunks::<ROW>()
        .0
        .iter()
        .map(|r| r.as_slice())
}
fn actor(page: &[u32], position: u32) -> Option<u32> {
    position
        .checked_sub(1)
        .map(|n| page[HEAD + n as usize * ROW])
}
impl Circuit {
    /// Read a resident's own latest assessment. Unknown IDs return no reading.
    #[must_use]
    pub fn read(&self, actor: u32) -> Option<Reading> {
        self.read_at(actor, self.windows.len() as u32)
    }
    /// Read the cut after zero to three attempted turns, if already reached.
    #[must_use]
    pub fn read_at(&self, id: u32, stage: u32) -> Option<Reading> {
        let page = self.frames.get(stage as usize)?;
        let r = rows(page).find(|r| r[0] == id)?;
        let version = match r[5] {
            1 => Some(Version::Direct),
            2 => Some(Version::Heard),
            3 => Some(Version::Amended),
            _ => None,
        };
        let memory = version.and_then(|version| {
            Some(Memory {
                local: r[6],
                version,
                at: r[7],
                speaker: actor(page, r[8]),
                source: actor(page, page[6])?,
                subject: actor(page, page[7])?,
                detail: page[10],
                context: (version != Version::Heard).then_some(page[11]),
                weight: r[9],
                replaces: (r[13] != 0).then_some(r[13]),
            })
        });
        Some(Reading {
            memory,
            proposal: Proposal {
                effect: r[10] as i32,
                limit: r[11],
            },
        })
    }
    /// Private source reference for the coordinator.
    #[must_use]
    pub fn origin(&self) -> Option<Origin> {
        let p = self.current();
        Some(Origin {
            day: p[2],
            repair: p[1] != 0,
            index: p[12],
            at: p[8],
            place: p[3],
            witness: actor(p, p[6])?,
            subject: actor(p, p[7])?,
            price: p[9],
            interest: p[13],
        })
    }
    /// Attendance in this conversation. Absentees have no journey.
    #[must_use]
    pub fn journey(&self, id: u32) -> Option<Journey> {
        let p = self.current();
        let r = rows(p).find(|r| r[0] == id && r[1] != 0)?;
        Some(Journey {
            depart: r[2],
            arrive: p[14],
            seat: r[1],
            back: r[3],
        })
    }
    /// Attempt at a one-based stage, including silence.
    #[must_use]
    pub fn turn(&self, stage: u32) -> Option<Turn> {
        let index = stage.checked_sub(1)? as usize;
        let window = *self.windows.get(index)?;
        let p = &self.frames[index + 1];
        let silence = match p[18] {
            1 => Some(Silence::NoFact),
            2 => Some(Silence::Closed),
            3 => Some(Silence::Short),
            4 => Some(Silence::NoSource),
            5 => Some(Silence::Unmotivated),
            _ => None,
        };
        Some(Turn {
            stage,
            at: p[17],
            speaker: actor(p, p[16]),
            previous: (p[19] != 0).then_some(p[19]),
            silence,
            window,
        })
    }
    /// Acoustic result for this person. Unattempted or silent slots have none.
    #[must_use]
    pub fn channel(&self, id: u32, stage: u32) -> Option<Channel> {
        self.turn(stage)?.speaker?;
        let r = rows(&self.frames[stage as usize]).find(|r| r[0] == id)?;
        Some(match r[12] {
            0 => Channel::Absent,
            1 => Channel::Speaking,
            2 => Channel::Outside,
            3 => Channel::Fragment,
            4 => Channel::Received,
            5 => Channel::Echo,
            _ => Channel::Unrelated,
        })
    }
}
