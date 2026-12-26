//! Process closes by opening fact. Earlier views retain ended roles.
use super::{kin::Graph, *};
fn link(rows: List, i: u32) -> (u32, u32, u32) {
    let (kind, a, b) = (rows.at(i, 2), rows.at(i, 3), rows.at(i, 4));
    if kind == 3 && a > b {
        (kind, b, a)
    } else {
        (kind, a, b)
    }
}
fn active(m: u64) -> impl Iterator<Item = u32> {
    (0..64).filter(move |i| m & (1u64 << i) != 0)
}
fn update(g: &mut Graph<'_>, l: List, i: u32, open: u64) -> Check<u64> {
    let (kind, a, b) = link(l, i);
    if kind == 4 {
        let j = active(open)
            .find(|&j| l.at(j, 1) == a)
            .ok_or(Fault::Missing)?;
        return Ok(open & !(1 << j));
    }
    require(kind < 4 && a != b, Fault::Invalid)?;
    let t = i64::from(l.at(i, 0));
    for x in [a, b] {
        require(x < g.n && g.dates[x as usize] <= t, Fault::Missing)?
    }
    require(
        !active(open).any(|j| link(l, j) == (kind, a, b)),
        Fault::Duplicate,
    )?;
    if kind < 2 {
        g.edge(a, b)?;
        g.adult(a, t)?
    }
    Ok(open | (1 << i))
}
fn view(rows: List, open: u64, id: u32) -> [u32; 9] {
    let mut out = [0; 9];
    for i in active(open) {
        let (kind, a, b) = link(rows, i);
        let k = 2 * kind as usize + 2;
        if id == a {
            out[(k + 1).min(8)] |= 1 << b
        }
        if id == b {
            out[k] |= 1 << a
        }
    }
    out
}
pub(super) fn at(
    g: &mut Graph<'_>,
    l: List,
    [since, at, until]: [u32; 3],
    id: u32,
) -> Check<[u32; 9]> {
    let mut pending = (1u64 << l.n) - 1;
    let (mut open, mut saved) = (0, 0);
    while pending != 0 {
        let i = active(pending)
            .min_by_key(|&i| (l.at(i, 0), l.at(i, 1)))
            .ok_or(Fault::Missing)?;
        let t = l.at(i, 0);
        require(t >= since && t <= until, Fault::Time)?;
        pending &= !(1 << i);
        require(
            !active(pending).any(|j| l.at(j, 1) == l.at(i, 1)),
            Fault::Duplicate,
        )?;
        open = update(g, l, i, open)?;
        if t <= at {
            saved = open
        }
    }
    Ok(view(l, saved, id))
}
