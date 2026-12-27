//! Compare a price with the ceilings before the first reservation.

use crate::plan::{Cost, Plan, Price};
use crate::{GIB, MIB};

/// Ceilings of the qualification protocol, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Device memory of the whole workload, context included.
    pub device: u64,
    /// Device memory that must stay free for everyone else.
    pub headroom: u64,
    /// Device memory of its own buffers, context excluded.
    pub buffers: u64,
    /// Resident RAM of the process group, page-locked memory included.
    pub rss: u64,
    /// Page-locked RAM.
    pub pinned: u64,
    /// The available RAM must stay strictly above this floor.
    pub ram: u64,
}

impl Limits {
    /// Reference machine, version 1 of the protocol.
    pub const REFERENCE: Self = Self {
        device: 5120 * MIB,
        headroom: 2048 * MIB,
        buffers: 5120 * MIB,
        rss: 4096 * MIB,
        pinned: 256 * MIB,
        ram: 10 * GIB,
    };
    /// Diagnostic probes, until the arenas exist.
    pub const PROBE: Self = Self {
        buffers: 16 * MIB,
        ..Self::REFERENCE
    };
}

/// Charges and free capacity, read immediately before the admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Bytes already charged to the workload, its context included.
    pub used: Cost,
    /// Free bytes on the adapter.
    pub device: u64,
    /// Available RAM.
    pub ram: u64,
}

/// Ceiling that a demand can exceed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// Total device memory of the workload.
    Device,
    /// Free device memory left for everyone else.
    Headroom,
    /// Own device buffers.
    Buffers,
    /// Resident RAM.
    Rss,
    /// Page-locked RAM.
    Pinned,
    /// Available RAM of the machine.
    Ram,
}

impl Limit {
    const ALL: [Self; 6] = [
        Self::Device,
        Self::Headroom,
        Self::Buffers,
        Self::Rss,
        Self::Pinned,
        Self::Ram,
    ];

    /// Bytes still accepted. A reading beyond the ceiling leaves no room.
    fn room(self, limits: Limits, reading: Reading) -> u64 {
        let used = reading.used;
        match self {
            Self::Device => limits.device.saturating_sub(used.device),
            Self::Headroom => reading.device.saturating_sub(limits.headroom),
            Self::Buffers => limits.buffers,
            Self::Rss => limits.rss.saturating_sub(used.rss()),
            Self::Pinned => limits.pinned.saturating_sub(used.pinned),
            // The floor itself is already unsafe. One byte must remain above it.
            Self::Ram => reading.ram.saturating_sub(limits.ram).saturating_sub(1),
        }
    }

    fn needed(self, own: Cost, context: Cost) -> u64 {
        let total = own.plus(context);
        match self {
            Self::Device | Self::Headroom => total.device,
            Self::Buffers => own.device,
            Self::Rss | Self::Ram => total.rss(),
            Self::Pinned => total.pinned,
        }
    }
}

/// One exceeded ceiling, at the phase that asks the most from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// Phase with the largest demand.
    pub phase: &'static str,
    /// Ceiling that refused it.
    pub limit: Limit,
    /// Additional bytes demanded.
    pub needed: u64,
    /// Additional bytes that the ceiling still accepts.
    pub room: u64,
}

impl Refusal {
    /// Bytes to release, or to remove from the request.
    #[must_use]
    pub fn missing(self) -> u64 {
        self.needed.saturating_sub(self.room)
    }
}

/// Everything that a price is compared with. It never changes the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Ceilings in force.
    pub limits: Limits,
    /// Measured cost of a context that the reading does not include yet.
    pub context: Cost,
    /// Current charges and free capacity.
    pub reading: Reading,
}

impl Budget {
    /// Additional peak that the batch may reserve, its context included.
    ///
    /// # Errors
    ///
    /// Return every exceeded ceiling. Nothing may be reserved in that case.
    pub fn admit(&self, price: &Price) -> Result<Cost, Vec<Refusal>> {
        let refused: Vec<_> = Limit::ALL
            .into_iter()
            .filter_map(|limit| self.exceeds(limit, price))
            .collect();
        if refused.is_empty() {
            Ok(price.peak().plus(self.context))
        } else {
            Err(refused)
        }
    }

    // Keep the first phase among equals, so the report has a stable order.
    fn exceeds(&self, limit: Limit, price: &Price) -> Option<Refusal> {
        let mut worst: Option<Refusal> = None;
        let room = limit.room(self.limits, self.reading);
        for (&phase, &own) in price.names.iter().zip(&price.phases) {
            let needed = limit.needed(own, self.context);
            if needed > worst.map_or(room, |w| w.needed) {
                worst = Some(Refusal {
                    phase,
                    limit,
                    needed,
                    room,
                });
            }
        }
        worst
    }

    /// Largest number of units that this budget admits, or none at all.
    /// A plan whose size does not depend on the units returns `u64::MAX`.
    #[must_use]
    pub fn largest(&self, plan: &Plan) -> Option<u64> {
        // Rows, offsets and rounding never shrink as units grow, so the
        // admitted sizes form a prefix. An overflow is simply too large.
        let fits = |units| plan.price(units).is_ok_and(|p| self.admit(&p).is_ok());
        if !fits(0) {
            return None;
        }
        let (mut low, mut high) = (0, u64::MAX);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            if fits(middle) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        Some(low)
    }
}
