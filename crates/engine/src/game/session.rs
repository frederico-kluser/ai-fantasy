//! One local attempt with reconnectable, immutable game notices.
//!
//! The trusted coordinator creates and retains [Session](crate::game::session::Session), assigns an unused
//! action key per branch and authenticates [Audience](crate::game::session::Audience). Hand only [Client](crate::game::session::Client) to
//! the game. Reconnecting keeps the same audience and journal. Only the
//! coordinator can continue the private ledger or fork a pending attempt.
use super::{ActionKey, PendingWalk, WalkReply};
use crate::{
    LocalGpu, Refusal,
    delegation::{self, Control, Finding, Origin, Reason},
    society::{Program, SocietyError},
    staging::Viewer,
    world_map::{
        Itinerary,
        authored::{
            AuthoredVillage,
            services::{Delivery, Visit},
        },
    },
};

mod execute;
#[cfg(test)]
mod tests;
pub mod village;
mod wire;
use wire::{Fact, Phase};

type Result<T> = std::result::Result<T, SocietyError>;
const BAD: SocietyError = SocietyError::Reply;
const CONFLICT: SocietyError = SocietyError::Refused(Refusal::Conflict);
const DENIED: SocietyError = SocietyError::Refused(Refusal::Denied);

/// Service code for a visit to the assigned staffed counter.
pub const MEAL: u32 = 1;

/// Player position and displayed area are independent place IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Focus {
    /// Physical presence for subsequent observations only.
    pub player: u32,
    /// Site represented by the game, or no loaded site.
    pub active: Option<u32>,
}

/// One coordinator-approved presentation scope, fixed until disposal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Audience {
    /// A presenter may direct this attempt. A witness only sees local passages.
    pub viewer: Viewer,
    /// Initial physical and visual locations.
    pub focus: Focus,
}

/// One preauthorized purchase. Never allow the game to edit the source.
pub struct Service<'a> {
    /// Unique event identity for this visit.
    pub key: ActionKey,
    /// Already validated map and staffed posts.
    pub village: &'a AuthoredVillage<'a>,
    /// Immutable quiet cut. The shown flag permits representation when active.
    pub visit: Visit<'a>,
}

/// Current catalog for this connection. A failed command leaves it intact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Capabilities {
    /// Public map identifiers in creator order.
    pub places: Vec<u32>,
    /// Whether the game may advance the physical attempt.
    pub advance: bool,
    /// Whether physical reports are accepted, including idempotent replay.
    pub report: bool,
    /// Supported service code for this attempt, if available.
    pub service: Option<u32>,
}

/// Conditional pause on the selected resident's own deadline only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Condition {
    /// Stop on the next deadline for this resident, if any.
    Resident,
    /// Advance up to the horizon or physical boundary.
    Arrival,
}

/// Public physical frontier without the private queue or draw cursor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Frontier {
    /// Simulated second at the pause.
    pub at: u32,
    /// Current revision, independent of the original attempt key.
    pub revision: u64,
    /// First stopping condition reached.
    pub reason: Reason,
}

/// Immutable direction issued at departure, when authorized.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Route {
    /// Expected destination on the imported map.
    pub destination: u32,
    /// Expected time in transit in seconds.
    pub duration: u32,
    /// Estimated arrival, not a claim that the walk succeeded.
    pub deadline: u32,
    /// Directed road identifiers, in order.
    pub edges: Vec<u32>,
}

/// Physical notices, ordered per attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// The resident left a confirmed origin.
    Departure,
    /// The resident reached the counter.
    Arrival,
    /// The attempt could not complete.
    Stopped,
    /// The resident returned home.
    Return,
}

/// Reasons cleared for the presenter. No personal evaluations or account data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    /// Successful collection of an already paid order.
    Collected,
    /// Physical obstruction before the counter.
    Obstacle,
    /// Access denied at the door.
    Door,
    /// No pickup. The underlying private reason is withheld.
    Unavailable,
    /// A purchased portion returned with its buyer.
    Delivered,
}

/// Detached result of one GPU projection. Never a new world input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notice {
    /// Person in the authorized observation.
    pub actor: u32,
    /// Confirmed second.
    pub at: u32,
    /// Last confirmed site for this notice.
    pub place: u32,
    /// Physical stage.
    pub kind: Kind,
    /// Cleared cause, if any.
    pub cause: Option<Cause>,
    /// Issued itinerary, only for a represented departure.
    pub route: Option<Route>,
}

/// Address after one delivered event. Keep the last one across disconnection.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Cursor {
    key: ActionKey,
    viewer: Viewer,
    offset: usize,
}

impl std::fmt::Debug for Cursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cursor")
            .field("offset", &self.offset)
            .finish_non_exhaustive()
    }
}

/// One visible event and its resumption point.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    /// Supply this cursor to request the following visible event.
    pub cursor: Cursor,
    /// The original projection, unaffected by later focus changes.
    pub notice: Notice,
}

#[derive(Clone, Eq, PartialEq)]
struct Journal {
    first: Cursor,
    events: Vec<Message>,
}

impl Journal {
    fn new(key: ActionKey, viewer: Viewer) -> Self {
        Self {
            first: Cursor {
                key,
                viewer,
                offset: 0,
            },
            events: vec![],
        }
    }

    fn push(&mut self, notice: Option<Notice>) {
        if let Some(notice) = notice {
            let cursor = Cursor {
                offset: self.events.len() + 1,
                ..self.first
            };
            self.events.push(Message { cursor, notice });
        }
    }

    fn since(&self, cursor: Option<Cursor>) -> Result<Option<&Message>> {
        let c = cursor.unwrap_or(self.first);
        if c.key != self.first.key || c.viewer != self.first.viewer || c.offset > self.events.len()
        {
            return Err(CONFLICT);
        }
        Ok(self.events.get(c.offset))
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    Engine = 1,
    Delegated = 2,
    Service = 3,
}

#[derive(Clone, Copy)]
struct Binding {
    key: ActionKey,
    viewer: Viewer,
    mode: Mode,
    focus: Focus,
}

#[derive(Clone, Copy)]
struct Device<'a> {
    gpu: &'a LocalGpu,
    block: u32,
    sites: &'a [u32],
}

struct Walk<'a> {
    session: delegation::Session<'a>,
    path: Itinerary,
    actor: u32,
}

enum Attempt<'a> {
    Walk(Box<Walk<'a>>),
    Market(Service<'a>, Option<Box<Delivery>>),
}

/// Trusted owner of one physical action or local service and its public stream.
pub struct Session<'a> {
    device: Device<'a>,
    binding: Binding,
    catalog: Capabilities,
    journal: Journal,
    attempt: Attempt<'a>,
}

/// Game-facing operations. Dropping this borrow does not advance or cancel time.
pub struct Client<'s, 'a>(&'s mut Session<'a>);

impl Client<'_, '_> {
    /// Map sites and actions authorized for this connection.
    #[must_use]
    pub fn capabilities(&self) -> &Capabilities {
        &self.0.catalog
    }

    /// Last accepted player position and represented area.
    #[must_use]
    pub fn focus(&self) -> Focus {
        self.0.binding.focus
    }

    /// Current simulated frontier. While waiting for a physical answer the
    /// arrival second is still open, regardless of elapsed wall time.
    #[must_use]
    pub fn now(&self) -> u64 {
        match &self.0.attempt {
            Attempt::Walk(w) => w.session.frontier().into(),
            Attempt::Market(service, None) => service.visit.clock.now,
            Attempt::Market(_, Some(delivery)) => delivery.ledger.at().into(),
        }
    }

    /// Read one notice after an acknowledged cursor. Start with `None`.
    ///
    /// # Errors
    /// Rejects a cursor from another action, branch or audience.
    pub fn since(&self, cursor: Option<Cursor>) -> Result<Option<&Message>> {
        self.0.journal.since(cursor)
    }

    /// Physical request only for explicitly delegated attempts.
    #[must_use]
    pub fn pending(&self) -> Option<PendingWalk> {
        self.0.walk().and_then(delegation::Session::pending)
    }

    /// Reposition the player or change the displayed site for future facts.
    ///
    /// # Errors
    /// Rejects unknown places, transport failure or a damaged projection.
    pub fn locate(&mut self, focus: Focus) -> Result<()> {
        let binding = Binding {
            focus,
            ..self.0.binding
        };
        let catalog = self.0.device.catalog(binding, self.0.closed())?;
        self.0.binding = binding;
        self.0.catalog = catalog;
        Ok(())
    }

    /// Advance an authorized walk without delegating or changing authority.
    ///
    /// # Errors
    /// Rejects observer-only connections, invalid times and failed submissions.
    pub fn advance(&mut self, until: u32, condition: Condition) -> Result<Frontier> {
        if !self.0.catalog.advance {
            return Err(DENIED);
        }
        self.0.advance(until, condition)
    }

    /// Report a delegated physical outcome. Exact replay returns its first notice.
    ///
    /// # Errors
    /// Rejects a foreign, conflicting, stale or unauthorized report atomically.
    pub fn report(&mut self, reply: WalkReply) -> Result<&Message> {
        self.0.report(reply)
    }

    /// Execute an offered local service once and return its confirmation.
    ///
    /// # Errors
    /// Unsupported codes return [Refusal::Unknown] before any trip is started.
    /// Closed, unavailable or failed purchases leave the source intact.
    pub fn request(&mut self, code: u32) -> Result<&Message> {
        self.0.purchase(code)
    }
}

impl Session<'_> {
    pub(crate) fn messages(&self) -> &[Message] {
        &self.journal.events
    }
}
