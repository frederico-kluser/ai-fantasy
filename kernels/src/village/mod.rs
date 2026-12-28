//! Independent annual histories. The pilot's attendance and shift schedules
//! depend only on the founding seed, day and dated losses. Compute those
//! proposals concurrently. Settle the book in causal order on the GPU.
mod calendar;
mod contacts;
mod foundation;
mod ledger;
mod memory;
mod resume;

use crate::{device::Row, draws::Key};
const NONE: u32 = u32::MAX;
const SECOND: u32 = 86400;
const CRISIS: u32 = 3;
const FAIR: u32 = 2;
const LOST_DAY: u32 = 120;
const LOAN: u32 = 4;

#[derive(Clone, Copy)]
struct World {
    r: Row,
    n: u32,
    density: u32,
    key: Key,
    days: u32,
    start: u32,
    homes: u32,
    children: u32,
    workers: u32,
    shops: u32,
}

fn person(i: u32) -> u32 {
    128 + 16 * i
}
fn home(i: u32) -> u32 {
    4992 + 8 * i
}
fn shop(i: u32) -> u32 {
    7400 + 4 * i
}
fn journal(i: u32) -> u32 {
    12000 + 144 * i
}

impl World {
    fn lost(self, day: u32) -> u32 {
        if self.density == CRISIS && day >= LOST_DAY {
            2
        } else {
            0
        }
    }
    fn alive(self, day: u32) -> u32 {
        self.n - self.lost(day)
    }
    fn fair(self, day: u32) -> bool {
        (self.density == CRISIS && day == LOST_DAY) || (self.density == FAIR && day % 30 == 14)
    }
    /// One opening loan, or five in a crisis. Home `i` borrows from `i + 5`.
    fn loans(self) -> u32 {
        if self.density == CRISIS { 5 } else { 1 }
    }
    /// Slot 7 keeps the founding cash. A lender without it opens no debt.
    fn funded(self, i: u32) -> bool {
        i < self.loans() && self.r.get(home(i + 5) + 7) >= LOAN
    }
    fn rotation(self, day: u32) -> crate::draws::Roll {
        self.key.direct(77, 0, day * SECOND, self.n)
    }
    fn option(self, i: u32, default: u32) -> u32 {
        if self.r.arg(5) == 0 {
            default
        } else {
            self.r.arg(i)
        }
    }
    fn each(self, count: u32, mut action: impl FnMut(u32)) {
        let mut i = self.r.lane;
        while i < count {
            action(i);
            i += self.r.width;
        }
    }
}

pub(crate) fn run(r: Row) -> bool {
    let Some(w) = foundation::open(r) else {
        return false;
    };
    foundation::generate(w);
    if w.r.resuming() && !resume::restore(w) {
        return false;
    }
    calendar::propose(w);
    contacts::select(w);
    contacts::arbitrate(w);
    memory::fold(w);
    if r.lane == 0 {
        return ledger::close(w);
    }
    true
}
