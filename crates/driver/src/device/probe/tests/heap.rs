//! Live heap of one thread. It finds host copies that a price forgot, which
//! the resident size of a process with a loaded driver is too noisy to show.
#![allow(unsafe_code, reason = "Forwards every request and only counts")]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Meter;

#[global_allocator]
static METER: Meter = Meter;

#[derive(Clone, Copy, Debug)]
pub(in crate::device) struct Totals {
    pub allocations: usize,
    pub allocated: usize,
    pub frees: usize,
    pub released: usize,
}

impl Totals {
    pub fn delta(self) -> Self {
        let now = totals();
        Self {
            allocations: now.allocations.wrapping_sub(self.allocations),
            allocated: now.allocated.wrapping_sub(self.allocated),
            frees: now.frees.wrapping_sub(self.frees),
            released: now.released.wrapping_sub(self.released),
        }
    }

    pub fn balanced(self) -> bool {
        self.allocations == self.frees && self.allocated == self.released
    }
}

pub(in crate::device) fn totals() -> Totals {
    TOTALS.get()
}

thread_local! {
    static TOTALS: Cell<Totals> = const {
        Cell::new(Totals { allocations: 0, allocated: 0, frees: 0, released: 0 })
    };
    static PEAK: Cell<isize> = const { Cell::new(isize::MIN) };
}

// SAFETY: every layout and address reaches the system allocator unchanged.
// The counters are plain thread-local cells, without a heap or a destructor.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the layout of the caller, under the same contract.
        let address = unsafe { System.alloc(layout) };
        if !address.is_null() {
            let mut counts = totals();
            counts.allocations = counts.allocations.wrapping_add(1);
            counts.allocated = counts.allocated.wrapping_add(layout.size());
            TOTALS.set(counts);
        }
        address
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        let mut counts = totals();
        counts.frees = counts.frees.wrapping_add(1);
        counts.released = counts.released.wrapping_add(layout.size());
        TOTALS.set(counts);
        // SAFETY: an address given by `alloc`, with its own layout.
        unsafe { System.dealloc(address, layout) }
    }
}

/// Bytes reserved by this thread and not released yet.
pub(super) fn live() -> isize {
    // A thread can release what another thread reserved.
    let counts = totals();
    counts.allocated.wrapping_sub(counts.released) as isize
}

/// Keep the largest amount seen by an engine call.
pub(super) fn note() {
    PEAK.set(PEAK.get().max(live()));
}

/// Largest amount noted since the previous call.
pub(super) fn take() -> isize {
    PEAK.replace(isize::MIN)
}
