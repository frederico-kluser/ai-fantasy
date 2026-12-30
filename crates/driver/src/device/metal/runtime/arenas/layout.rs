//! Fixed-page HCVM claims. Only a completed Metal command can release scratch.
use crate::device::{
    metal::Error,
    probe::memory::arena::{CYCLES, snapshot},
};
use hermeneutic_memory::{
    arena::{
        Access,
        Access::{Read, Write},
        Arena, Class, Error as Denial, Handle, Slice,
    },
    probe::PAGE,
};
use std::num::NonZeroU64;

#[cfg(test)]
mod tests;

const LAST: u64 = CYCLES as u64 + 1;
const SCRATCH: (u64, u64) = (776, 8);

struct Page<const N: usize> {
    arena: Arena<N>,
    base: u64,
}

impl<const N: usize> Page<N> {
    fn bind(class: Class, base: u64, first: NonZeroU64) -> Result<Self, Error> {
        if !base.is_multiple_of(256) {
            return Err(Error::Input);
        }
        let arena = Arena::with_generation(class, PAGE, first);
        arena.bind(base).map_err(|_| Error::Input)?;
        Ok(Self { arena, base })
    }

    fn claim(&mut self, offset: u64, bytes: u64, alignment: u64) -> Result<Slice, Error> {
        let slice = self
            .arena
            .reserve(bytes, alignment)
            .map_err(|_| Error::Verification)?;
        self.check(&slice, Write, (offset, bytes))?;
        Ok(slice)
    }

    fn check(
        &self,
        slice: &Slice,
        access: Access,
        (offset, bytes): (u64, u64),
    ) -> Result<(), Error> {
        let expected = self.base.checked_add(offset).ok_or(Error::Input)?;
        let address = self
            .arena
            .address(&slice.handle(), access, (0, bytes), self.base);
        if slice.offset() != offset || slice.bytes() != bytes || address != Ok(expected) {
            return Err(Error::Verification);
        }
        Ok(())
    }

    // The last confirmed Step covers all outstanding uses of the static views.
    fn release<const M: usize>(mut self, views: [Slice; M]) -> Result<(), Error> {
        for view in views {
            self.arena
                .retire(view, LAST)
                .map_err(|_| Error::Verification)?;
        }
        self.arena.complete(LAST);
        if self.arena.usage().free != PAGE {
            return Err(Error::Verification);
        }
        Ok(())
    }
}

pub(super) struct Layout {
    transfer: Page<1>,
    persistent: Page<3>,
    temporary: Page<5>,
    root: Slice,
    published: Slice,
    next: Slice,
    index: Slice,
    guards: [Slice; 4],
    first: Option<Slice>,
    previous: Option<Handle>,
    pending: Option<Handle>,
    completed: u64,
    ledger: [u64; 22],
}

impl Layout {
    /// Bind the transfer, persistent and temporary pages, in that order.
    pub(super) fn new(bases: [u64; 3]) -> Result<Self, Error> {
        let [a, b, c] = bases;
        if a.abs_diff(b) < PAGE || a.abs_diff(c) < PAGE || b.abs_diff(c) < PAGE {
            return Err(Error::Input);
        }
        let mut transfer = Page::bind(Class::Transfer, a, NonZeroU64::MIN)?;
        let mut persistent = Page::bind(Class::Persistent, b, NonZeroU64::MIN)?;
        let start = NonZeroU64::new(u64::MAX - u64::from(CYCLES)).ok_or(Error::Input)?;
        let mut temporary = Page::bind(Class::Temporary, c, start)?;
        let first = temporary.claim(0, 1, 1)?;
        let second = temporary.claim(8, 255, 8)?;
        let third = temporary.claim(512, 257, 256)?;
        let scratch = temporary.claim(SCRATCH.0, SCRATCH.1, 8)?;
        let last = temporary.claim(784, PAGE - 784, 1)?;
        let mut layout = Self {
            root: transfer.claim(0, 112, 8)?,
            published: persistent.claim(0, 24, 8)?,
            next: persistent.claim(24, 24, 8)?,
            index: persistent.claim(48, 4, 4)?,
            guards: [first, second, third, last],
            first: Some(scratch),
            transfer,
            persistent,
            temporary,
            previous: None,
            pending: None,
            completed: 0,
            ledger: [0; 22],
        };
        layout.ledger[..4].copy_from_slice(&snapshot(layout.persistent.arena.usage()));
        layout.ledger[4..8].copy_from_slice(&snapshot(layout.transfer.arena.usage()));
        Ok(layout)
    }

    fn denied(&self, key: &Handle, why: Denial) -> Result<(), Error> {
        let Page { arena, base } = &self.temporary;
        if arena.address(key, Write, (0, 8), *base) != Err(why)
            || arena.address(&key.read_only(), Read, (0, 8), *base) != Err(why)
            || arena.typed::<u64>(key, Read, 0, *base) != Err(why)
        {
            return Err(Error::Verification);
        }
        Ok(())
    }

    fn authorize(&self, scratch: &Slice) -> Result<(), Error> {
        self.transfer.check(&self.root, Read, (0, 112))?;
        self.persistent.check(&self.published, Read, (0, 24))?;
        self.persistent.check(&self.next, Write, (24, 24))?;
        self.persistent.check(&self.index, Read, (48, 4))?;
        self.temporary.check(scratch, Write, SCRATCH)?;
        let key = scratch.handle();
        let Page { arena, base } = &self.temporary;
        let address = base.checked_add(SCRATCH.0).ok_or(Error::Verification)?;
        let other = &self.persistent;
        if arena.typed::<u64>(&key, Read, 0, *base) != Ok(address)
            || other.arena.address(&key, Read, (0, 8), other.base) != Err(Denial::Foreign)
            || arena.address(&key, Write, (0, 8), other.base) != Err(Denial::Foreign)
            || arena.typed::<u64>(&key, Read, 0, other.base) != Err(Denial::Foreign)
            || arena.address(&key, Write, (u64::MAX, 2), *base) != Err(Denial::Overflow)
            || arena.typed::<u64>(&key.write_only().read_only(), Read, 0, *base)
                != Err(Denial::Permission)
        {
            return Err(Error::Verification);
        }
        Ok(())
    }

    fn acquire(&mut self) -> Result<Slice, Error> {
        if let Some(first) = self.first.take() {
            self.ledger[16] = first.handle().slot() as u64;
            self.ledger[17] = first.offset();
            self.ledger[18] = first.handle().generation();
            return Ok(first);
        }
        let old = self.previous.as_ref().ok_or(Error::Verification)?;
        let scratch = self.temporary.claim(SCRATCH.0, SCRATCH.1, 8)?;
        let key = scratch.handle();
        if key.slot() != old.slot() || old.generation().checked_add(1) != Some(key.generation()) {
            return Err(Error::Verification);
        }
        self.denied(old, Denial::Stale)?;
        Ok(scratch)
    }

    /// Grant this generation once. The next submission must wait for completion.
    pub(super) fn begin(&mut self, event: u64) -> Result<(), Error> {
        if self.pending.is_some() || event != self.completed + 1 || event > LAST {
            return Err(Error::Verification);
        }
        let scratch = self.acquire()?;
        self.authorize(&scratch)?;
        let key = scratch.handle();
        let map = &mut self.temporary.arena;
        map.retire(scratch, event)
            .map_err(|_| Error::Verification)?;
        let full = map.usage();
        if !matches!(map.reserve(1, 1), Err(Denial::Full)) || map.usage() != full {
            return Err(Error::Verification);
        }
        self.denied(&key, Denial::Waiting)?;
        self.ledger[8..12].copy_from_slice(&snapshot(full));
        self.pending = Some(key);
        Ok(())
    }

    /// Caller confirms the corresponding command reached completed status.
    pub(super) fn complete(&mut self, event: u64) -> Result<(), Error> {
        let key = self.pending.as_ref().ok_or(Error::Verification)?;
        if event != self.completed + 1 {
            return Err(Error::Verification);
        }
        self.denied(key, Denial::Waiting)?;
        if let Some(old) = &self.previous {
            self.denied(old, Denial::Stale)?;
            self.ledger[20] += 1;
        }
        self.temporary.arena.complete(event);
        self.denied(key, Denial::Stale)?;
        self.previous = self.pending.take();
        self.completed = event;
        Ok(())
    }

    /// Record the final gap and prove that the last slot cannot wrap around.
    pub(super) fn finish(mut self) -> Result<[u64; 22], Error> {
        if self.pending.is_some() || self.completed != LAST {
            return Err(Error::Verification);
        }
        let last = self.previous.as_ref().ok_or(Error::Verification)?;
        self.denied(last, Denial::Stale)?;
        let map = &mut self.temporary.arena;
        if last.generation() != u64::MAX || !matches!(map.reserve(8, 8), Err(Denial::Slots)) {
            return Err(Error::Verification);
        }
        self.ledger[12..16].copy_from_slice(&snapshot(map.usage()));
        self.ledger[19] = last.generation();
        self.ledger[21] = 1;
        self.temporary.release(self.guards)?;
        self.persistent
            .release([self.published, self.next, self.index])?;
        self.transfer.release([self.root])?;
        Ok(self.ledger)
    }
}
