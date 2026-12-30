//! Exclusive byte ranges of an admitted device reservation.
//!
//! The driver owns the aligned base and reports completion of the final
//! operation using each range. An arena owns the allocation map, including
//! waiting ranges. Before resolving any address, the driver must bind the
//! actual allocation once with [`Arena::bind`]. Every access checks the
//! base, live handle and interval. Slot identity survives map compaction.

mod access;
pub use access::{Access, Handle};
use std::{
    num::NonZeroU64,
    sync::{Arc, OnceLock},
};

/// Independent kinds of backing storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Published state and candidate revisions.
    Persistent,
    /// Workspace for a phase.
    Temporary,
    /// Commands and transfers.
    Transfer,
}

/// Reason a request left the map unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A slice must contain at least one byte.
    Empty,
    /// Invalid requested alignment or misaligned device access.
    Alignment,
    /// No gap can accommodate the aligned range.
    Full,
    /// A range would fit, but every metadata slot is occupied or retired.
    Slots,
    /// The handle or the supplied device base belongs to a different arena.
    Foreign,
    /// The driver has yet to bind the device allocation.
    Unbound,
    /// A binding already exists for this arena.
    Bound,
    /// This slot no longer has the requested generation or extent.
    Stale,
    /// No new access is allowed while the last operation completes.
    Waiting,
    /// The caller no longer holds the requested right.
    Permission,
    /// Null backing base or a range outside its payload.
    Bounds,
    /// The byte count, displacement or backing extent exceeds 64 bits.
    Overflow,
}

/// Exclusive claim on a range. Only the originating arena can retire it.
/// Dropping it without retirement leaves the range reserved until teardown.
#[derive(Debug)]
#[must_use]
pub struct Slice {
    handle: Handle,
    offset: u64,
}

impl Slice {
    /// Retain a reference for checked access. Only the claim can retire it.
    #[must_use]
    pub fn handle(&self) -> Handle {
        self.handle.clone()
    }

    /// First byte relative to the aligned base of the reservation.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Requested payload in bytes, excluding alignment.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.handle.bytes()
    }
}

/// State of a contiguous range in the diagnostic map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Payload held by a caller.
    Live,
    /// Payload awaiting a specific completion event.
    Waiting(u64),
    /// Alignment space held until its payload is released.
    Padding,
    /// Reusable gap before another occupied range.
    Fragment,
    /// Unoccupied suffix of the arena.
    Free,
}

/// A nonempty interval of the reservation. This description grants no access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// First byte relative to the arena base.
    pub offset: u64,
    /// Size of the interval.
    pub bytes: u64,
    /// Current use of the bytes.
    pub state: State,
}

/// Disjoint byte counts summing to the reserved capacity.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    /// Live and waiting payloads.
    pub useful: u64,
    /// Padding of those payloads.
    pub alignment: u64,
    /// Unoccupied interior gaps available for first-fit reuse.
    pub fragmentation: u64,
    /// Unoccupied suffix.
    pub free: u64,
}

// The high-water generation belongs to the slot, even across compaction.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Available(u64),
    Live(u64),
    Retired,
}

impl Slot {
    fn release(self) -> Self {
        let Self::Live(current) = self else {
            return Self::Retired;
        };
        current
            .checked_add(1)
            .map_or(Self::Retired, Self::Available)
    }
}

// Each occupied block owns [start, end), including its own leading padding.
// The occupied prefix of the block array stays sorted by start.
#[derive(Clone, Copy, Default)]
struct Block {
    slot: usize,
    align: u64,
    start: u64,
    offset: u64,
    end: u64,
    event: Option<u64>,
}

impl Block {
    fn fit(start: u64, limit: u64, bytes: u64, align: u64) -> Option<Self> {
        let offset = start.checked_next_multiple_of(align)?;
        let end = offset.checked_add(bytes)?;
        (end <= limit).then_some(Self {
            slot: 0,
            align,
            start,
            offset,
            end,
            event: None,
        })
    }

    fn regions(self, previous: u64) -> [Region; 3] {
        let state = self.event.map_or(State::Live, State::Waiting);
        [
            Region {
                offset: previous,
                bytes: self.start - previous,
                state: State::Fragment,
            },
            Region {
                offset: self.start,
                bytes: self.offset - self.start,
                state: State::Padding,
            },
            Region {
                offset: self.offset,
                bytes: self.end - self.offset,
                state,
            },
        ]
    }
}

/// Map of a fixed reservation, with up to `N` live or waiting payloads.
///
/// Construct a separate instance for each class after admission. The identity
/// allocation happens only at construction. Reserving, retiring, completing
/// and inspecting slices use fixed storage and never allocate.
pub struct Arena<const N: usize> {
    owner: Arc<()>,
    base: OnceLock<u64>,
    class: Class,
    capacity: u64,
    slots: [Slot; N],
    blocks: [Block; N],
    count: usize,
}

impl<const N: usize> Arena<N> {
    /// Describe an admitted reservation of `capacity` bytes.
    #[must_use]
    pub fn new(class: Class, capacity: u64) -> Self {
        Self::with_generation(class, capacity, NonZeroU64::MIN)
    }

    /// Build a fresh arena with the given initial generation for every slot.
    /// A high initial generation lets qualification exercise exhaustion.
    /// Rebuilding always creates a distinct identity, even at the same base.
    #[must_use]
    pub fn with_generation(class: Class, capacity: u64, initial: NonZeroU64) -> Self {
        Self {
            owner: Arc::new(()),
            base: OnceLock::new(),
            class,
            capacity,
            slots: [Slot::Available(initial.get()); N],
            blocks: [Block::default(); N],
            count: 0,
        }
    }

    /// Kind of backing storage.
    #[must_use]
    pub fn class(&self) -> Class {
        self.class
    }

    /// Total bytes, including every gap.
    #[must_use]
    pub fn capacity(&self) -> u64 {
        self.capacity
    }

    fn first_fit(&self, bytes: u64, align: u64) -> Option<(usize, Block)> {
        let mut start = 0;
        for (i, block) in self.blocks[..self.count].iter().enumerate() {
            if let Some(fit) = Block::fit(start, block.start, bytes, align) {
                return Some((i, fit));
            }
            start = block.end;
        }
        Some((self.count, Block::fit(start, self.capacity, bytes, align)?))
    }

    fn available(&self) -> Result<(usize, u64), Error> {
        self.slots
            .iter()
            .enumerate()
            .find_map(|(number, slot)| match slot {
                Slot::Available(generation) => Some((number, *generation)),
                _ => None,
            })
            .ok_or(Error::Slots)
    }

    /// Claim the first fitting range and lowest available slot. The driver
    /// must ensure that the backing base also satisfies `align`.
    ///
    /// # Errors
    ///
    /// A zero size, invalid alignment, capacity or slot exhaustion leaves
    /// every region unchanged. An overflowing range cannot fit.
    pub fn reserve(&mut self, bytes: u64, align: u64) -> Result<Slice, Error> {
        if bytes == 0 {
            return Err(Error::Empty);
        }
        if !align.is_power_of_two() {
            return Err(Error::Alignment);
        }
        let (index, mut block) = self.first_fit(bytes, align).ok_or(Error::Full)?;
        let (slot, generation) = self.available()?;
        self.slots[slot] = Slot::Live(generation);
        block.slot = slot;
        self.blocks.copy_within(index..self.count, index + 1);
        self.blocks[index] = block;
        self.count += 1;
        Ok(Slice {
            handle: Handle::new(&self.owner, slot, generation, bytes),
            offset: block.offset,
        })
    }

    /// Consume the exclusive claim and wait for its last use to finish.
    /// New accesses fail immediately. Each event identifies a completion
    /// in this arena's own queue.
    ///
    /// # Errors
    ///
    /// A slice belonging to another arena is returned intact.
    pub fn retire(&mut self, slice: Slice, event: u64) -> Result<(), Slice> {
        let Ok(index) = self.live_index(&slice.handle) else {
            return Err(slice);
        };
        self.blocks[index].event = Some(event);
        Ok(())
    }

    /// Release only ranges waiting for `event`. Call after successful
    /// confirmation of the event and its stream. Failure keeps them reserved.
    /// A completed slot at generation `u64::MAX` is retired permanently.
    pub fn complete(&mut self, event: u64) {
        let mut kept = 0;
        for i in 0..self.count {
            let block = self.blocks[i];
            if block.event == Some(event) {
                self.slots[block.slot] = self.slots[block.slot].release();
            } else {
                self.blocks[kept] = block;
                kept += 1;
            }
        }
        self.count = kept;
    }

    /// Describe every byte once, in order, without exposing device addresses.
    pub fn map(&self) -> impl Iterator<Item = Region> {
        let entries = &self.blocks[..self.count];
        let end = entries.last().map_or(0, |b| b.end);
        let tail = Region {
            offset: end,
            bytes: self.capacity - end,
            state: State::Free,
        };
        let mut previous = 0;
        entries
            .iter()
            .flat_map(move |block| {
                let start = std::mem::replace(&mut previous, block.end);
                block.regions(start)
            })
            .chain([tail])
            .filter(|region| region.bytes != 0)
    }

    /// Count occupied bytes, alignment, fragmentation and the remaining tail.
    #[must_use]
    pub fn usage(&self) -> Usage {
        let mut totals = Usage::default();
        for region in self.map() {
            match region.state {
                State::Live | State::Waiting(_) => totals.useful += region.bytes,
                State::Padding => totals.alignment += region.bytes,
                State::Fragment => totals.fragmentation += region.bytes,
                State::Free => totals.free += region.bytes,
            }
        }
        totals
    }
}
