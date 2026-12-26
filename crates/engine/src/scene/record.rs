//! Observations borrow validated slices. Individual event bodies retain the
//! device format so that an unfamiliar field cannot alter replay order.
use super::{
    Check, Failure, Purpose, Words,
    wire::{self, Reader},
};
use std::ops::Range;

/// What the scene did with a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The player owes an action.
    Waiting,
    /// A quiet tick.
    Silence,
    /// A character started to leave.
    Departure,
    /// Action chosen by the player.
    Manual,
    /// Action chosen by the engine.
    Turn,
}
const ROUTES: [Route; 5] = [
    Route::Waiting,
    Route::Silence,
    Route::Departure,
    Route::Manual,
    Route::Turn,
];

/// Event families in publication order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// An act was resolved.
    Act,
    /// A person's state changed.
    Status,
    /// Presentation data for an external consumer.
    Render,
    /// A signal was perceived.
    Signal,
    /// A character left the scene.
    Left,
    /// No character took the floor.
    Silence,
    /// A terminal condition was reached.
    End,
}
const EVENTS: [EventKind; 7] = [
    EventKind::Act,
    EventKind::Status,
    EventKind::Render,
    EventKind::Signal,
    EventKind::Left,
    EventKind::Silence,
    EventKind::End,
];

/// One published event with its type and time removed from the body.
#[derive(Clone, Copy)]
pub struct Event<'a> {
    /// Type assigned by the device.
    pub kind: EventKind,
    /// Absolute tick.
    pub tick: u32,
    /// Kind-specific body in native order.
    pub fields: &'a [u32],
}
pub(super) fn event<'a>(r: &mut Reader<'a>) -> Check<Event<'a>> {
    let mut data = Reader(r.block()?);
    Ok(Event {
        kind: *EVENTS.get(data.count()?).ok_or(Failure::Format)?,
        tick: data.word()?,
        fields: data.0,
    })
}

/// One draw of the recorded random streams, including forced results.
#[derive(Clone, Copy)]
pub struct Draw<'a> {
    /// All twelve fields in native order.
    fields: &'a [u32],
}
impl<'a> Draw<'a> {
    /// Original fields for inspecting the stream and sample.
    #[must_use]
    pub fn fields(self) -> &'a [u32] {
        self.fields
    }
    /// Global sequence before this draw.
    #[must_use]
    pub fn sequence(self) -> u32 {
        self.fields[0]
    }
    /// Logical tick of this draw.
    #[must_use]
    pub fn tick(self) -> u32 {
        self.fields[1]
    }
    /// Reason for drawing.
    #[must_use]
    pub fn purpose(self) -> Option<Purpose> {
        Purpose::from_id(self.fields[4])
    }
    /// Chosen result.
    #[must_use]
    pub fn outcome(self) -> u32 {
        self.fields[9]
    }
    /// A requested outcome replaced the mapped sample.
    #[must_use]
    pub fn forced(self) -> bool {
        self.fields[10] == 1
    }
}
pub(super) fn draws(slice: &[u32]) -> impl ExactSizeIterator<Item = Draw<'_>> {
    slice
        .as_chunks::<12>()
        .0
        .iter()
        .map(|fields| Draw { fields })
}
pub(super) fn read_draws(r: &mut Reader<'_>) -> Check<()> {
    let table = r.table(12)?;
    if draws(table).any(|x| {
        x.purpose().is_none()
            || x.fields[2] >= 8
            || x.fields[3] > 2
            || x.fields[10] > 1
            || x.fields[11] > 1
    }) {
        return Err(Failure::Format);
    }
    Ok(())
}

/// A validated, immutable log entry. Clones share the original bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Step {
    pub(super) input: Words,
    pub(super) body: Words,
    events: usize,
}

impl Step {
    pub(super) fn read(input: Words, data: &[u32]) -> Check<Self> {
        let mut r = Reader(data);
        let head = r.take(5)?;
        if head[2] >= 5 || head[3] > 2 || head[4] > 2 {
            return Err(Failure::Format);
        }
        read_draws(&mut r)?;
        let events = data.len() - r.0.len();
        let count = r.count()?;
        for _ in 0..count {
            event(&mut r)?;
        }
        r.take(2)?;
        r.close()?;
        Ok(Self {
            input,
            body: data.into(),
            events,
        })
    }
    /// Input in native Begin format.
    #[must_use]
    pub fn command(&self) -> &[u32] {
        &self.input
    }
    /// Ticks crossed by this action, excluding the final boundary.
    #[must_use]
    pub fn ticks(&self) -> Range<u32> {
        self.body[0]..self.body[1]
    }
    /// Decision on how to proceed.
    #[must_use]
    pub fn route(&self) -> Route {
        ROUTES[self.body[2] as usize]
    }
    /// Whether the player needs to supply an action.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.body[3] != 0
    }
    /// Whether the scene reached a terminal condition.
    #[must_use]
    pub fn ended(&self) -> bool {
        self.body[4] != 0
    }
    /// Device checksum over the complete active and absent state.
    #[must_use]
    pub fn marker(&self) -> u64 {
        wire::marker(&self.body)
    }
    /// All samples in draw order.
    pub fn draws(&self) -> impl ExactSizeIterator<Item = Draw<'_>> {
        draws(&self.body[6..self.events])
    }
    /// All events in chronological publication order.
    pub fn events(&self) -> impl Iterator<Item = Event<'_>> {
        let n = self.body[self.events];
        let mut r = Reader(&self.body[self.events + 1..]);
        (0..n).map_while(move |_| event(&mut r).ok())
    }
    pub(super) fn size(&self) -> usize {
        2 + self.input.len() + self.body.len()
    }
}
