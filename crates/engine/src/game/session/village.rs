//! Trusted presenter for a packaged month. Keep the coordinator, its private
//! receipts and the module handle outside the game. Publish only the line
//! returned by [Village::apply](crate::game::session::village::Village::apply)
//! after saving an accepted change. Time is measured in simulated seconds.
//!
//! The current position and loaded area are independent. Neither chooses a
//! traveler. The GPU grants at most one presentation per requested day and
//! resolves the same food ticket as in the autonomous month.

use super::{
    ActionKey, Binding, Capabilities, Device, Fact, Finding, Focus, Itinerary, LocalGpu, Mode,
    PendingWalk, Phase, SocietyError, Viewer, WalkReply,
};
use crate::{
    agenda::AgendaCut,
    bulletins::Window,
    game::WalkOutcome,
    households::{Custody, Day, Response, Ticket},
    repair::{
        self,
        month::{Month, Travel},
    },
};
use protocol::Command;
use visit::{Trip, Visit, verify};

mod agenda;
mod protocol;
#[cfg(test)]
mod tests;
mod visit;

/// Rejected command or failed operation. The previous cut is unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Unknown command, extra fields or noncanonical unsigned decimal.
    Command,
    /// Foreign, stale, mistimed or inconsistent ticket, receipt or cursor.
    Conflict,
    /// A pending physical answer or the end of the month prevents advancement.
    Closed,
    /// Agenda or visibility dispatch failed, including invalid position.
    Device(SocietyError),
    /// The original month could not confirm the requested operation.
    World(repair::Error),
}

impl From<SocietyError> for Error {
    fn from(error: SocietyError) -> Self {
        Self::Device(error)
    }
}

impl From<repair::Error> for Error {
    fn from(error: repair::Error) -> Self {
        Self::World(error)
    }
}

type Result<T> = std::result::Result<T, Error>;
type Output = Result<(String, bool)>;
const BAD: Error = Error::Conflict;
const SITES: [u32; 4] = [0, 1, 2, 42];
const START: ActionKey = ActionKey {
    branch: 1,
    revision: 0,
    id: 1,
};
const HOME: Focus = Focus {
    player: 0,
    active: None,
};

/// One authenticated presentation connection and its complete private month.
#[derive(Clone, Eq, PartialEq)]
pub struct Village {
    branch: u64,
    revision: u64,
    focus: Focus,
    caps: Capabilities,
    month: Month,
    travel: Option<Travel>,
    selections: Vec<AgendaCut>,
    visits: Vec<Visit>,
}

impl std::fmt::Debug for Village {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Village").finish_non_exhaustive()
    }
}

fn binding(key: ActionKey, focus: Focus, mode: Mode) -> Binding {
    Binding {
        key,
        viewer: Viewer::Presenter,
        mode,
        focus,
    }
}

fn device(gpu: &LocalGpu, block: u32) -> Device<'_> {
    Device {
        gpu,
        block,
        sites: &SITES,
    }
}

impl Village {
    /// Authorize a fresh presenter on branch one of the installed formation.
    ///
    /// # Errors
    /// Rejects a later cut, a foreign station or a failed catalog request.
    pub fn open(gpu: &LocalGpu, month: Month, block: u32) -> Result<Self> {
        let station = month.guild().market().schedule().station();
        if !month.days().is_empty() || station.food.place != 42 {
            return Err(BAD);
        }
        let caps = device(gpu, block).catalog(binding(START, HOME, Mode::Engine), false)?;
        Ok(Self::initial(month, caps))
    }

    fn initial(month: Month, caps: Capabilities) -> Self {
        Self {
            branch: START.branch,
            revision: 0,
            focus: HOME,
            caps,
            month,
            travel: None,
            selections: vec![],
            visits: vec![],
        }
    }

    /// Last settled midnight. During a pause this excludes the tentative day.
    #[must_use]
    pub fn month(&self) -> &Month {
        &self.month
    }

    /// Outstanding request, if any. Always answer with its original key.
    #[must_use]
    pub fn pending(&self) -> Option<PendingWalk> {
        self.visits
            .last()
            .filter(|v| v.reply.is_none())
            .map(|v| v.walk)
    }

    /// Branch authorized for new and repeated commands.
    #[must_use]
    pub fn branch(&self) -> u64 {
        self.branch
    }

    fn midnight(&self) -> u64 {
        self.month.guild().market().schedule().clock().now
    }

    fn revision(&self) -> Result<u64> {
        self.revision.checked_add(1).ok_or(BAD)
    }

    fn new_key(&self) -> Result<ActionKey> {
        Ok(ActionKey {
            branch: self.branch,
            revision: self.revision()?,
            id: self.month.days().len() as u64 + 1,
        })
    }

    /// Reissue the outstanding walk and cursor under a new coordinator identity.
    /// Clone before forking. The parent and its response keys remain independent.
    ///
    /// # Errors
    /// Requires a pending request, a strictly greater branch and revision space.
    pub fn fork(&mut self, branch: u64) -> Result<()> {
        let walk = self.pending().ok_or(BAD)?;
        if branch <= self.branch {
            return Err(BAD);
        }
        let key = ActionKey {
            branch,
            revision: self.revision()?,
            ..walk.key()
        };
        self.visits.last_mut().ok_or(BAD)?.reissue(key)?;
        self.revision = key.revision;
        self.branch = branch;
        Ok(())
    }

    /// Apply one ASCII command without its line ending. A true flag requires
    /// durable publication before returning the response. Replays and queries
    /// return false. No error publishes a partial command.
    ///
    /// # Errors
    /// Rejects invalid syntax, unauthorized operations, inconsistent replies
    /// and failures of the original simulation or projection.
    pub fn apply(&mut self, gpu: &LocalGpu, line: &str, block: u32) -> Output {
        let device = device(gpu, block);
        match protocol::parse(line)? {
            Command::Caps => Ok((protocol::caps(&self.caps), false)),
            Command::Status => Ok((self.status(), false)),
            Command::Locate(focus) => self.locate(device, focus),
            Command::Day => self.day(device),
            Command::Wait => self.wait(device),
            Command::Report(reply) => self.report(device, reply),
            Command::Next(key, offset) => Ok((self.visit(key)?.next(offset)?, false)),
        }
    }

    fn visit(&self, key: ActionKey) -> Result<&Visit> {
        if key.branch != self.branch {
            return Err(BAD);
        }
        self.visits.iter().find(|v| v.walk.key() == key).ok_or(BAD)
    }

    fn locate(&mut self, device: Device<'_>, focus: Focus) -> Output {
        if focus == self.focus {
            return Ok((self.status(), false));
        }
        let revision = self.revision()?;
        let b = match self.pending() {
            Some(walk) => binding(walk.key(), focus, Mode::Delegated),
            None => binding(self.new_key()?, focus, Mode::Engine),
        };
        let caps = device.catalog(b, !self.caps.advance)?;
        self.caps = caps;
        self.revision = revision;
        self.focus = focus;
        Ok((self.status(), true))
    }

    fn day(&mut self, device: Device<'_>) -> Output {
        if !self.caps.advance {
            return Err(Error::Closed);
        }
        let month = self.month.advance(device.gpu, device.block)?;
        self.close(device, month)
    }

    fn close(&mut self, device: Device<'_>, month: Month) -> Output {
        let key = self.new_key()?;
        if month.days().len() == 30 {
            self.caps = device.catalog(binding(key, self.focus, Mode::Engine), true)?;
        }
        self.month = month;
        self.revision = key.revision;
        Ok((
            format!("DAY {} {}", self.month.days().len(), self.midnight()),
            true,
        ))
    }

    fn wait(&mut self, device: Device<'_>) -> Output {
        if let Some(walk) = self.pending() {
            return Ok((self.visit(walk.key())?.next(0)?, false));
        }
        if !self.caps.advance {
            return Err(Error::Closed);
        }
        let travel = self.month.reserve(device.gpu, device.block)?;
        let (cut, trip) = agenda::select(device, travel.pending(), self.midnight())?;
        let result = match trip {
            Some(trip) => self.pause(device, travel, trip)?,
            None => self.close(device, finish(device, travel, Response::Arrived)?)?,
        };
        self.selections.push(cut);
        Ok(result)
    }

    fn pause(&mut self, device: Device<'_>, travel: Travel, trip: Trip) -> Output {
        let key = self.new_key()?;
        let b = binding(key, self.focus, Mode::Delegated);
        // The autonomous clock is locked until the presenter answers.
        let caps = device.catalog(b, true)?;
        let notice = trip.project(device, b, Phase::Departure)?;
        let visit = Visit::issue(key, trip, notice)?;
        let line = visit.next(0)?;
        self.visits.push(visit);
        self.travel = Some(travel);
        self.revision = key.revision;
        self.caps = caps;
        Ok((line, true))
    }

    fn report(&mut self, device: Device<'_>, reply: WalkReply) -> Output {
        let visit = self.visit(reply.key)?;
        if let Some(recorded) = visit.reply {
            if recorded != reply {
                return Err(BAD);
            }
            return Ok((visit.next(1)?, false));
        }
        if !self.caps.report || self.pending() != Some(visit.walk) {
            return Err(BAD);
        }
        let (response, phase) = visit.outcome(reply)?;
        let mut completed = visit.clone();
        let travel = self.travel.as_ref().ok_or(BAD)?.clone();
        let month = finish(device, travel, response)?;
        verify(month.days().last().ok_or(BAD)?, visit.trip.ticket, response)?;
        let b = binding(reply.key, self.focus, Mode::Delegated);
        let notice = visit.trip.project(device, b, phase)?;
        completed.record(reply, notice);
        let line = completed.next(1)?;
        let key = self.new_key()?;
        let caps = device.catalog(
            binding(key, self.focus, Mode::Engine),
            month.days().len() == 30,
        )?;
        *self.visits.last_mut().ok_or(BAD)? = completed;
        self.month = month;
        self.revision = key.revision;
        self.caps = caps;
        self.travel = None;
        Ok((line, true))
    }
}

fn finish(device: Device<'_>, travel: Travel, response: Response) -> Result<Month> {
    let gathering = travel.settle(device.gpu, response, device.block)?;
    Ok(gathering.finish(device.gpu, Window::default(), device.block)?)
}
