//! One index written once, then two generations of the same scratch column.
use super::{
    BYTES, COUNT, END, Error, FACTS, NEXT, ROOT, SCRATCH, inputs, shape, verify, verify_index,
};
use crate::device::probe::{Probe, memory as slot};
use hermeneutic_memory::arena::{Access, Arena, Class, Error as Denied, Handle, Slice};
use hermeneutic_schema::{batch::CANARY, memory::Operation};
use std::num::NonZeroU64;

const SIZE: u64 = (END - SCRATCH) as u64;

enum Phase {
    Index {
        published: Handle,
    },
    First {
        old: Handle,
    },
    Second {
        old: Handle,
        current: Handle,
        offset: u64,
    },
}

pub(in crate::device::metal) struct Lease {
    arena: Arena<5>,
    index: Handle,
    phase: Phase,
    header: [u8; ROOT],
    width: u32,
}

fn claim(map: &mut Arena<5>, bytes: u64) -> Result<Slice, Error> {
    map.reserve(bytes, 8).map_err(|_| Error::Input)
}

fn column(map: &Arena<5>, key: &Handle, op: Access, base: u64) -> Result<u64, Error> {
    map.address(key, op, (0, key.bytes()), base)
        .map_err(|_| Error::Input)
}

fn check_scratch(map: &Arena<5>, handle: &Handle, base: u64, at: u64) -> Result<(), Error> {
    if map.address(handle, Access::Read, (0, SIZE), base) != Ok(at) {
        return Err(Error::Input);
    }
    Ok(())
}

fn record(
    probe: Probe,
    op: Operation,
    address: impl Fn(usize) -> u64,
) -> Result<[u8; ROOT], Error> {
    let words = probe.record(op, address).map_err(|_| Error::Input)?;
    let mut bytes = [0; ROOT];
    bytes.copy_from_slice(words.map(u32::to_le_bytes).as_flattened());
    Ok(bytes)
}

pub(in crate::device::metal) fn prepare(
    frame: &mut [u8],
    base: u64,
    width: u32,
) -> Result<Lease, Error> {
    if frame.len() != BYTES || !base.is_multiple_of(8) {
        return Err(Error::Input);
    }
    let probe = shape(width)?;
    let start = NonZeroU64::new(u64::MAX - 1).ok_or(Error::Input)?;
    let mut arena = Arena::with_generation(Class::Temporary, BYTES as u64, start);
    arena.bind(base).map_err(|_| Error::Input)?;
    let root = claim(&mut arena, ROOT as u64)?;
    if column(&arena, &root.handle(), Access::Read, base)? != base {
        return Err(Error::Input);
    }
    let published = claim(&mut arena, FACTS as u64)?.handle().read_only();
    let index = claim(&mut arena, (COUNT * 4) as u64)?.handle();
    let at = column(&arena, &index.write_only(), Access::Write, base)?;
    let header = record(probe, Operation::Index, |slot| match slot {
        slot::INDEX => at,
        _ => 0,
    })?;
    frame[..ROOT].copy_from_slice(&header);
    inputs(&mut frame[ROOT..], probe);
    Ok(Lease {
        arena,
        index: index.read_only(),
        phase: Phase::Index { published },
        header,
        width,
    })
}

impl Lease {
    fn binding(&self, frame: &[u8], base: u64, block: u32) -> Result<(), Error> {
        self.arena
            .check_base(base)
            .map_err(|_| Error::Verification)?;
        if block != self.width || frame.len() != BYTES || !frame.starts_with(&self.header) {
            return Err(Error::Verification);
        }
        Ok(())
    }

    // Only a completed, fully checked Index may expose the Step addresses.
    pub(in crate::device::metal) fn indexed(
        &mut self,
        frame: &mut [u8],
        base: u64,
        block: u32,
    ) -> Result<(), Error> {
        let Phase::Index { published } = &self.phase else {
            return Err(Error::Verification);
        };
        self.binding(frame, base, block)?;
        let probe = shape(block)?;
        verify_index(&frame[ROOT..], probe)?;
        let source = column(&self.arena, published, Access::Read, base)?;
        let index = column(&self.arena, &self.index, Access::Read, base)?;
        let (header, work) = step(&mut self.arena, base, probe, source, index)?;
        let old = work.handle();
        self.arena.retire(work, 1).map_err(|_| Error::Input)?;
        if self.arena.typed::<u64>(&old, Access::Read, 0, base) != Err(Denied::Waiting) {
            return Err(Error::Verification);
        }
        frame[..ROOT].copy_from_slice(&header);
        self.phase = Phase::First { old };
        self.header = header;
        Ok(())
    }

    fn check(&self, frame: &[u8], base: u64, block: u32) -> Result<(), Error> {
        self.binding(frame, base, block)?;
        column(&self.arena, &self.index, Access::Read, base)?;
        verify(&frame[ROOT..], block)
    }

    fn stale(&self, old: &Handle, base: u64) -> Result<(), Error> {
        let key = old.write_only().read_only();
        if self.arena.address(old, Access::Write, (0, SIZE), base) != Err(Denied::Stale)
            || self.arena.typed::<u64>(&key, Access::Read, 0, base) != Err(Denied::Stale)
        {
            return Err(Error::Verification);
        }
        Ok(())
    }

    // Only command A's outputs are reset. Retain the device-produced index.
    pub(in crate::device::metal) fn reuse(
        &mut self,
        frame: &mut [u8],
        base: u64,
        block: u32,
    ) -> Result<(), Error> {
        let Phase::First { old } = &self.phase else {
            return Err(Error::Verification);
        };
        self.check(frame, base, block)?;
        self.arena.complete(1);
        let work = claim(&mut self.arena, SIZE)?;
        let current = work.handle();
        let offset = work.offset();
        replacement(&self.arena, old, &current, base)?;
        self.stale(old, base)?;
        self.arena
            .retire(work, 2)
            .map_err(|_| Error::Verification)?;
        self.phase = Phase::Second {
            old: old.clone(),
            current,
            offset,
        };
        frame[ROOT + NEXT..ROOT + END].fill(CANARY);
        Ok(())
    }

    // Called only once command B completed. The last generation cannot wrap.
    pub(in crate::device::metal) fn finish(
        mut self,
        frame: &[u8],
        base: u64,
        block: u32,
    ) -> Result<[u64; 4], Error> {
        let Phase::Second {
            old,
            current,
            offset,
        } = &self.phase
        else {
            return Err(Error::Verification);
        };
        self.stale(old, base)?;
        self.check(frame, base, block)?;
        self.arena.complete(2);
        if self.arena.typed::<u64>(current, Access::Read, 0, base) != Err(Denied::Stale)
            || !matches!(self.arena.reserve(SIZE, 8), Err(Denied::Slots))
        {
            return Err(Error::Verification);
        }
        Ok([
            current.slot() as u64,
            *offset,
            old.generation(),
            current.generation(),
        ])
    }
}

fn step(
    map: &mut Arena<5>,
    base: u64,
    probe: Probe,
    published: u64,
    index: u64,
) -> Result<([u8; ROOT], Slice), Error> {
    let next = claim(map, FACTS as u64)?.handle().write_only();
    let next = column(map, &next, Access::Write, base)?;
    let work = claim(map, SIZE)?;
    let at = column(map, &work.handle(), Access::Write, base)?;
    check_scratch(map, &work.handle(), base, at)?;
    let header = record(probe, Operation::Step, |slot| match slot {
        slot::PUBLISHED => published,
        slot::INDEX => index,
        slot::NEXT => next,
        slot::SCRATCH => at,
        _ => 0,
    })?;
    Ok((header, work))
}

fn replacement(map: &Arena<5>, old: &Handle, key: &Handle, base: u64) -> Result<(), Error> {
    let at = column(map, key, Access::Write, base)?;
    check_scratch(map, key, base, at)?;
    if key.slot() != old.slot()
        || key.generation() != u64::MAX
        || at
            != base
                .checked_add((ROOT + SCRATCH) as u64)
                .ok_or(Error::Input)?
        || map.address(key, Access::Read, (u64::MAX, 2), base) != Err(Denied::Overflow)
        || map.typed::<u64>(&key.write_only(), Access::Read, 0, base) != Err(Denied::Permission)
    {
        return Err(Error::Verification);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::{BASE, completed, indexed};
    use super::*;

    fn check_read_only(lease: &Lease) {
        let at = |op| lease.arena.typed::<u32>(&lease.index, op, 256, BASE);
        assert_eq!(at(Access::Read), Ok(BASE + 3976));
        assert_eq!(at(Access::Write), Err(Denied::Permission));
    }

    #[test]
    fn given_a_completed_index_when_each_step_starts_then_only_the_read_handle_remains() {
        let (mut lease, _) = indexed(128);
        check_read_only(&lease);
        lease.reuse(&mut completed(128), BASE, 128).unwrap();
        check_read_only(&lease);
    }
}
