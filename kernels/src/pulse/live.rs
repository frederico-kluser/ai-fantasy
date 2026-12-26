//! Per-character updates read only other actors' positions. Directed
//! drives and beliefs are owned by the observing actor.
use super::Frame;
use crate::{
    people::*,
    rules::{Call, Check, NONE},
    weather::Now,
};
const LEVELS: [u32; 15] = [1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 5];
fn directed(index: u32) -> Option<u32> {
    match index {
        5..=7 => Some(index - 5),
        14 => Some(3),
        _ => None,
    }
}
fn pressure(value: i32) -> i32 {
    scale((value - 5000) * 2)
}
fn band(value: i32) -> u32 {
    (value >= 5000) as u32 + (value >= 7500) as u32 + (value >= 9000) as u32
}

fn body(a: Actor, now: Now, walked: bool) {
    let fatigue = [4, 2, 2, 2, 3][now.phase as usize] + 5 * walked as i32 + a.aroused() as i32;
    let temp = a.get(BODY + 5);
    a.bump(BODY, fatigue);
    a.bump(BODY + 1, 1);
    a.bump(BODY + 2, if temp >= 3000 { 5 } else { 2 });
    a.bump(BODY + 3, 3);
    a.bump(BODY + 4, -1);
    a.set(BODY + 5, mix(temp, now.stage.thermal(a.cell()), 50));
    a.bump(BODY + 6, -1);
}
fn tag_effects(a: Actor, now: Now) -> [i32; 3] {
    let mut set = a.get(TAGS) as u32 & now.tags;
    let (mut fear, mut joy, mut threat) = (0, 0, 0);
    while set != 0 {
        let v = a.get(TAGS + 1 + set.trailing_zeros());
        if v < 0 {
            fear += 20;
            threat += (-v) / 2
        }
        if v > 0 {
            joy += 10;
            threat -= bp(v, 3000)
        }
        set &= set - 1;
    }
    [fear, joy, threat]
}
#[inline(never)]
fn emotions(a: Actor, tag: [i32; 3], boredom: i32) {
    let needs = |i| a.get(BODY + i);
    let pain = 5 * (needs(4) >= 5000) as i32;
    let drunk = 5 * (needs(6) >= 5000) as i32;
    let urgent = needs(1).max(needs(2)).max(needs(3)) >= 7500;
    let joy = tag[1] + drunk - 5 * (needs(5).abs() >= 5000) as i32;
    let sadness = pain + 5 * (needs(0) >= 7500) as i32;
    let anger = pain + 5 * urgent as i32;
    let gain = [joy, sadness, tag[0] - drunk, anger, 0, 0, 0, 0, 0, boredom];
    for (i, x) in gain.into_iter().enumerate() {
        let j = i as u32;
        let rate = match i {
            5 => 9500,
            9 => 10000,
            _ => 9900,
        };
        let base = a.get(BASE + j);
        a.set(MOOD + j, scale(base + bp(a.get(MOOD + j) - base, rate) + x))
    }
}

fn approach(a: Actor, pos: u32, value: i32, rate: i32) {
    let old = a.get(pos);
    let change = mix(old.max(0), value, rate);
    if old >= 0 || change > 0 {
        a.set(pos, scale(change))
    }
}
#[inline(never)]
fn presence(a: Actor, b: Actor, now: Now) -> i32 {
    let aware = now.aware(a.cell(), b.cell());
    let axis = |i| a.axis(b.id, i);
    let p = a.link(b.id);
    if aware.sees {
        approach(a, p + DIR + 1, axis(4), 500)
    }
    let shown = matches!(a.get(p + VIEW + 4), 1 | 2);
    let discomfort = 3000 * (a.get(p + VIEW + 6) != 0) as i32;
    let distress = scale(discomfort + shown as i32 * a.get(p + VIEW + 5));
    approach(a, p + DIR + 2, distress, 1000);
    let menace = axis(5).max(axis(6)).max(a.get(p + VIEW));
    let relief = (axis(0) + axis(1)) / 2;
    bp(menace, aware.proximity()) / 2 - bp(relief, aware.proximity()) / 4
}
pub(super) fn tick(frame: Frame, now: Now) {
    let group = frame.all;
    let id = group.r.lane;
    if !frame.here(id) {
        return;
    }
    let a = group.actor(id);
    let me = 1 << id;
    body(a, now, me & frame.walked != 0);
    let tag = tag_effects(a, now);
    let boredom = if frame.silent {
        50
    } else if me & frame.interested == 0 {
        25
    } else {
        0
    };
    emotions(a, tag, boredom);
    let mut threat =
        now.stage.danger / 2 + tag[2] + 1000 * (now.light == 2) as i32 - now.stage.comfort / 5;
    for j in 0..group.n {
        if j != id && frame.here(j) {
            threat += presence(a, group.actor(j), now)
        }
    }
    a.set(THREAT, scale(threat));
    a.set(NEED, pressure(a.greatest()));
    a.set(NEED + 1, mix(a.get(NEED + 1), scale(threat), 1000));
    a.bump(NEED + 3, -1);
    let sociable = (a.effective(3) + 10000) / 4000;
    a.bump(NEED + 4, 1 + frame.silent as i32 * sociable);
    a.bump(NEED + 11, 1);
    a.bump(NEED + 13, 2 * (a.get(MOOD + 9) >= 5000) as i32)
}

fn highest(a: Actor, i: u32) -> i32 {
    if let Some(k) = directed(i) {
        (0..8).map(|j| a.directed(j, k)).max().unwrap_or(0)
    } else {
        a.get(NEED + i)
    }
}
fn target(a: Actor, k: u32, n: u32) -> u32 {
    let (mut id, mut max) = (NONE, -1);
    for j in 0..n {
        let value = a.directed(j, k);
        if j != a.id && value > max {
            id = j;
            max = value
        }
    }
    id
}

#[inline(never)]
pub(super) fn profile(c: &mut Call, a: Actor, n: u32) -> Check {
    let greatest = a.greatest();
    let mut mask = 0;
    for k in 0..15 {
        mask |= ((a.get(WEIGHT + k) >= 7000) as u32) << k
    }
    c.emit([greatest as u32, band(greatest), a.aroused() as u32, mask])?;
    let mut lower = [0; 6];
    for (i, level) in LEVELS.into_iter().enumerate() {
        let x = highest(a, i as u32);
        lower[level as usize] = lower[level as usize].max(x);
        c.put(x as u32)?
    }
    for k in 1..6 {
        lower[k] = lower[k].max(lower[k - 1])
    }
    for (j, level) in LEVELS.into_iter().enumerate() {
        let kept = 10000 - pressure(lower[level as usize - 1]);
        c.put(bp(a.get(WEIGHT + j as u32), kept) as u32)?
    }
    for k in 0..4 {
        c.put(target(a, k, n))?
    }
    for k in 0..10 {
        c.put(a.effective(k) as u32)?
    }
    Ok(())
}
