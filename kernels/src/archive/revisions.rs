//! ARQ-02/03. Immutable revisions, request identity and contiguous checkpoint logs.
use crate::rules::{Call, Check, Fault, require};
pub(super) fn digest(c: &mut Call) -> Check {
    let mut state = if c.range(0, 1)? == 0 {
        0xcbf29ce484222325
    } else {
        c.next()? as u64 | ((c.next()? as u64) << 32)
    };
    let bytes = c.table(1)?;
    for i in 0..bytes.n {
        let b = bytes.at(i, 0);
        require(b < 256, Fault::Range)?;
        state = (state ^ b as u64).wrapping_mul(0x100000001b3);
    }
    c.emit([state as u32, (state >> 32) as u32])
}

pub(super) fn publish(c: &mut Call) -> Check {
    let campaign = c.next()?;
    let mut root = c.next()?;
    let q = c.table(8)?;
    let mut rev = 0;
    let mut receipts = [[0; 3]; 32];
    for i in 0..q.n {
        let get = |k| q.at(i, k);
        if let Some(j) = (0..i).find(|&j| q.at(j, 0) == get(0)) {
            // Key, expected revision and asked blocks identify a retry. Nothing else is read again.
            let same = |k| q.at(j, k) == get(k);
            require(same(1) && same(6), Fault::Conflict)?;
            let [id, old, _] = receipts[j as usize];
            receipts[i as usize] = [id, old, 1];
            continue;
        }
        require(
            campaign == get(2) && get(1) == rev && get(3) == root,
            Fault::Conflict,
        )?;
        require(get(4) == rev + 1 && get(5) != root, Fault::Conflict)?;
        require(get(6) == get(7), Fault::Missing)?;
        rev += 1;
        root = get(5);
        receipts[i as usize] = [rev, root, 0]
    }
    c.emit([rev, root])?;
    for receipt in &receipts[..q.n as usize] {
        c.emit(*receipt)?
    }
    Ok(())
}

pub(super) fn replay(c: &mut Call) -> Check {
    let mut state = c.next()?;
    let mut at = c.next()?;
    let budget = c.next()?;
    let cut = c.next()?;
    let records = c.table(5)?;
    require(cut <= records.n, Fault::Missing)?;
    require(records.n <= budget, Fault::Budget)?;
    let mut paused = 0;
    let mut boundary = [at, state, paused];
    for i in 0..records.n {
        let get = |k| records.at(i, k);
        require(get(0) == i + 1, Fault::Missing)?;
        require(get(2) == state, Fault::Conflict)?;
        require(get(1) >= at, Fault::Time)?;
        require(get(4) <= 1, Fault::Invalid)?;
        if paused == 1 {
            require(get(1) == at, Fault::Time)?
        }
        (at, state, paused) = (get(1), get(3), get(4));
        if i + 1 == cut {
            boundary = [at, state, paused]
        }
    }
    c.put(cut)?;
    c.emit(boundary)?;
    c.emit([at, state, paused])
}
