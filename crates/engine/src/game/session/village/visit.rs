//! Link a physical reply to one private reservation and its projected events.
use super::*;
use crate::game::session::{Cursor, Journal, Notice};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Trip {
    pub(super) ticket: Ticket,
    pub(super) path: Itinerary,
}

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Visit {
    pub(super) walk: PendingWalk,
    pub(super) trip: Trip,
    pub(super) reply: Option<WalkReply>,
    journal: Journal,
}

impl Trip {
    pub(super) fn project(&self, device: Device<'_>, b: Binding, phase: Phase) -> Result<Notice> {
        let fact = Fact {
            path: &self.path,
            actor: self.ticket.buyer,
            phase,
            shown: true,
        };
        device.project(b, fact)?.ok_or(BAD)
    }

    fn walk(&self, key: ActionKey) -> Result<PendingWalk> {
        PendingWalk::new(
            key,
            self.ticket.buyer,
            self.ticket.place,
            self.path.departure,
            u64::from(self.ticket.outward),
        )
        .map_err(|_| BAD)
    }
}

impl Visit {
    pub(super) fn issue(key: ActionKey, trip: Trip, notice: Notice) -> Result<Self> {
        let walk = trip.walk(key)?;
        let mut journal = Journal::new(key, Viewer::Presenter);
        journal.push(Some(notice));
        Ok(Self {
            walk,
            trip,
            journal,
            reply: None,
        })
    }

    pub(super) fn reissue(&mut self, key: ActionKey) -> Result<()> {
        self.walk = self.trip.walk(key)?;
        self.journal.first.key = key;
        for entry in &mut self.journal.events {
            entry.cursor.key = key;
        }
        Ok(())
    }

    pub(super) fn next(&self, offset: usize) -> Result<String> {
        let cursor = Cursor {
            key: self.walk.key(),
            viewer: Viewer::Presenter,
            offset,
        };
        self.journal
            .since(Some(cursor))?
            .map_or_else(|| Ok("END".into()), protocol::render)
    }

    pub(super) fn outcome(&self, reply: WalkReply) -> Result<(Response, Phase)> {
        let outcome = self.walk.correlate(reply).map_err(|_| BAD)?;
        let ticket = self.trip.ticket;
        let (at, response, reason) = match outcome {
            WalkOutcome::Arrived { at } => (at, Response::Arrived, Finding::Collected),
            WalkOutcome::Blocked { at } => (at, Response::Blocked(ticket), Finding::Obstacle),
            WalkOutcome::DoorLocked { .. } => return Err(BAD),
        };
        if at != self.walk.expected_arrival() {
            return Err(BAD);
        }
        Ok((
            response,
            Phase::Outcome(reason, u32::try_from(at).map_err(|_| BAD)?),
        ))
    }

    pub(super) fn record(&mut self, reply: WalkReply, notice: Notice) {
        self.journal.push(Some(notice));
        self.reply = Some(reply);
    }
}

pub(super) fn verify(day: &Day, t: Ticket, response: Response) -> Result<()> {
    if day.start != t.day || day.response != response || t.price == 0 || t.reserved != t.price {
        return Err(BAD);
    }
    let r = day
        .receipts
        .iter()
        .find(|r| r.quote.ticket == Some(t))
        .ok_or(BAD)?;
    let held = match response {
        Response::Arrived => None,
        Response::Blocked(ticket) if ticket == t => Some(Custody {
            day: t.day,
            seller: t.seller,
            price: t.price,
        }),
        _ => return Err(BAD),
    };
    if r.book.actor != t.buyer
        || r.payment != t.price
        || r.book.debt.is_some()
        || r.delivered != held.is_none()
        || r.book.custody != held
    {
        return Err(BAD);
    }
    Ok(())
}
