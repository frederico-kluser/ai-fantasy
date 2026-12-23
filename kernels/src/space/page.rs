//! The same grid search can own a compact standalone row or operate
//! after the actor slots and indices of a full scene. Every spatial
//! address is relative to the start of the reserved navigation area.
use crate::device::Row;
use core::sync::atomic::AtomicU32;

#[derive(Clone, Copy)]
pub(super) struct Page(pub Row);
impl core::ops::Deref for Page {
    type Target = Row;
    fn deref(&self) -> &Row {
        &self.0
    }
}
impl Page {
    fn address(self, word: u32) -> u32 {
        let w = self.0.mode.workspace() as u32;
        let first = if w == 4096 { 0 } else { 16384 };
        assert!(word < 12288);
        w + first + word
    }
    pub fn get(self, i: u32) -> u32 {
        self.0.get(self.address(i))
    }
    pub fn put(self, i: u32, x: u32) {
        self.0.put(self.address(i), x)
    }
    pub fn atomic(&self, i: u32) -> &AtomicU32 {
        self.0.atomic(self.address(i))
    }
}
