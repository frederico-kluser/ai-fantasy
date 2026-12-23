//! RET-00. Closed example of the two villages and finite holder joins.
use crate::rules::{Call, Check, Fault, NONE, require};

#[derive(Clone, Copy)]
struct Evidence {
    partner: u32,
    loss: u32,
    absent: u32,
    require_both: bool,
}
impl Evidence {
    fn permits(self, p: u32, d: u32) -> bool {
        (self.partner == NONE || self.partner == p)
            && (self.loss == NONE || self.loss == d)
            && (!self.require_both || self.absent != p)
    }
}

fn weights(c: &mut Call, ev: Evidence) -> Check<[u32; 6]> {
    let mut pair = [0; 3];
    for item in &mut pair {
        *item = c.next()?
    }
    let deaths = [c.next()?, c.next()?];
    let mut masses = [0; 6];
    for (i, slot) in masses.iter_mut().enumerate() {
        let p = i / 2;
        let d = i % 2;
        if ev.permits(p as u32 + 1, d as u32 + 2) {
            *slot = pair[p].checked_mul(deaths[d]).ok_or(Fault::Range)?;
        }
    }
    Ok(masses)
}

pub(super) fn query(c: &mut Call) -> Check {
    let partner = c.next()?;
    let loss = c.next()?;
    let budget = c.next()?;
    let absent = c.range(1, 3)?;
    let require_both = c.range(0, 1)? != 0;
    require(
        partner == NONE || (1..=3).contains(&partner),
        Fault::Invalid,
    )?;
    require(loss == NONE || (2..=3).contains(&loss), Fault::Invalid)?;
    let masses = weights(
        c,
        Evidence {
            partner,
            loss,
            absent,
            require_both,
        },
    )?;
    if budget < 6 {
        return c.put(2);
    }
    let total = masses
        .iter()
        .try_fold(0u32, |x, w| x.checked_add(*w))
        .ok_or(Fault::Range)?;
    if total == 0 {
        return c.emit([1, 0]);
    }
    // Vale: four founders, one birth, migration to Porto and back, one loss.
    // E transfers F7 to B in Porto and stays there.
    let vale = 4 + 1 - 1 + 1 - 1;
    c.emit([0, total, 1, vale, vale + 1])?;
    c.emit(masses)
}

type Window = Option<(u32, u32)>;
fn link(a: Window, b: Window) -> Window {
    let (start, from) = a?;
    let (to, end) = b?;
    (from == to).then_some((start, end))
}
pub(super) fn join(c: &mut Call) -> Check {
    let a = Some((c.next()?, c.next()?));
    let b = Some((c.next()?, c.next()?));
    let d = Some((c.next()?, c.next()?));
    let left = link(link(a, b), d);
    let right = link(a, link(b, d));
    require(left == right, Fault::Conflict)?;
    if let Some((start, end)) = left {
        c.emit([1, start, end])
    } else {
        c.put(0)
    }
}
