//! TEM-01 identity registries, TEM-02 draw ownership and ARQ-04 revision cuts.
use crate::rules::{Call, Check, Fault, List, NONE, require};

fn birth(q: List, i: u32, homes: u32) -> Check {
    let family = q.at(i, 3);
    let position = q.at(i, 4);
    require((family == NONE) == (position == NONE), Fault::Invalid)?;
    if family == NONE {
        return Ok(());
    }
    require(position > 0 && family < homes, Fault::Missing)?;
    let used = (0..i).any(|j| q.at(j, 0) == 1 && q.at(j, 3) == family && q.at(j, 4) == position);
    require(!used, Fault::Duplicate)
}

fn existing(q: List, i: u32, source: u32, kind: u32) -> Check<Option<u32>> {
    let same = (0..i).find(|&j| q.at(j, 0) == kind && q.at(j, 1) == source);
    if let Some(j) = same {
        require(
            kind != 1 || (2..5).all(|f| q.at(j, f) == q.at(i, f)),
            Fault::Conflict,
        )?;
    }
    Ok(same)
}

pub(super) fn register(c: &mut Call) -> Check {
    let mut counts = [c.next()?, 0, 0, 0];
    let q = c.table(5)?;
    let mut ids = [0; 51];
    for i in 0..q.n {
        let kind = q.at(i, 0);
        let source = q.at(i, 1);
        require(kind < 4, Fault::Invalid)?;
        if kind > 0 {
            require(source < counts[0], Fault::Missing)?;
            if let Some(j) = existing(q, i, source, kind)? {
                ids[i as usize] = ids[j as usize];
                continue;
            }
        }
        if kind == 1 {
            birth(q, i, counts[2])?
        }
        let next = &mut counts[kind as usize];
        ids[i as usize] = *next;
        *next = next.checked_add(1).ok_or(Fault::Range)?;
    }
    c.emit(counts)?;
    for i in 0..q.n {
        c.put(ids[i as usize])?
    }
    Ok(())
}

fn address(q: List, i: u32) -> [u32; 6] {
    [
        q.at(i, 0),
        q.at(i, 1),
        q.at(i, 2),
        q.at(i, 3),
        q.at(i, 4),
        q.at(i, 5),
    ]
}
pub(super) fn claims(c: &mut Call) -> Check {
    let q = c.table(8)?;
    let mut order = [0; 32];
    let mut n = 0;
    for i in 0..q.n {
        let key = address(q, i);
        require(
            key[2] <= 0xffffff && key[3] <= 65535 && key[4] <= 5 && key[5] <= 255,
            Fault::Range,
        )?;
        let mut j = 0;
        while j < n && address(q, order[j]) < key {
            j += 1
        }
        if j < n && address(q, order[j]) == key {
            require(
                (6..8).all(|k| q.at(i, k) == q.at(order[j], k)),
                Fault::Conflict,
            )?;
            continue;
        }
        for k in (j..n).rev() {
            order[k + 1] = order[k]
        }
        order[j] = i;
        n += 1;
    }
    c.put(n as u32)?;
    for i in &order[..n] {
        c.put(*i)?
    }
    Ok(())
}

pub(super) fn fork(c: &mut Call) -> Check {
    let a = c.next()?;
    require(a == c.next()?, Fault::Conflict)?;
    let cut = c.next()?;
    let domain = c.range(0, 5)?;
    let choices = [c.next()?, c.next()?];
    let paired = c.range(0, 1)? == 1;
    let shocks = [c.next()?, c.next()?];
    let left = c.table(2)?;
    let right = c.table(2)?;
    require(cut > 0 && cut <= left.n, Fault::Missing)?;
    let count = left.n.min(right.n);
    let mut shared = 0;
    while shared < count && (0..2).all(|j| left.at(shared, j) == right.at(shared, j)) {
        shared += 1
    }
    let diff = if shared == left.n.max(right.n) {
        NONE
    } else {
        shared + 1
    };
    c.emit([shared, diff, left.at(cut - 1, 0), left.at(cut - 1, 1)])?;
    c.emit(if paired && domain == 0 {
        shocks
    } else {
        choices
    })
}
