//! Simulated time in whole seconds. The GPU returns the ordered decisions and
//! the remaining agenda. Keep the returned [Tick::clock] to resume a paused trip.
use crate::{Call, Decision, Error, LocalGpu, Refusal, Rule};

#[cfg(test)]
mod tests;

pub(crate) const LIMIT: usize = 16;
const HEADER: usize = 9;
const EVENT_WORDS: usize = 10;
const ROW: usize = EVENT_WORDS + 2;

/// One request for the GPU agenda, with an absolute start and deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// Stable event identity within this agenda.
    pub id: u64,
    /// Resident participating in the event.
    pub actor: u32,
    /// Phase of the due instant.
    pub phase: u32,
    /// Exclusive resource to request, or zero for an independent event.
    pub resource: u32,
    /// Priority to apply when several residents request the same resource.
    pub priority: u32,
    /// First simulated second of this activity.
    pub start: u64,
    /// Simulated second when the event must be resolved.
    pub due: u64,
}

/// A complete in-memory cut of the event clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    /// Last confirmed simulated second.
    pub now: u64,
    /// Key dedicated to this clock’s Philox stream, passed through unchanged.
    pub seed: u64,
    /// Address of the next Philox block.
    pub cursor: u64,
    /// Unresolved events, including activities already in progress.
    pub events: Vec<Event>,
}

/// One final decision published by the GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// Original request.
    pub event: Event,
    /// Whether the request was granted.
    pub granted: bool,
    /// First word of the block consumed for this decision.
    pub draw: u32,
}

/// Confirmed cut, in the order returned by the device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    /// Resumable clock containing only pending events.
    pub clock: Clock,
    /// Decisions made during this advance.
    pub resolved: Vec<Resolution>,
    /// Event IDs in progress at the cut, also present in the pending agenda.
    pub active: Vec<u64>,
    /// Preview of the next Philox block, without consuming it.
    pub next: [u32; 4],
}

/// Failure of one advance. No partial tick is published.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockError {
    /// Unsupported shape, failed supervisor or corrupt reply.
    Transport(Error),
    /// Typed refusal returned by the device.
    Refused(Refusal),
}

impl From<Error> for ClockError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

fn pair(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

impl Event {
    pub(crate) fn words(self) -> [u32; EVENT_WORDS] {
        [
            self.id as u32,
            (self.id >> 32) as u32,
            self.actor,
            self.phase,
            self.resource,
            self.priority,
            self.start as u32,
            (self.start >> 32) as u32,
            self.due as u32,
            (self.due >> 32) as u32,
        ]
    }

    fn read(row: &[u32; ROW]) -> Self {
        Self {
            id: pair(row[0], row[1]),
            actor: row[2],
            phase: row[3],
            resource: row[4],
            priority: row[5],
            start: pair(row[6], row[7]),
            due: pair(row[8], row[9]),
        }
    }
}

// Require the exact framing and a one-to-one echo of the immutable request.
// The order, deadlines, priority and winning events are decided on the GPU.
pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    valid_page(&call.fields[2..], values, LIMIT)
}

pub(crate) fn valid_page(request: &[u32], values: &[u32], limit: usize) -> bool {
    let Some((input, events)) = request.split_first_chunk::<HEADER>() else {
        return false;
    };
    let Some((output, records)) = values.split_first_chunk::<HEADER>() else {
        return false;
    };
    let n = output[8] as usize;
    if n > limit.min(64)
        || input[8] != output[8]
        || input[2..4] != output[..2]
        || events.len() != n * EVENT_WORDS
        || records.len() != n * ROW
    {
        return false;
    }
    same_events(events, records) && cursor_matches(input, output, records)
}

// Each terminal record accounts for one block, even on a lost bid.
fn cursor_matches(input: &[u32; HEADER], output: &[u32; HEADER], records: &[u32]) -> bool {
    let before = pair(input[6], input[7]);
    let after = pair(output[2], output[3]);
    let consumed = records
        .as_chunks::<ROW>()
        .0
        .iter()
        .filter(|r| matches!(r[10], 2 | 3))
        .count();
    before.checked_add(consumed as u64) == Some(after)
}

fn same_events(events: &[u32], records: &[u32]) -> bool {
    let mut seen = 0_u64;
    let events = events.as_chunks::<EVENT_WORDS>().0;
    for row in records.as_chunks::<ROW>().0 {
        let Some(i) = events.iter().position(|e| e == &row[..EVENT_WORDS]) else {
            return false;
        };
        if seen & (1 << i) != 0 || !matches!((row[10], row[11]), (0 | 1, 0) | (2 | 3, _)) {
            return false;
        }
        seen |= 1 << i;
    }
    true
}

impl Clock {
    fn request(&self, until: u64) -> Result<Call, Error> {
        if self.events.len() > LIMIT {
            return Err(Error::Shape);
        }
        Call::new(Rule::Timeline, &self.words(until))
    }

    pub(crate) fn words(&self, until: u64) -> Vec<u32> {
        let mut input = Vec::with_capacity(HEADER + self.events.len() * EVENT_WORDS);
        for value in [self.now, until, self.seed, self.cursor] {
            input.extend([value as u32, (value >> 32) as u32]);
        }
        input.push(self.events.len() as u32);
        input.extend(self.events.iter().flat_map(|event| event.words()));
        input
    }

    // LocalGpu::evaluate has checked the timeline layout before exposing values.
    fn tick(&self, replies: &[Decision]) -> Result<Tick, ClockError> {
        let [reply] = replies else {
            return Err(Error::Reply.into());
        };
        if let Some(reason) = reply.refusal {
            return Err(ClockError::Refused(reason));
        }
        Ok(self.decode_tick(&reply.values)?)
    }

    pub(crate) fn decode_tick(&self, values: &[u32]) -> Result<Tick, Error> {
        let (header, records) = values.split_first_chunk::<HEADER>().ok_or(Error::Reply)?;
        let mut tick = Tick {
            clock: Clock {
                now: pair(header[0], header[1]),
                seed: self.seed,
                cursor: pair(header[2], header[3]),
                events: Vec::new(),
            },
            resolved: Vec::new(),
            active: Vec::new(),
            next: [header[4], header[5], header[6], header[7]],
        };
        for row in records.as_chunks::<ROW>().0 {
            tick.decode_event(row)?;
        }
        Ok(tick)
    }
}

impl Tick {
    fn decode_event(&mut self, row: &[u32; ROW]) -> Result<(), Error> {
        let event = Event::read(row);
        match row[10] {
            0 | 1 => {
                self.clock.events.push(event);
                if row[10] == 1 {
                    self.active.push(event.id);
                }
            }
            2 | 3 => self.resolved.push(Resolution {
                event,
                granted: row[10] == 2,
                draw: row[11],
            }),
            _ => return Err(Error::Reply),
        }
        Ok(())
    }
}

impl LocalGpu {
    /// Advance through the requested second, including events due at the cut.
    /// The input remains unchanged. Resume by passing the returned [Tick::clock].
    /// A larger priority wins within each (due, phase, nonzero resource) group.
    /// Ties go to the lowest actor, then event ID. Resource zero is independent.
    /// Keep competing requests together in one clock. Each resolution consumes
    /// one block of the clock's stream, including a denied request.
    ///
    /// # Errors
    /// Up to 16 events and block widths of 64, 128 or 256 are supported.
    /// [ClockError::Transport] covers invalid geometry and transport failures.
    /// [ClockError::Refused] preserves the device's reason for rejecting a request.
    pub fn advance_clock(&self, clock: &Clock, until: u64, block: u32) -> Result<Tick, ClockError> {
        clock.tick(&self.evaluate(&[clock.request(until)?], block)?)
    }
}
