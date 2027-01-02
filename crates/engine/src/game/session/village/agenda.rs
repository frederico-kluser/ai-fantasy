//! The agenda awards one presentation slot, never a second sale.
use super::{Device, Error, Itinerary, Result, Trip};
use crate::{
    agenda::{AgendaCut, Bid, Receipt},
    clock::{Clock, Event, Resolution},
    households::{Decision, Pending, Quote},
};

#[cfg(test)]
mod tests;

const BAD: Error = Error::Conflict;
const MEETING: u64 = 14_400;
const PRESENTATION: u64 = 0x4558_4532_5741_4c4b;

struct Queue {
    clock: Clock,
    due: u64,
    bids: Vec<Bid>,
    trips: Vec<Trip>,
}

impl Queue {
    fn read(pending: &Pending, day: u64) -> Result<Self> {
        let mut clock = pending.schedule().clock().clone();
        let due = day.checked_add(MEETING).ok_or(BAD)?;
        if !clock.events.is_empty() || !(day..due).contains(&clock.now) {
            return Err(BAD);
        }
        // Keep the simulation's clock, random key and cursor unchanged.
        clock.seed ^= PRESENTATION;
        let mut queue = Self {
            clock,
            due,
            bids: vec![],
            trips: vec![],
        };
        for q in pending.quotes() {
            if q.decision == Decision::Reserved {
                queue.append(pending, q, day)?;
            }
        }
        Ok(queue)
    }

    fn append(&mut self, pending: &Pending, q: &Quote, day: u64) -> Result<()> {
        let ticket = q.ticket.ok_or(BAD)?;
        let schedule = pending.schedule();
        let station = schedule.station();
        let from = q.resident.place;
        let to = station.food.place;
        let routes = schedule.outbound(from).map_err(|_| BAD)?.to_vec();
        if u64::from(ticket.day) != day
            || ticket.buyer != q.resident.account.id
            || ticket.place != to
            || ticket.price == 0
            || ticket.reserved > ticket.price
        {
            return Err(BAD);
        }
        let departure = self.due.checked_sub(u64::from(ticket.outward)).ok_or(BAD)?;
        if departure < self.clock.now || departure == self.due || self.trips.len() >= 48 {
            return Err(BAD);
        }
        let path = Itinerary {
            from,
            to,
            departure,
            arrival: self.due,
            routes,
        };
        self.bind(Trip { ticket, path }, station.revision);
        Ok(())
    }

    fn bind(&mut self, trip: Trip, revision: u32) {
        let ticket = trip.ticket;
        let id = u64::from(ticket.buyer) + 1;
        self.clock.events.push(Event {
            id,
            actor: ticket.buyer,
            phase: 1,
            resource: trip.path.to,
            priority: ticket.outward,
            start: trip.path.departure,
            due: self.due,
        });
        self.bids.push(Bid {
            id,
            expected: revision,
            current: revision,
            price: ticket.price,
            funds: ticket.reserved,
            stock: 1,
        });
        self.trips.push(trip);
    }

    fn read_cut(&self, cut: &AgendaCut) -> Result<Option<Trip>> {
        let tick = &cut.tick;
        let n = self.trips.len();
        if tick.clock.now != self.due
            || tick.clock.seed != self.clock.seed
            || self.clock.cursor.checked_add(n as u64) != Some(tick.clock.cursor)
            || !tick.clock.events.is_empty()
            || !tick.active.is_empty()
            || tick.resolved.len() != n
            || cut.receipts.len() != n
        {
            return Err(BAD);
        }
        let mut selected = None;
        let mut seen = 0u64;
        for (r, receipt) in tick.resolved.iter().zip(&cut.receipts) {
            let i = self
                .clock
                .events
                .iter()
                .position(|event| *event == r.event)
                .ok_or(BAD)?;
            if seen & (1 << i) != 0 || receipt.id != r.event.id {
                return Err(BAD);
            }
            seen |= 1 << i;
            confirm(r, receipt, &self.trips[i], &mut selected)?;
        }
        Ok(selected)
    }
}

fn confirm(
    r: &Resolution,
    receipt: &Receipt,
    trip: &Trip,
    selected: &mut Option<Trip>,
) -> Result<()> {
    if !r.granted {
        return (receipt.fee == 0 && receipt.retry_at == Some(r.event.due + 1))
            .then_some(())
            .ok_or(BAD);
    }
    let t = trip.ticket;
    if selected.is_some()
        || receipt.retry_at.is_some()
        || receipt.fee != t.price
        || t.price != t.reserved
    {
        return Err(BAD);
    }
    *selected = Some(trip.clone());
    Ok(())
}

pub(super) fn select(
    device: Device<'_>,
    pending: &Pending,
    day: u64,
) -> Result<(AgendaCut, Option<Trip>)> {
    let queue = Queue::read(pending, day)?;
    let cut = device
        .gpu
        .advance_pages(&queue.clock, queue.due, &queue.bids, device.block)?;
    let trip = queue.read_cut(&cut)?;
    Ok((cut, trip))
}
