//! The year pilot has seven phases per dawn with stable ids. The schedule
//! and planned opportunities have no dependency on past contact outcomes.
use super::{CRISIS, LOST_DAY, World, journal, person};

pub(super) fn shift(w: World, day: u32, i: u32) -> u32 {
    let job = w.r.get(person(i) + 5);
    if day % 4 == 3 || job == 0 {
        return 0;
    }
    if job == 2 && day % 7 < 5 { 1 } else { 2 }
}

fn packed_turns(w: World, i: u32) {
    let day = i / 19;
    let chunk = i % 19;
    let start = chunk * 16;
    let mut word = 0;
    for j in start..(start + 16).min(w.alive(day)) {
        let resident = j + w.lost(day);
        word |= shift(w, day, resident) << ((j - start) * 2);
    }
    w.r.put(journal(day) + 16 + chunk, word);
}

fn work(w: World, day: u32) -> u32 {
    if day % 4 == 3 || day % 7 >= 5 {
        return 0;
    }
    let missed = (0..w.lost(day))
        .map(|j| u32::from(w.r.get(person(j) + 5) == 2))
        .sum::<u32>();
    w.workers - missed
}

fn turnout(w: World, day: u32) -> u32 {
    if w.fair(day) {
        return 60;
    }
    if w.density != 0 && day % 7 == 6 { 8 } else { 0 }
}

fn schedule(w: World, day: u32) {
    let p = journal(day);
    let draw = w.rotation(day);
    let n = turnout(w, day);
    w.r.put(p, draw.value);
    w.r.put(p + 1, w.alive(day));
    w.r.put(p + 2, n);
    w.r.put(p + 3, (n * n - n) / 2);
    w.r.put(p + 15, work(w, day));
    for phase in 0..7 {
        w.r.put(p + 114 + phase, 30_000 + 7 * day + phase);
    }
    w.r.put(p + 121, draw.word);
    w.r.put(p + 124, draw.attempt);
    if day == LOST_DAY && w.density == CRISIS {
        // Two terminal shocks at dawn, no witness receives a private motive.
        // Neither petitioner owns the target home or a mandate for eviction.
        w.r.put(p + 12, 2);
        w.r.put(p + 13, 2);
        w.r.put(p + 122, 0);
        w.r.put(p + 123, 1);
    }
}

pub(super) fn propose(w: World) {
    let days = w.days - w.start;
    w.each(days, |day| schedule(w, w.start + day));
    w.each(days * 19, |i| packed_turns(w, w.start * 19 + i));
    w.r.sync();
}
