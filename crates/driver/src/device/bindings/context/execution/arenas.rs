//! Only page bases enter the owning slots. A view is bounded again at the
//! driver boundary, and is never installed in a slot or given to free.

use super::{
    Buffer, Engine, Job, Kernel,
    dispatch::{ArenaLayout, Pages},
    ok,
};
use hermeneutic_memory::{
    arena::{
        Access::{self, Read, Write},
        Arena, Error, Handle, Slice,
    },
    probe::{INDEX, NEXT, PAGE, PUBLISHED, SCRATCH},
};
use hermeneutic_schema::{batch::CANARY, memory::Operation};

impl Buffer {
    // The final transfer covers the owning reservation, including its
    // gaps. Only the admitted page of this map can supply those bytes.
    pub(super) fn page_base<const N: usize>(&self, arena: &Arena<N>) -> Result<u64, i32> {
        self.check(PAGE as usize)?;
        if arena.capacity() != PAGE || !self.address.is_multiple_of(256) {
            return Err(-1);
        }
        arena.check_base(self.address).map_err(|_| -1)?;
        Ok(self.address)
    }

    pub(super) fn column<const N: usize>(
        &self,
        arena: &Arena<N>,
        key: &Handle,
        access: Access,
        (bytes, alignment): (usize, u64),
    ) -> Result<u64, i32> {
        if key.bytes() != bytes as u64 || !alignment.is_power_of_two() {
            return Err(-1);
        }
        let address = self.view(arena, key, access)?;
        address
            .is_multiple_of(alignment)
            .then_some(address)
            .ok_or(-1)
    }

    pub(super) fn view<const N: usize>(
        &self,
        arena: &Arena<N>,
        key: &Handle,
        access: Access,
    ) -> Result<u64, i32> {
        let base = self.page_base(arena)?;
        arena
            .address(key, access, (0, key.bytes()), base)
            .map_err(|_| -1)
    }
}

impl Kernel<'_, '_> {
    fn page<const N: usize>(&mut self, slot: usize, arena: &Arena<N>) -> Result<(), i32> {
        if self.slots[slot].address != 0 {
            return Err(-1);
        }
        let len = PAGE as usize;
        self.slots[slot] = self.obtain(len)?;
        let page = &self.slots[slot];
        page.check(len)?;
        arena.bind(page.address).map_err(|_| -1)?;
        let base = page.page_base(arena)?;
        // SAFETY: whole initialized allocation handle, owned here until
        // release. Synchronize before launching work on another stream.
        ok(unsafe { (self.calls.fill)(base, CANARY, len) })
    }

    // The transfer allocation is a page, but the public buffer exposes
    // exactly the root prefix, which must also start at the page base.
    fn root(&self, layout: &ArenaLayout, access: Access) -> Result<(), i32> {
        self.data.check(layout.root.bytes() as usize)?;
        let key = layout.root.handle();
        let base = self.data.address;
        let map = &layout.transfer;
        if map.capacity() != PAGE
            || !base.is_multiple_of(256)
            || map.address(&key, access, (0, key.bytes()), base) != Ok(base)
        {
            return Err(-1);
        }
        Ok(())
    }

    // Fixed one-row record. Rechecking the same slots for a fresh generation
    // must not reprice the layout or allocate a new command in the hot loop.
    fn columns(
        &self,
        layout: &ArenaLayout,
        scratch: Option<&Handle>,
    ) -> Result<[u64; super::SLOTS], i32> {
        self.root(layout, Read)?;
        let page = &self.slots[PUBLISHED];
        let map = &layout.persistent;
        let mut addresses = [0; super::SLOTS];
        let access = if scratch.is_some() { Read } else { Write };
        addresses[INDEX] = page.column(map, &layout.index.handle(), access, (4, 4))?;
        if let Some(key) = scratch {
            addresses[PUBLISHED] = page.column(map, &layout.published.handle(), Read, (24, 8))?;
            addresses[NEXT] = page.column(map, &layout.next.handle(), Write, (24, 8))?;
            let workspace = &self.slots[SCRATCH];
            let address = workspace.column(&layout.temporary, key, Write, (8, 8))?;
            if address.checked_sub(workspace.address) != Some(776)
                || layout
                    .temporary
                    .typed::<u64>(key, Read, 0, workspace.address)
                    != Ok(address)
            {
                return Err(-1);
            }
            addresses[SCRATCH] = address;
        }
        Ok(addresses)
    }
}

impl Pages for Kernel<'_, '_> {
    fn initial(&mut self, layout: &ArenaLayout, input: &[u8]) -> Result<(), i32> {
        let address = self.slots[PUBLISHED].column(
            &layout.persistent,
            &layout.published.handle(),
            Write,
            (input.len(), 8),
        )?;
        // SAFETY: checked destination, initialized source of equal length.
        // Default stream fenced before the first operation.
        ok(unsafe { (self.calls.upload)(address, input.as_ptr().cast(), input.len()) })
    }

    fn bind_transfer(&self, layout: &ArenaLayout) -> Result<(), i32> {
        if !matches!(self.session.job, Job::Memory(p) if p.is_arena()) {
            return Err(-1);
        }
        layout.transfer.bind(self.data.address).map_err(|_| -1)?;
        self.root(layout, Write)
    }

    fn persistent(&mut self, layout: &ArenaLayout) -> Result<(), i32> {
        self.page(PUBLISHED, &layout.persistent)
    }

    fn temporary(&mut self, layout: &ArenaLayout) -> Result<(), i32> {
        self.page(SCRATCH, &layout.temporary)?;
        for (slice, value) in layout.guards.iter().zip([0x11, 0x22, 0x33, 0x44]) {
            let dst = self.slots[SCRATCH].view(&layout.temporary, &slice.handle(), Write)?;
            // SAFETY: exclusive checked subrange, following the page fill in
            // the same stream. Fenced before reading or retiring any views.
            ok(unsafe { (self.calls.fill)(dst, value, slice.bytes() as usize) })?;
        }
        Ok(())
    }

    fn prepare(&mut self, layout: &ArenaLayout, scratch: Option<&Slice>) -> Result<(), i32> {
        let Job::Memory(probe) = self.session.job else {
            return Err(-1);
        };
        if !probe.is_arena()
            || [PUBLISHED, NEXT, INDEX, SCRATCH].map(|i| probe.bytes(i)) != [24, 24, 4, 8]
        {
            return Err(-1);
        }
        self.root(layout, Write)?;
        let addresses = self.columns(layout, scratch.map(Slice::handle).as_ref())?;
        let op = if scratch.is_some() {
            Operation::Step
        } else {
            Operation::Index
        };
        let words = probe.record(op, |slot| addresses[slot])?;
        self.upload(words.map(u32::to_le_bytes).as_flattened())
    }

    fn reuse(&self, layout: &ArenaLayout, key: &Handle) -> Result<(), i32> {
        self.columns(layout, Some(key))?;
        let map = &layout.temporary;
        let base = self.slots[SCRATCH].address;
        let foreign = self.slots[PUBLISHED].address;
        if layout.persistent.address(key, Read, (0, 8), foreign) != Err(Error::Foreign)
            || map.address(key, Write, (0, 8), foreign) != Err(Error::Foreign)
            || map.typed::<u64>(key, Read, 0, foreign) != Err(Error::Foreign)
            || map.address(key, Write, (u64::MAX, 2), base) != Err(Error::Overflow)
            || map.typed::<u64>(&key.write_only().read_only(), Read, 0, base)
                != Err(Error::Permission)
        {
            return Err(-1);
        }
        Ok(())
    }

    fn denied(&self, layout: &ArenaLayout, old: &Handle, reason: Error) -> Result<(), i32> {
        let map = &layout.temporary;
        let base = self.slots[SCRATCH].address;
        if map.address(old, Write, (0, 8), base) != Err(reason)
            || map.address(&old.read_only(), Read, (0, 8), base) != Err(reason)
            || map.typed::<u64>(old, Read, 0, base) != Err(reason)
        {
            return Err(-1);
        }
        Ok(())
    }

    fn copy_pages(
        &mut self,
        layout: &ArenaLayout,
        next: &mut [u8],
        page: &mut [u8],
    ) -> Result<(), i32> {
        let address = self.slots[PUBLISHED].column(
            &layout.persistent,
            &layout.next.handle(),
            Read,
            (next.len(), 8),
        )?;
        let workspace = self.slots[SCRATCH].page_base(&layout.temporary)?;
        if page.len() != PAGE as usize {
            return Err(-1);
        }
        // SAFETY: synchronous readbacks after the last event and stream
        // confirmation. The whole owning page includes retired bytes and
        // gaps for verification. No retired handle authorizes a readback.
        unsafe {
            ok((self.calls.download)(
                next.as_mut_ptr().cast(),
                address,
                next.len(),
            ))?;
            ok((self.calls.download)(
                page.as_mut_ptr().cast(),
                workspace,
                page.len(),
            ))
        }
    }

    fn transfers(
        &mut self,
        layout: &ArenaLayout,
        revisions: &[[u8; 16]; 2],
    ) -> Result<[u64; 16], i32> {
        self.root(layout, Read)?;
        self.root(layout, Write)?;
        super::pinned::run(
            &layout.transfer,
            layout.root.handle(),
            self.data.address,
            revisions,
        )
    }

    fn allocations(&self) -> u64 {
        self.allocations
    }
}
