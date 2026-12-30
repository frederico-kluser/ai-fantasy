//! Only page bases enter the owning slots. A view is bounded again at the
//! driver boundary, and is never installed in a slot or given to free.

use super::{
    Buffer, Engine, Job, Kernel,
    dispatch::{ArenaLayout, Pages},
    ok,
};
use hermeneutic_memory::{
    arena::Slice,
    probe::{INDEX, NEXT, PAGE, PUBLISHED, SCRATCH},
};
use hermeneutic_schema::{batch::CANARY, memory::Operation};

impl Buffer {
    pub(super) fn column(&self, slice: &Slice, bytes: usize, alignment: u64) -> Result<u64, i32> {
        let address = self.view(slice)?;
        if slice.bytes() != bytes as u64 || !address.is_multiple_of(alignment) {
            return Err(-1);
        }
        Ok(address)
    }

    pub(super) fn view(&self, slice: &Slice) -> Result<u64, i32> {
        self.check(PAGE as usize)?;
        let end = slice.offset().checked_add(slice.bytes()).ok_or(-1)?;
        if end > PAGE || !self.address.is_multiple_of(256) {
            return Err(-1);
        }
        self.address.checked_add(slice.offset()).ok_or(-1)
    }
}

impl Kernel<'_, '_> {
    fn page(&mut self, slot: usize) -> Result<(), i32> {
        if self.slots[slot].address != 0 {
            return Err(-1);
        }
        let len = PAGE as usize;
        self.slots[slot] = self.obtain(len)?;
        let page = &self.slots[slot];
        page.check(len)?;
        // SAFETY: whole initialized allocation handle, owned here until
        // release. Synchronize before launching work on another stream.
        ok(unsafe { (self.calls.fill)(page.address, CANARY, len) })
    }
}

impl Pages for Kernel<'_, '_> {
    fn initial(&mut self, layout: &ArenaLayout, input: &[u8]) -> Result<(), i32> {
        if input.len() as u64 != layout.published.bytes() {
            return Err(-1);
        }
        let address = self.slots[PUBLISHED].view(&layout.published)?;
        // SAFETY: checked destination, initialized source of equal length.
        // Default stream fenced before the first operation.
        ok(unsafe { (self.calls.upload)(address, input.as_ptr().cast(), input.len()) })
    }

    fn persistent(&mut self, layout: &ArenaLayout) -> Result<(), i32> {
        if !matches!(self.session.job, Job::Memory(p) if p.is_arena()) {
            return Err(-1);
        }
        self.data.check(layout.root.bytes() as usize)?;
        if layout.root.offset() != 0 || !self.data.address.is_multiple_of(256) {
            return Err(-1);
        }
        self.page(PUBLISHED)
    }

    fn temporary(&mut self, layout: &ArenaLayout) -> Result<(), i32> {
        self.page(SCRATCH)?;
        for (slice, value) in layout.guards.iter().zip([0x11, 0x22, 0x33, 0x44]) {
            let dst = self.slots[SCRATCH].view(slice)?;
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
        if !probe.is_arena() {
            return Err(-1);
        }
        let page = &self.slots[PUBLISHED];
        let mut addresses = [0; super::SLOTS];
        addresses[INDEX] = page.column(&layout.index, probe.bytes(INDEX), 4)?;
        let op = if let Some(slice) = scratch {
            addresses[PUBLISHED] = page.column(&layout.published, probe.bytes(PUBLISHED), 8)?;
            addresses[NEXT] = page.column(&layout.next, probe.bytes(NEXT), 8)?;
            addresses[SCRATCH] = self.slots[SCRATCH].column(slice, probe.bytes(SCRATCH), 8)?;
            Operation::Step
        } else {
            Operation::Index
        };
        let words = probe.record(op, |slot| addresses[slot]);
        self.upload(words.map(u32::to_le_bytes).as_flattened())
    }

    fn copy_pages(
        &mut self,
        layout: &ArenaLayout,
        next: &mut [u8],
        page: &mut [u8],
    ) -> Result<(), i32> {
        let address = self.slots[PUBLISHED].view(&layout.next)?;
        let workspace = &self.slots[SCRATCH];
        workspace.check(page.len())?;
        if next.len() as u64 != layout.next.bytes() {
            return Err(-1);
        }
        // SAFETY: synchronous readbacks after the last event and stream
        // confirmation. Both exclusive destinations match checked extents.
        unsafe {
            ok((self.calls.download)(
                next.as_mut_ptr().cast(),
                address,
                next.len(),
            ))?;
            ok((self.calls.download)(
                page.as_mut_ptr().cast(),
                workspace.address,
                page.len(),
            ))
        }
    }

    fn allocations(&self) -> u64 {
        self.allocations
    }
}
