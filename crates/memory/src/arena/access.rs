//! Checked, non-owning references to arena slots.

use super::{Arena, Block, Error, Slot};
use std::sync::Arc;

/// Operation to authorize before using an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Read from the selected interval.
    Read,
    /// Write to the selected interval.
    Write,
}

/// Opaque reference to one allocation. Cloning never extends that
/// allocation's lifetime. Each submission must resolve its handles afresh.
#[derive(Clone, Debug)]
pub struct Handle {
    owner: Arc<()>,
    slot: usize,
    generation: u64,
    bytes: u64,
    read: bool,
    write: bool,
}

impl Handle {
    pub(super) fn new(owner: &Arc<()>, slot: usize, generation: u64, bytes: u64) -> Self {
        Self {
            owner: Arc::clone(owner),
            slot,
            generation,
            bytes,
            read: true,
            write: true,
        }
    }

    /// Stable slot number, independent of the byte offset and sorted order.
    #[must_use]
    pub fn slot(&self) -> usize {
        self.slot
    }

    /// Nonzero generation at allocation time.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Payload extent at allocation time.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Remove write access without granting read access.
    #[must_use]
    pub fn read_only(&self) -> Self {
        Self {
            write: false,
            ..self.clone()
        }
    }

    /// Remove read access without granting write access.
    #[must_use]
    pub fn write_only(&self) -> Self {
        Self {
            read: false,
            ..self.clone()
        }
    }

    fn permits(&self, access: Access) -> bool {
        match access {
            Access::Read => self.read,
            Access::Write => self.write,
        }
    }
}

impl<const N: usize> Arena<N> {
    fn check_extent(&self, base: u64) -> Result<(), Error> {
        if base == 0 || self.capacity == 0 {
            return Err(Error::Bounds);
        }
        base.checked_add(self.capacity).ok_or(Error::Overflow)?;
        Ok(())
    }

    /// Bind the exact device base returned by the allocator once, before
    /// resolving any address. The driver owns the backing allocation for
    /// the arena's entire lifetime. A new allocation requires a new arena.
    ///
    /// # Errors
    ///
    /// Reject null, empty or overflowing extents and any second binding.
    pub fn bind(&self, base: u64) -> Result<(), Error> {
        self.check_extent(base)?;
        self.base.set(base).map_err(|_| Error::Bound)
    }

    /// Match an owning page to this reservation, including for diagnostic
    /// readback of the full allocation. This grants no slice access.
    ///
    /// # Errors
    ///
    /// Reject an invalid extent, an unbound arena or any other page base.
    pub fn check_base(&self, base: u64) -> Result<(), Error> {
        self.check_extent(base)?;
        if *self.base.get().ok_or(Error::Unbound)? != base {
            return Err(Error::Foreign);
        }
        Ok(())
    }

    pub(super) fn live_index(&self, handle: &Handle) -> Result<usize, Error> {
        if !Arc::ptr_eq(&self.owner, &handle.owner) {
            return Err(Error::Foreign);
        }
        if self.slots.get(handle.slot) != Some(&Slot::Live(handle.generation)) {
            return Err(Error::Stale);
        }
        let index = self.blocks[..self.count]
            .iter()
            .position(|b| b.slot == handle.slot)
            .ok_or(Error::Stale)?;
        let block = self.blocks[index];
        if block.end - block.offset != handle.bytes {
            return Err(Error::Stale);
        }
        if block.event.is_some() {
            return Err(Error::Waiting);
        }
        Ok(index)
    }

    fn authorize(&self, handle: &Handle, access: Access) -> Result<Block, Error> {
        let index = self.live_index(handle)?;
        if !handle.permits(access) {
            return Err(Error::Permission);
        }
        Ok(self.blocks[index])
    }

    /// Resolve a nonempty `(byte_offset, byte_count)` within the payload.
    /// Supply the base registered by [`Self::bind`]. The resulting address
    /// is valid only for this operation, through its completion event.
    ///
    /// # Errors
    ///
    /// Reject a foreign, stale, pending or unauthorized handle before
    /// checking the interval and the complete device address range.
    pub fn address(
        &self,
        handle: &Handle,
        access: Access,
        range: (u64, u64),
        base: u64,
    ) -> Result<u64, Error> {
        let block = self.authorize(handle, access)?;
        self.resolve(block, range, base, 1)
    }

    /// Resolve element `index` using the width and alignment of `T`.
    /// No host reference or device value is constructed.
    ///
    /// # Errors
    ///
    /// Apply the same checks as [`Self::address`], rejecting zero-sized
    /// elements, overflowing index products and misaligned subranges.
    pub fn typed<T>(
        &self,
        handle: &Handle,
        access: Access,
        index: u64,
        base: u64,
    ) -> Result<u64, Error> {
        let block = self.authorize(handle, access)?;
        let width = size_of::<T>() as u64;
        let offset = index.checked_mul(width).ok_or(Error::Overflow)?;
        self.resolve(block, (offset, width), base, align_of::<T>() as u64)
    }

    fn resolve(
        &self,
        block: Block,
        (offset, bytes): (u64, u64),
        base: u64,
        alignment: u64,
    ) -> Result<u64, Error> {
        if bytes == 0 {
            return Err(Error::Empty);
        }
        let end = offset.checked_add(bytes).ok_or(Error::Overflow)?;
        if end > block.end - block.offset {
            return Err(Error::Bounds);
        }
        self.check_base(base)?;
        let at = block.offset.checked_add(offset).ok_or(Error::Overflow)?;
        if !base.is_multiple_of(block.align.max(alignment)) || !at.is_multiple_of(alignment) {
            return Err(Error::Alignment);
        }
        base.checked_add(at).ok_or(Error::Overflow)
    }
}
