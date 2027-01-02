//! OFC-01. Private continuation for one repairer in one serial workshop.
//!
//! The simulation owner supplies the current [Workshop]
//! and keeps resident, branch and station together on continuation. A lesson
//! comes from the learner's current [Memory].
//! Nothing here is a public skill directory.
//! Only the reviewed Metal worker provides this HCS1 program.
use crate::{
    LocalGpu, Refusal,
    biography::Book,
    parameters::Foundation,
    production::Workshop,
    recall::{CueV1, Memory, MemoryError, Remembered, Topic},
    society::{Program, SocietyError},
};
use std::fmt;

#[cfg(test)]
mod tests;
mod wire;

type Result<T> = std::result::Result<T, SocietyError>;
const BAD: SocietyError = SocietyError::Reply;

/// Work commitment recognized by the learner for a demonstration of repair.
pub const REPAIR: u32 = 22;

/// Private note, estimated proficiency, training totals and last station cut.
/// Clone only together with the corresponding books for controlled replays.
#[derive(Clone, Eq, PartialEq)]
pub struct Practice([u32; 18]);

/// Coordinator's annotation of a witnessed demonstration. The two gesture
/// codes (1..=255) express the resident's interpretation, which can be wrong.
pub struct Lesson<'a> {
    /// Current branch and cut, with the delivered fact.
    pub book: &'a Book,
    /// The learner's own memory at this cut.
    pub memory: &'a Memory,
    /// Resident-local episode, starting at one.
    pub episode: u32,
    /// Ordered gesture codes understood by this learner.
    pub understood: [u32; 2],
}

/// Use of one unit of material at the serial station.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Activity {
    /// Practice the sequence.
    Train = 0,
    /// Perform a repair after successful training.
    Repair = 1,
}

/// Coordinator-confirmed opportunity at the resident's station.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Window {
    /// First second of the proposed activity, inclusive.
    pub from: u32,
    /// Deadline in seconds, exclusive.
    pub until: u32,
    /// First second free from all other commitments.
    pub free_at: u32,
    /// Whether the resident has access to the issued tool for this window.
    pub access: bool,
}

/// Proposed use of the workshop. Inspection never reserves it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Offer {
    /// Practice or delivery.
    pub activity: Activity,
    /// Reserved time and access reported by the coordinator.
    pub window: Window,
}

/// An observed attempt with its feedback, supplied once by the coordinator.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Action {
    /// Positive, increasing resident-local identifier.
    pub id: u32,
    /// Learning feedback from zero to 10,000, independent of gesture order.
    pub feedback: u32,
    /// Activity and available resources.
    pub offer: Offer,
}

/// Procedure currently retained by the resident.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Knowledge {
    /// Has never studied it.
    Unknown,
    /// Has a sequence but no successful practice of it.
    Studied,
    /// Has practiced this sequence correctly.
    Qualified,
}

/// First unmet requirement in the current window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// The activity can start.
    Ready,
    /// No procedure retained.
    NoTheory,
    /// Delivery requires a successful exercise.
    Untrained,
    /// Another activity occupies the worker or station.
    Busy,
    /// Missing issued tool or no access now.
    NoTool,
    /// No free material.
    NoMaterial,
    /// Window ends too soon.
    TooShort,
}

/// Private GPU projection at the proposed starting second.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Review {
    /// Retained knowledge, irrespective of available resources.
    pub knowledge: Knowledge,
    /// Current eligibility.
    pub status: Status,
    /// Estimated dexterity, in points from zero to 10,000.
    pub dexterity: u32,
    /// Potential precision on the same scale, accounting for repair aptitude.
    pub precision: u32,
    /// Required duration in whole seconds.
    pub seconds: u32,
}

/// Private ledger entry. A mistake still consumes the time and material.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Receipt {
    /// Resident-local attempt.
    pub id: u32,
    /// Practice or repair.
    pub activity: Activity,
    /// First free second.
    pub end: u32,
    /// Whether the resident completed the prescribed sequence.
    pub correct: bool,
    /// Dexterity at the start, after inactivity.
    pub before: u32,
    /// Dexterity at completion, after feedback.
    pub after: u32,
    /// Potential precision on entry.
    pub precision: u32,
}

impl fmt::Debug for Practice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Practice").finish_non_exhaustive()
    }
}
impl fmt::Debug for Review {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Review").finish_non_exhaustive()
    }
}
impl fmt::Debug for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Receipt").finish_non_exhaustive()
    }
}

impl Practice {
    /// Enroll once with the starting aptitude and tool issued by CAL-01.
    ///
    /// # Errors
    /// Rejects an absent or mismatched profile and unavailable devices.
    pub fn open(
        gpu: &LocalGpu,
        village: &Foundation<'_>,
        actor: u32,
        book: &Book,
        block: u32,
    ) -> Result<Self> {
        let index = village
            .settlement
            .people
            .iter()
            .position(|p| p.account.id == actor)
            .ok_or(SocietyError::Refused(Refusal::Missing))?;
        let profile = village
            .profiles
            .get(index)
            .filter(|p| p.actor == actor)
            .ok_or(SocietyError::Refused(Refusal::Conflict))?;
        Self::at_station(gpu, profile, village.station, book, block)
    }

    pub(crate) fn at_station(
        gpu: &LocalGpu,
        profile: &crate::parameters::Aptitude,
        station: Workshop,
        book: &Book,
        block: u32,
    ) -> Result<Self> {
        let request = [
            0,
            profile.actor,
            book.evidence(None),
            station.food.place,
            profile.repair,
            u32::from(profile.tool.is_some()),
            wire::now(book)?,
            station.revision,
        ];
        let words = gpu.resolve(Program::Practice, &request, block)?;
        Self::enrolled(request, &words)
    }

    /// Study or correct a sequence from a current direct work recollection.
    /// A different sequence invalidates the earlier certificate.
    ///
    /// # Errors
    /// Rejects missing, forgotten, indirect, foreign or repeated evidence.
    /// A failed submission leaves the previous note intact.
    pub fn study(&mut self, gpu: &LocalGpu, lesson: Lesson<'_>, block: u32) -> Result<()> {
        let request = self.lesson(gpu, &lesson, block)?;
        let words = gpu.resolve(Program::Practice, &request, block)?;
        self.confirm(&request, &words)
    }

    /// Inspect an opportunity without consuming material, changing memory or
    /// moving the reference second for inactivity.
    ///
    /// # Errors
    /// Rejects past windows, stale stations, device and protocol errors.
    pub fn inspect(
        &self,
        gpu: &LocalGpu,
        station: Workshop,
        offer: Offer,
        block: u32,
    ) -> Result<Review> {
        let request = self.request(station, offer, None)?;
        let words = gpu.resolve(Program::Practice, &request, block)?;
        self.read(station, offer, &words)
    }

    /// Post the attempt and station expenditure together.
    ///
    /// # Errors
    /// Also rejects missing requirements and duplicate attempts. Neither book
    /// changes on a refusal, failed submission or malformed receipt.
    pub fn execute(
        &mut self,
        gpu: &LocalGpu,
        station: &mut Workshop,
        action: Action,
        block: u32,
    ) -> Result<Receipt> {
        let request = self.request(*station, action.offer, Some(action))?;
        let words = gpu.resolve(Program::Practice, &request, block)?;
        self.accept(station, action, &words)
    }

    /// Latest qualifying exercise and completion second for this sequence.
    #[must_use]
    pub fn credential(&self) -> Option<(u32, u32)> {
        (self.0[9] != 0).then_some((self.0[9], self.0[10]))
    }

    /// Cumulative counts of exercises and completed repairs, then total
    /// occupied seconds for these two activities only.
    #[must_use]
    pub fn totals(&self) -> (u32, u32, u32) {
        (self.0[14], self.0[15], self.0[17])
    }
}
