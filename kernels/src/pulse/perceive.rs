//! A perception starts from the observer's bond and then follows only
//! interpreted signals. Unconfirmed marks expire after 60 ticks.
use crate::people::*;

const AS_EMOTION: [i32; 9] = [2, 1, 3, 4, 6, 7, 8, 0, 9];
const AS_MARK: [i32; 4] = [1, 0, 2, 3];

fn initialize(a: Actor, id: u32, pos: u32) {
    if a.get(pos) != -1 {
        return;
    }
    for (i, x) in a.preview(id).into_iter().enumerate() {
        a.set(pos + i as u32, x)
    }
    a.set(pos + 4, -1);
    for j in 5..10 {
        a.set(pos + j, 0)
    }
}
fn mark(a: Actor, pos: u32, id: i32) {
    for i in 0..4 {
        let x = a.get(pos + i);
        if x == 0 || x & 3 == id {
            a.set(pos + i, 4 + id);
            return;
        }
    }
}
fn shift(a: Actor, pos: u32, cause: u32) {
    match cause {
        2 => {
            a.bump(pos + 1, 1500);
            a.bump(pos, 1000)
        }
        3 => a.bump(pos + 1, 1000),
        6 => a.bump(pos + 1, 500),
        10 => a.bump(pos + 3, -1500),
        9 => a.bump(pos + 2, 1500),
        7 => a.bump(pos + 2, 500),
        8 => a.bump(pos + 2, -1000),
        _ => (),
    }
}
#[inline(never)]
pub(super) fn interpret(a: Actor, emitter: u32, cause: u32) {
    let pos = a.link(emitter) + VIEW;
    initialize(a, emitter, pos);
    shift(a, pos, cause);
    if cause < 9 {
        a.set(pos + 4, AS_EMOTION[cause as usize]);
        a.set(pos + 5, 6000)
    } else if cause >= 11 {
        mark(a, pos + 6, AS_MARK[(cause - 11) as usize])
    }
}
#[inline(never)]
pub(super) fn relax(a: Actor, id: u32) {
    let pos = a.link(id) + VIEW;
    if a.get(pos) < 0 {
        return;
    }
    for (i, target) in a.preview(id).into_iter().enumerate() {
        let k = pos + i as u32;
        a.set(k, target + bp(a.get(k) - target, 9800))
    }
    let intensity = bp(a.get(pos + 5), 9800);
    if intensity < 1000 {
        a.set(pos + 4, -1);
        a.set(pos + 5, 0)
    } else {
        a.set(pos + 5, intensity)
    }
    let mut used = 0;
    for i in 0..4 {
        let v = a.get(pos + 6 + i);
        if v != 0 && v < 240 {
            a.set(pos + 6 + used, v + 4);
            used += 1
        }
    }
    for j in used..4 {
        a.set(pos + 6 + j, 0)
    }
}
