//! Advance restores only a confirmed, immutable boundary. The public library
//! replays external checkpoints before they acquire a Village view.
//! Even a raw IPC request cannot choose a pointer or trip count.
use super::{LOAN, LOST_DAY, NONE, World, home, journal, person};

fn header(w: World) -> bool {
    let old = |i| w.r.prior(i);
    let opened = (0..w.loans()).map(|i| u32::from(w.funded(i))).sum::<u32>();
    w.start < w.days
        && old(20) == w.start
        && old(40) == hermeneutic_schema::batch::DONE
        && old(42) == 0
        && old(43) == 1
        && old(45) == w.alive(w.start.saturating_sub(1))
        && old(53) == opened
        && (old(54) == 0 || (old(54) == opened && w.start > LOST_DAY))
        && (0..24).all(|i| i == 4 || old(16 + i) == w.r.arg(i))
        && (56..68).all(|i| old(i) <= 10_000_000)
}

fn memory(w: World, i: u32) -> bool {
    let p = person(i);
    let old = |slot| w.r.prior(p + slot);
    let lost = w.lost(w.start.saturating_sub(1));
    let until = if i < lost { LOST_DAY } else { w.start };
    (0..6).all(|j| old(j) == w.r.get(p + j))
        && (6..=10).all(|j| old(j) <= until)
        && old(6) + old(7) + old(8) == until
        && (old(11) == NONE || old(11) < w.n)
        && old(12) == u32::from(i < lost)
}

fn books(w: World, i: u32) -> bool {
    let p = home(i);
    let old = |slot| w.r.prior(p + slot);
    // The due date settles every loan of the village or none of them.
    let open = w.funded(i) && w.r.prior(54) == 0;
    old(0) == w.r.get(p)
        && old(1) <= 2_001_000
        && old(2) <= w.r.get(p + 2)
        && old(3) == w.r.get(p + 3)
        && old(4) == LOAN * u32::from(open)
}

fn valid(w: World) -> bool {
    let mut valid = true;
    w.each(w.n, |i| valid &= memory(w, i));
    w.each(w.homes, |i| valid &= books(w, i));
    w.r.put(9200 + w.r.lane, u32::from(!valid));
    w.r.sync();
    (0..w.r.width).all(|i| w.r.get(9200 + i) == 0)
}

pub(super) fn restore(w: World) -> bool {
    if !header(w) || !valid(w) {
        return false;
    }
    let copy = |i| w.r.put(i, w.r.prior(i));
    w.each(w.n, |i| {
        for slot in 6..12 {
            copy(person(i) + slot)
        }
    });
    w.each(w.homes, |i| {
        for slot in 1..=4 {
            copy(home(i) + slot)
        }
    });
    w.each(w.start * 144, |i| copy(journal(0) + i));
    w.r.sync();
    true
}
