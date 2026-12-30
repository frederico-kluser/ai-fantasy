//! HCQ6 owns one page until quiescence, even when the control denies a slice.
use super::{Access, Fault, Kernel, Stage, dispatch::Capacity, ok};
use crate::device::probe::memory::capacity::FRAME;
use hermeneutic_memory::capacity::{Failure, Reservations};

pub(super) struct Queue {
    claims: Reservations,
    phase: Phase,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Phase {
    Seed,
    Count,
    Ready,
    Emit,
    Lost,
}

fn refusal(injection: u32, error: Failure) -> Fault {
    let control = match error {
        Failure::Reservation {
            index,
            requested,
            available: 0,
        } if matches!((index, requested), (2, 96) | (3, 32) | (4, 256)) => index,
        Failure::Pressure {
            requested: 256,
            available: 255,
        } => 5,
        _ => return Fault::at(Stage::Allocate, -1),
    };
    if injection == control {
        Fault::at(Stage::InjectedCapacity, -600 - control as i32)
    } else {
        Fault::at(Stage::Protocol, -1)
    }
}

impl Kernel<'_, '_> {
    pub(super) fn check_queue(&mut self, bytes: usize, access: Access) -> Result<(), i32> {
        let queue = self.capacity.as_mut().ok_or(-1)?;
        if bytes != FRAME {
            return Err(-1);
        }
        let next = match (queue.phase, access) {
            (Phase::Seed, Access::Write) => Phase::Count,
            (Phase::Count | Phase::Emit, Access::Read) => queue.phase,
            _ => return Err(-1),
        };
        queue
            .claims
            .check(self.data.address, next == Phase::Emit)
            .map_err(|_| -1)?;
        // Consume the initial upload authorization once, including on DMA failure.
        queue.phase = next;
        Ok(())
    }

    pub(super) fn finish_capacity(&mut self) -> i32 {
        match self.capacity.take() {
            Some(queue) => queue.claims.finish().map_or(-1, |()| 0),
            None => 0,
        }
    }
}

impl Capacity for Kernel<'_, '_> {
    fn bind_capacity(&mut self) -> Result<(), Fault> {
        let invalid = Fault::at(Stage::Allocate, -1);
        self.data.check(FRAME).map_err(|_| invalid)?;
        let request = self
            .probe()
            .map_err(|_| invalid)?
            .capacity_job()
            .ok_or(invalid)?;
        if self.capacity.is_some() || !self.data.address.is_multiple_of(256) {
            return Err(invalid);
        }
        let failed = match request.injection {
            n @ 2..=4 => n,
            _ => 0,
        };
        let claims = Reservations::open(self.data.address, failed)
            .map_err(|e| refusal(request.injection, e))?;
        self.capacity = Some(Queue {
            claims,
            phase: Phase::Seed,
        });
        Ok(())
    }

    fn reserve_output(&mut self, items: u32) -> Result<(), Fault> {
        let invalid = Fault::at(Stage::Protocol, -1);
        self.check_data(FRAME, Access::Read).map_err(|_| invalid)?;
        let request = self
            .probe()
            .map_err(|_| invalid)?
            .capacity_job()
            .ok_or(invalid)?;
        let queue = self.capacity.as_mut().ok_or(invalid)?;
        if items != request.items || items > request.limit || queue.phase != Phase::Count {
            return Err(invalid);
        }
        if request.injection == 6 {
            // COUNT is quiescent. Only teardown may now use this context.
            queue.phase = Phase::Lost;
            return Err(Fault::at(Stage::InjectedCapacity, -606));
        }
        let available = 4 * u64::from(request.limit) - u64::from(request.injection == 5);
        queue
            .claims
            .output(items, available)
            .map_err(|e| refusal(request.injection, e))?;
        queue.phase = Phase::Ready;
        Ok(())
    }

    fn emit_opcode(&mut self) -> Result<(), i32> {
        self.data.check(FRAME)?;
        let queue = self.capacity.as_mut().ok_or(-1)?;
        if queue.phase != Phase::Ready {
            return Err(-1);
        }
        let destination = queue.claims.opcode(self.data.address).map_err(|_| -1)?;
        queue.phase = Phase::Emit;
        let word = 2u32.to_le_bytes();
        // SAFETY: one initialized word and a checked writable range in the
        // live header. The context fence completes this copy before EMIT.
        ok(unsafe { (self.calls.upload)(destination, word.as_ptr().cast(), word.len()) })
    }
}
