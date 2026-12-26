//! Fields shared by campaign closing and reopening.
use crate::{
    people::*,
    rules::{Call, Check, List},
};
#[inline(never)]
pub(crate) fn reset(a: Actor) {
    let base = baselines(
        &core::array::from_fn(|i| a.get(TRAITS + i as u32)),
        &core::array::from_fn(|i| a.get(SHIFT + i as u32)),
    );
    a.set(0, 0);
    a.set(THREAT, 0);
    for (i, x) in base.into_iter().enumerate() {
        a.set(BASE + i as u32, x);
        a.set(MOOD + i as u32, x)
    }
    for k in BODY..WEIGHT {
        a.set(k, 0)
    }
    for id in 0..8 {
        let start = a.link(id) + VIEW;
        for j in 0..10 {
            a.set(start + j, if j == 0 || j == 4 { -1 } else { 0 })
        }
    }
}
#[inline(never)]
pub(crate) fn row(c: &mut Call, t: List, i: u32, width: u32) -> Check {
    for j in 0..width {
        c.put(t.at(i, j))?
    }
    Ok(())
}
pub(crate) fn owned(c: &mut Call, t: List, width: u32, include: impl Fn(u32) -> bool) -> Check {
    let start = c.reserve(1)?;
    let mut n = 0;
    for i in 0..t.n {
        if include(i) {
            row(c, t, i, width)?;
            n += 1
        }
    }
    c.fill(start, n);
    Ok(())
}
