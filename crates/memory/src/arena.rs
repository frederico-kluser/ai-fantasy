//! Exclusive byte ranges of an admitted device reservation.
//!
//! The driver owns the aligned base and reports completion of the final
//! operation using each range. An arena owns the allocation map, including
//! waiting ranges. It never constructs a device address or grows its storage.

use std::sync::Arc;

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
    /// Alignment must be a nonzero power of two.
    Alignment,
    /// No gap can accommodate the aligned range.
    Full,
    /// A range would fit, but every metadata slot is occupied.
    Slots,
}

/// Exclusive claim on a range. Only the originating arena can retire it.
/// Dropping it without retirement leaves the range reserved until teardown.
#[derive(Debug)]
#[must_use]
pub struct Slice {
    owner: Arc<()>,
    offset: u64,
    bytes: u64,
}

impl Slice {
    /// First byte relative to the aligned base of the reservation.
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Requested payload in bytes, excluding alignment.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.bytes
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

// Each occupied block owns [start, end), including its own leading padding.
// The occupied prefix of the block array stays sorted by start.
#[derive(Clone, Copy, Default)]
struct Block {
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
    class: Class,
    capacity: u64,
    blocks: [Block; N],
    count: usize,
}

impl<const N: usize> Arena<N> {
    /// Describe an admitted reservation of `capacity` bytes.
    #[must_use]
    pub fn new(class: Class, capacity: u64) -> Self {
        Self {
            owner: Arc::new(()),
            class,
            capacity,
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

    /// Claim the first fitting range in ascending address order. The driver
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
        let (index, block) = self.first_fit(bytes, align).ok_or(Error::Full)?;
        if self.count == N {
            return Err(Error::Slots);
        }
        self.blocks.copy_within(index..self.count, index + 1);
        self.blocks[index] = block;
        self.count += 1;
        Ok(Slice {
            owner: Arc::clone(&self.owner),
            offset: block.offset,
            bytes,
        })
    }

    /// Consume the exclusive claim and wait for its last use to finish.
    /// Each event identifies a completion in this arena's own queue.
    ///
    /// # Errors
    ///
    /// A slice belonging to another arena is returned intact.
    pub fn retire(&mut self, slice: Slice, event: u64) -> Result<(), Slice> {
        if !Arc::ptr_eq(&self.owner, &slice.owner) {
            return Err(slice);
        }
        let entries = &mut self.blocks[..self.count];
        let Some(block) = entries.iter_mut().find(|b| b.offset == slice.offset) else {
            return Err(slice);
        };
        block.event = Some(event);
        Ok(())
    }

    /// Release only ranges waiting for `event`. Call after successful
    /// confirmation of the event and its stream. Failure keeps them reserved.
    pub fn complete(&mut self, event: u64) {
        let mut kept = 0;
        for i in 0..self.count {
            let block = self.blocks[i];
            if block.event != Some(event) {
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
