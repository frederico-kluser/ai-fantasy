//! Two generations of the same Metal scratch column in one shared allocation.
use super::{BYTES, COUNT, END, Error, FACTS, ROOT, SCRATCH, inputs, shape, verify};
use crate::device::probe::{Probe, memory as slot};
use hermeneutic_memory::arena::{Access, Arena, Class, Error as Denied, Handle, Slice};
use hermeneutic_schema::memory::Operation;
use std::num::NonZeroU64;

const SIZE: u64 = (END - SCRATCH) as u64;

pub(in crate::device::metal) struct Lease {
    arena: Arena<5>,
    old: Handle,
    replacement: Option<(Handle, u64)>,
    header: [u8; ROOT],
}

fn claim(map: &mut Arena<5>, bytes: u64) -> Result<Slice, Error> {
    map.reserve(bytes, 8).map_err(|_| Error::Input)
}

fn column(map: &mut Arena<5>, base: u64, size: usize, op: Access) -> Result<u64, Error> {
    let key = claim(map, size as u64)?.handle();
    map.address(&key, op, (0, size as u64), base)
        .map_err(|_| Error::Input)
}

fn check_scratch(map: &Arena<5>, handle: &Handle, base: u64, at: u64) -> Result<(), Error> {
    if map.address(handle, Access::Read, (0, SIZE), base) != Ok(at) {
        return Err(Error::Input);
    }
    Ok(())
}

fn header(map: &mut Arena<5>, base: u64, probe: Probe) -> Result<([u8; ROOT], Slice), Error> {
    if column(map, base, ROOT, Access::Read)? != base {
        return Err(Error::Input);
    }
    let published = column(map, base, FACTS, Access::Read)?;
    let index = column(map, base, COUNT * 4, Access::Read)?;
    let next = column(map, base, FACTS, Access::Write)?;
    let work = claim(map, SIZE)?;
    let at = map
        .address(&work.handle(), Access::Write, (0, SIZE), base)
        .map_err(|_| Error::Input)?;
    check_scratch(map, &work.handle(), base, at)?;
    let record = probe
        .record(Operation::Step, |slot| match slot {
            slot::PUBLISHED => published,
            slot::INDEX => index,
            slot::NEXT => next,
            slot::SCRATCH => at,
            _ => 0,
        })
        .map_err(|_| Error::Input)?;
    let mut bytes = [0; ROOT];
    bytes.copy_from_slice(record.map(u32::to_le_bytes).as_flattened());
    Ok((bytes, work))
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
    let (header, work) = header(&mut arena, base, probe)?;
    let old = work.handle();
    arena.retire(work, 1).map_err(|_| Error::Input)?;
    if arena.typed::<u64>(&old, Access::Read, 0, base) != Err(Denied::Waiting) {
        return Err(Error::Verification);
    }
    frame[..ROOT].copy_from_slice(&header);
    inputs(&mut frame[ROOT..], probe);
    Ok(Lease {
        arena,
        old,
        header,
        replacement: None,
    })
}

impl Lease {
    fn check(&self, frame: &[u8], base: u64, block: u32) -> Result<(), Error> {
        self.arena
            .check_base(base)
            .map_err(|_| Error::Verification)?;
        if !frame.starts_with(&self.header) {
            return Err(Error::Verification);
        }
        verify(&frame[ROOT..], block)
    }

    fn stale(&self, base: u64) -> Result<(), Error> {
        let key = self.old.write_only().read_only();
        if self
            .arena
            .address(&self.old, Access::Write, (0, SIZE), base)
            != Err(Denied::Stale)
            || self.arena.typed::<u64>(&key, Access::Read, 0, base) != Err(Denied::Stale)
        {
            return Err(Error::Verification);
        }
        Ok(())
    }

    // Called only once command A completed. Re-arm sentinels so B must write.
    pub(in crate::device::metal) fn reuse(
        &mut self,
        frame: &mut [u8],
        base: u64,
        block: u32,
    ) -> Result<(), Error> {
        self.check(frame, base, block)?;
        self.arena.complete(1);
        let work = claim(&mut self.arena, SIZE)?;
        let key = work.handle();
        let at = self.arena.address(&key, Access::Write, (0, SIZE), base);
        check_scratch(&self.arena, &key, base, at.map_err(|_| Error::Input)?)?;
        if key.slot() != self.old.slot()
            || key.generation() != u64::MAX
            || at
                != Ok(base
                    .checked_add((ROOT + SCRATCH) as u64)
                    .ok_or(Error::Input)?)
            || self.arena.address(&key, Access::Read, (u64::MAX, 2), base) != Err(Denied::Overflow)
            || self
                .arena
                .typed::<u64>(&key.write_only(), Access::Read, 0, base)
                != Err(Denied::Permission)
        {
            return Err(Error::Verification);
        }
        self.stale(base)?;
        self.replacement = Some((key, work.offset()));
        self.arena
            .retire(work, 2)
            .map_err(|_| Error::Verification)?;
        inputs(&mut frame[ROOT..], shape(block)?);
        Ok(())
    }

    // Called only once command B completed. The last generation cannot wrap.
    pub(in crate::device::metal) fn finish(
        mut self,
        frame: &[u8],
        base: u64,
        block: u32,
    ) -> Result<[u64; 4], Error> {
        self.stale(base)?;
        let (key, offset) = self.replacement.take().ok_or(Error::Verification)?;
        self.check(frame, base, block)?;
        self.arena.complete(2);
        if self.arena.typed::<u64>(&key, Access::Read, 0, base) != Err(Denied::Stale)
            || !matches!(self.arena.reserve(SIZE, 8), Err(Denied::Slots))
        {
            return Err(Error::Verification);
        }
        Ok([
            key.slot() as u64,
            offset,
            self.old.generation(),
            key.generation(),
        ])
    }
}
