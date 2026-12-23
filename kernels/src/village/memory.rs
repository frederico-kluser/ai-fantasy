//! Fold the chronological history of each participant in its own lane.
//! A death preserves the final prefix but removes its owner from the live set.
use super::{CRISIS, LOST_DAY, World, calendar, contacts, person};

fn update(w: World, i: u32) {
    let death = w.density == CRISIS && w.days > LOST_DAY && i < 2;
    let until = if death { LOST_DAY } else { w.days };
    let at = person(i);
    let memory = |slot| w.r.get(at + slot);
    let (mut work, mut rest, mut streak) = (memory(6), memory(7), memory(9));
    let (mut visits, mut last) = (memory(10), memory(11));
    for day in w.start..until {
        let turn = calendar::shift(w, day, i);
        work += u32::from(turn == 1);
        rest += u32::from(turn == 0);
        streak = if turn == 0 { 0 } else { streak + 1 };
        if let Some(peer) = contacts::met(w, day, i) {
            visits += 1;
            last = peer;
        }
    }
    w.r.put(at + 6, work);
    w.r.put(at + 7, rest);
    w.r.put(at + 8, until - work - rest);
    w.r.put(at + 9, streak);
    w.r.put(at + 10, visits);
    w.r.put(at + 11, last);
    w.r.put(at + 12, u32::from(death));
}

pub(super) fn fold(w: World) {
    w.each(w.n, |i| update(w, i));
    w.r.sync();
}
