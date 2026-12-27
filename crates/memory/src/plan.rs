//! Buffers, lifetimes and the bytes charged to each phase.

use crate::layout::{Column, Invalid, Layout, layout, up};

/// Role of a buffer in the batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Lookup structure over the published state.
    Index,
    /// Revision that readers may observe.
    Published,
    /// Revision under construction.
    Next,
    /// Intermediate results of one phase.
    Scratch,
    /// Rows retained for a reader.
    Reader,
    /// Commands and copies between host and device.
    Transfer,
}

/// Physical memory behind a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Memory of the graphics adapter.
    Device,
    /// Page-locked RAM, counted inside the resident total.
    Pinned,
    /// Ordinary RAM.
    Pageable,
}

/// First and last phase of a reservation, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Life {
    /// Phase that starts with the reservation.
    pub first: usize,
    /// Phase that ends with the release.
    pub last: usize,
}

impl Life {
    // An inverted range could select no phase and make the buffer free.
    fn of(self, phases: &mut [Cost]) -> Result<&mut [Cost], Invalid> {
        if self.first > self.last {
            return Err(Invalid::Life);
        }
        phases.get_mut(self.first..=self.last).ok_or(Invalid::Life)
    }
}

/// Cardinality as a function of the requested units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    /// Rows present in every batch.
    pub fixed: u64,
    /// Rows added by each unit.
    pub each: u64,
}

impl Rows {
    fn count(self, units: u64) -> Result<u64, Invalid> {
        self.each
            .checked_mul(units)
            .and_then(|rows| rows.checked_add(self.fixed))
            .ok_or(Invalid::Overflow)
    }
}

/// One reservation of the batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buffer {
    /// Stable name used by the report.
    pub name: &'static str,
    /// Role in the batch.
    pub purpose: Purpose,
    /// Memory that backs it.
    pub place: Place,
    /// Number of elements in each column.
    pub rows: Rows,
    /// Fields in storage order.
    pub columns: &'static [Column],
    /// Instances alive at the same time. Zero disables the buffer.
    pub copies: u64,
    /// Phases in which it stays reserved.
    pub life: Life,
}

impl Buffer {
    fn price(self, units: u64, grain: Grain) -> Result<Line, Invalid> {
        let layout = layout(self.columns, self.rows.count(units)?)?;
        let slack = up(layout.bytes, grain.of(self.place))? - layout.bytes;
        Ok(Line {
            buffer: self,
            layout,
            slack,
        })
    }
}

/// Rounding applied to each individual reservation, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grain {
    /// Granularity of the device allocator.
    pub device: u64,
    /// Granularity of host pages.
    pub host: u64,
}

impl Grain {
    fn of(self, place: Place) -> u64 {
        match place {
            Place::Device => self.device,
            Place::Pinned | Place::Pageable => self.host,
        }
    }
}

/// Every reservation that a batch makes for itself, over its ordered phases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Phase names in execution order.
    pub phases: &'static [&'static str],
    /// All the buffers of the batch.
    pub buffers: Vec<Buffer>,
    /// Granularity of the reservations.
    pub grain: Grain,
}

/// Bytes by kind of memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    /// Memory of the graphics adapter.
    pub device: u64,
    /// Page-locked RAM.
    pub pinned: u64,
    /// Ordinary RAM.
    pub pageable: u64,
}

impl Cost {
    /// Resident RAM. Saturation can only make an admission stricter.
    #[must_use]
    pub fn rss(self) -> u64 {
        self.pinned.saturating_add(self.pageable)
    }

    /// Add two charges. Saturation can only make an admission stricter.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            device: self.device.saturating_add(other.device),
            pinned: self.pinned.saturating_add(other.pinned),
            pageable: self.pageable.saturating_add(other.pageable),
        }
    }

    fn charge(&mut self, place: Place, bytes: u64) -> Result<(), Invalid> {
        let total = match place {
            Place::Device => &mut self.device,
            Place::Pinned => &mut self.pinned,
            Place::Pageable => &mut self.pageable,
        };
        *total = total.checked_add(bytes).ok_or(Invalid::Overflow)?;
        Ok(())
    }

    fn largest(self, other: Self) -> Self {
        Self {
            device: self.device.max(other.device),
            pinned: self.pinned.max(other.pinned),
            pageable: self.pageable.max(other.pageable),
        }
    }
}

/// One priced buffer. Sizes refer to a single copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Description that was priced.
    pub buffer: Buffer,
    /// Position of each field.
    pub layout: Layout,
    /// Bytes added by the reservation granularity.
    pub slack: u64,
}

impl Line {
    /// Bytes that one copy takes from the allocator.
    #[must_use]
    pub fn reserved(&self) -> u64 {
        self.layout.bytes + self.slack
    }
}

/// Bytes of a batch by phase and by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    /// Phase names in execution order.
    pub names: &'static [&'static str],
    /// Simultaneous bytes in each phase.
    pub phases: Vec<Cost>,
    /// One entry for each buffer of the plan.
    pub lines: Vec<Line>,
}

impl Price {
    /// Largest simultaneous amount of each kind of memory.
    #[must_use]
    pub fn peak(&self) -> Cost {
        self.phases
            .iter()
            .copied()
            .fold(Cost::default(), Cost::largest)
    }
}

impl Plan {
    /// Convert the requested units into bytes for each field and phase.
    ///
    /// # Errors
    ///
    /// Reject a malformed buffer or any size beyond 64 bits.
    pub fn price(&self, units: u64) -> Result<Price, Invalid> {
        let mut phases = vec![Cost::default(); self.phases.len()];
        let mut lines = Vec::with_capacity(self.buffers.len());
        for buffer in &self.buffers {
            let line = buffer.price(units, self.grain)?;
            let bytes = line
                .reserved()
                .checked_mul(buffer.copies)
                .ok_or(Invalid::Overflow)?;
            for cost in buffer.life.of(&mut phases)? {
                cost.charge(buffer.place, bytes)?;
            }
            lines.push(line);
        }
        Ok(Price {
            names: self.phases,
            phases,
            lines,
        })
    }
}
