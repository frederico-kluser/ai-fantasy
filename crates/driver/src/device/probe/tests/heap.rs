//! Live heap of one thread. It finds host copies that a price forgot, which
//! the resident size of a process with a loaded driver is too noisy to show.
#![allow(unsafe_code, reason = "Forwards every request and only counts")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Meter;

#[global_allocator]
static METER: Meter = Meter;

// Signed, because a thread may release what another one reserved.
thread_local! {
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(isize::MIN) };
}

// SAFETY: every layout and address reaches the system allocator unchanged.
// The counters are plain thread-local cells, without a heap or a destructor.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.set(LIVE.get() + layout.size() as isize);
        // SAFETY: the layout of the caller, under the same contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        LIVE.set(LIVE.get() - layout.size() as isize);
        // SAFETY: an address given by `alloc`, with its own layout.
        unsafe { System.dealloc(address, layout) }
    }
}

/// Bytes reserved by this thread and not released yet.
pub(super) fn live() -> isize {
    LIVE.get()
}

/// Keep the largest amount seen by an engine call.
pub(super) fn note() {
    PEAK.set(PEAK.get().max(live()));
}

/// Largest amount noted since the previous call.
pub(super) fn take() -> isize {
    PEAK.replace(isize::MIN)
}
