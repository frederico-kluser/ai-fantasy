//! Effective motivation keeps the largest deficit of each lower
//! group, including drives towards absent people. Current pressure
//! considers only the targets present at the moment of choice.
use crate::{people::*, rules::NONE, scene::Scene};

pub(crate) fn maximum(a: Actor, i: u32, present: u32) -> i32 {
    let j = match i {
        5..=7 => i - 5,
        14 => 3,
        _ => return a.get(NEED + i),
    };
    (0..8)
        .filter(|&t| t != a.id && present & (1 << t) != 0)
        .map(|t| a.directed(t, j))
        .max()
        .unwrap_or(0)
}
pub(crate) fn weights(a: Actor) -> [i32; 15] {
    let mut v = [0; 15];
    let mut lower = 0;
    for (start, end) in [(0, 1), (1, 4), (4, 8), (8, 11), (11, 15)] {
        let keep = 10000 - scale(2 * (lower - 5000));
        for i in start..end {
            v[i as usize] = bp(a.get(WEIGHT + i), keep);
            if end < 15 {
                lower = lower.max(maximum(a, i, 255))
            }
        }
    }
    v
}
pub(crate) fn pressure(s: Scene, a: Actor) -> i32 {
    let w = weights(a);
    (4..15)
        .map(|i| bp(w[i as usize], maximum(a, i, s.live)))
        .max()
        .unwrap_or(0)
}
#[inline(never)]
pub(crate) fn interests(s: Scene, a: Actor, kind: u32, target: u32, present: u32) -> bool {
    match kind {
        0 if target < 8 => {
            if a.id == target {
                return true;
            }
            let strong = [1, 6, 4].iter().any(|&k| a.axis(target, k) >= 5000);
            (present & (1 << target) != 0 && strong)
                || (0..4).any(|i| a.directed(target, i) >= 3000)
        }
        1 => {
            let t = s.book.associations;
            (0..t.n).any(|j| t.at(j, 0) == a.id && t.at(j, 1) == 1 && t.at(j, 2) == target)
        }
        2 => target < 10 && a.get(TAGS) & (1 << target) != 0,
        3..=5 => {
            let i = s.book.index(target);
            i != NONE && s.known(a.id, i) != NONE
        }
        _ => false,
    }
}
