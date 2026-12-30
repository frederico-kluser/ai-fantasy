//! An exclusive, checked prefix of one transfer page, live until teardown.
use super::{Buffer, Job, Kernel, dispatch::Publication, ok};
use crate::device::probe::memory::publication::FRAME;
use hermeneutic_memory::{
    arena::{Access, Arena, Class, Slice},
    probe::PAGE,
};

pub(super) struct Root {
    map: Arena<1>,
    claim: Slice,
}

impl Root {
    fn bind(data: &Buffer) -> Result<Self, i32> {
        data.check(FRAME)?;
        if !data.address.is_multiple_of(FRAME as u64) {
            return Err(-1);
        }
        let mut map = Arena::new(Class::Transfer, PAGE);
        let claim = map.reserve(FRAME as u64, FRAME as u64).map_err(|_| -1)?;
        map.bind(data.address).map_err(|_| -1)?;
        Ok(Self { map, claim })
    }

    fn address(&self, base: u64, access: Access, at: u64, len: usize) -> Result<u64, i32> {
        self.map
            .address(&self.claim.handle(), access, (at, len as u64), base)
            .map_err(|_| -1)
    }
}

impl Kernel<'_, '_> {
    pub(super) fn check_data(&mut self, bytes: usize, access: Access) -> Result<(), i32> {
        self.data.check(bytes)?;
        if matches!(self.session.job, Job::Memory(p) if p.capacity_job().is_some()) {
            return self.check_queue(bytes, access);
        }
        if matches!(self.session.job, Job::Memory(p) if p.is_publication()) {
            let root = self.publication.as_ref().ok_or(-1)?;
            let base = self.data.address;
            if bytes != FRAME || root.address(base, access, 0, bytes)? != base {
                return Err(-1);
            }
        }
        Ok(())
    }
}

impl Publication for Kernel<'_, '_> {
    fn bind_publication(&mut self) -> Result<(), i32> {
        if self.publication.is_some() || !self.probe()?.is_publication() {
            return Err(-1);
        }
        self.publication = Some(Root::bind(&self.data)?);
        Ok(())
    }

    fn patch(&mut self, command: [u32; 4]) -> Result<(), i32> {
        if !self.probe()?.is_publication() {
            return Err(-1);
        }
        self.check_data(FRAME, Access::Write)?;
        let root = self.publication.as_ref().ok_or(-1)?;
        let words = command.map(u32::to_le_bytes);
        let (opcode, args) = words.as_flattened().split_at(4);
        for (at, data) in [(8, opcode), (20, args)] {
            let dest = root.address(self.data.address, Access::Write, at, data.len())?;
            // SAFETY: initialized pageable host bytes and a checked writable
            // range of the live root. A context fence precedes the launch.
            ok(unsafe { (self.calls.upload)(dest, data.as_ptr().cast(), data.len()) })?;
        }
        Ok(())
    }
}
