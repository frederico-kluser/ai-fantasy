//! Three disjoint claims in the same, already admitted 512-byte record.

use crate::arena::{Access, Arena, Class, Slice};

/// Reason the adapter must stop the current trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure {
    /// A particular allocation failed, before any work using that range.
    Reservation {
        /// Header (2), prefixes (3) or output (4). The adapter owns page 1.
        index: u32,
        /// Bytes needed for the entire allocation.
        requested: u64,
        /// Bytes available for this allocation.
        available: u64,
    },
    /// The fresh memory reading no longer allows the full emission.
    Pressure {
        /// Bytes needed for all items.
        requested: u64,
        /// Remaining output budget in bytes.
        available: u64,
    },
    /// Invalid binding, request, phase or retirement. Discard the context.
    State,
}

#[derive(PartialEq, Eq)]
enum Phase {
    Count,
    Emit,
    Stopped,
}

/// Claims in a single attempt. The adapter owns the backing page until
/// completion, including all canaries outside these live ranges.
#[must_use]
pub struct Reservations {
    arena: Arena<3>,
    claims: [Option<Slice>; 3],
    fail: u32,
    phase: Phase,
}

impl Reservations {
    /// Bind the 512-byte record and reserve its header and prefix workspace.
    /// The adapter handles a physical failure before calling this method.
    /// Pass zero for a normal run or the index of one injected failure.
    ///
    /// # Errors
    ///
    /// Reject a bad binding or index. A failed reservation unwinds all earlier
    /// claims before returning, while no device work is in flight.
    pub fn open(base: u64, fail: u32) -> Result<Self, Failure> {
        if !base.is_multiple_of(4) || !matches!(fail, 0 | 2..=4) {
            return Err(Failure::State);
        }
        let arena = Arena::new(Class::Temporary, 512);
        arena.bind(base).map_err(|_| Failure::State)?;
        let mut map = Self {
            arena,
            claims: [None, None, None],
            fail,
            phase: Phase::Count,
        };
        let ready = map
            .claim(2, 96)
            .and_then(|()| map.claim(3, 32))
            .and_then(|()| map.check(base, false));
        if let Err(reason) = ready {
            map.finish()?;
            return Err(reason);
        }
        Ok(map)
    }

    fn claim(&mut self, index: u32, requested: u64) -> Result<(), Failure> {
        if self.fail == index {
            return Err(Failure::Reservation {
                index,
                requested,
                available: 0,
            });
        }
        let slot = (index - 2) as usize;
        let slice = self
            .arena
            .reserve(requested, 4)
            .map_err(|_| Failure::State)?;
        self.claims[slot] = Some(slice);
        Ok(())
    }

    /// After a synchronized, verified COUNT with status zero, claim exactly
    /// the returned number of items against the latest free output bytes.
    ///
    /// # Errors
    ///
    /// A short budget, failed reservation or invalid count stops the attempt.
    /// A second attempt needs a new page and a fresh COUNT.
    pub fn output(&mut self, items: u32, available: u64) -> Result<(), Failure> {
        if self.phase != Phase::Count {
            return Err(Failure::State);
        }
        self.phase = Phase::Stopped;
        if !matches!(items, 63..=65) {
            return Err(Failure::State);
        }
        let requested = u64::from(items) * 4;
        if requested > available {
            return Err(Failure::Pressure {
                requested,
                available,
            });
        }
        self.claim(4, requested)?;
        self.phase = Phase::Emit;
        Ok(())
    }

    fn validate(&self, base: u64, slot: usize, access: Access) -> Result<(), Failure> {
        let slice = self.claims[slot].as_ref().ok_or(Failure::State)?;
        if slice.offset() != [0, 96, 128][slot] {
            return Err(Failure::State);
        }
        self.arena
            .address(&slice.handle(), access, (0, slice.bytes()), base)
            .map(|_| ())
            .map_err(|_| Failure::State)
    }

    /// Check the bound record and the live ranges required for a submission.
    /// COUNT cannot write items. EMIT reads the resident prefixes.
    ///
    /// # Errors
    ///
    /// Reject a different page, invalid range or unexpected phase.
    pub fn check(&self, base: u64, emit: bool) -> Result<(), Failure> {
        self.validate(base, 0, Access::Write)?;
        match (&self.phase, emit) {
            (Phase::Count, false) => self.validate(base, 1, Access::Write),
            (Phase::Emit, true) => {
                self.validate(base, 1, Access::Read)?;
                self.validate(base, 2, Access::Write)
            }
            _ => Err(Failure::State),
        }
    }

    /// Resolve the one word the host may replace between COUNT and EMIT.
    ///
    /// # Errors
    ///
    /// Reject an invalid binding or incomplete output reservation.
    pub fn opcode(&self, base: u64) -> Result<u64, Failure> {
        self.check(base, true)?;
        let header = self.claims[0].as_ref().ok_or(Failure::State)?;
        self.arena
            .typed::<u32>(&header.handle().write_only(), Access::Write, 2, base)
            .map_err(|_| Failure::State)
    }

    /// Retire all acquired claims, including on refusal. Call only after the
    /// last device operation has completed and before freeing the page.
    ///
    /// # Errors
    ///
    /// A failed retirement or inconsistent map requires context teardown.
    pub fn finish(mut self) -> Result<(), Failure> {
        const QUIESCENT: u64 = 1;
        for claim in self.claims.into_iter().rev().flatten() {
            self.arena
                .retire(claim, QUIESCENT)
                .map_err(|_| Failure::State)?;
        }
        self.arena.complete(QUIESCENT);
        if self.arena.usage().free != self.arena.capacity() {
            return Err(Failure::State);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_short_batch_when_reserving_then_charge_only_the_verified_items() {
        let mut map = Reservations::open(16, 0).unwrap();
        assert_eq!(map.arena.usage().useful, 128);
        map.output(63, 256).unwrap();
        assert_eq!(map.arena.usage().useful, 128 + 252);
        assert_eq!(map.arena.usage().free, 132);
        assert_eq!(map.finish(), Ok(()));
    }

    #[test]
    fn given_pressure_when_reserving_then_keep_the_output_range_unclaimed() {
        let mut map = Reservations::open(16, 0).unwrap();
        let before = map.arena.usage();
        assert!(map.output(64, 255).is_err());
        assert_eq!(map.arena.usage(), before);
        assert_eq!(map.finish(), Ok(()));
    }
}
