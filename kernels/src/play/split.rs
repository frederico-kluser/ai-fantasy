//! Partition a roster without renumbering anyone. The departing cast
//! keeps its private copies and commitments in a separate campaign page.
use super::*;
fn scene_only(index: usize) -> bool {
    !matches!(
        index,
        COPIES | EVIDENCE | APPLIED | PLEDGES | LINKS | TENDENCIES
    )
}
fn owns(mask: u32, row: Span, r: Row) -> bool {
    let id = row.get(r, 0);
    id < 8 && mask & (1 << id) != 0
}
fn retained(w: &mut Tape, mask: u32, rows: Span, width: u32) -> Check {
    let at = w.room(1)?;
    let r = w.r;
    for item in rows.rows(width).filter(|&q| owns(mask, q, r)) {
        w.copy(item)?
    }
    r.put(at, (w.at - at - 1) / width);
    Ok(())
}
fn write_merged(w: &mut Tape, old: &Cast, cast: &Cast, index: usize) -> Check {
    let start = w.room(1)?;
    let width = WIDTHS[index];
    let r = w.r;
    for id in 0..8 {
        if (cast.mask | old.mask) & (1 << id) == 0 {
            continue;
        }
        let from = if old.mask & (1 << id) != 0 { old } else { cast };
        let rows = from.tables[index];
        if rows.n == 0 {
            continue;
        }
        for row in rows.rows(width).filter(|q| q.get(r, 0) == id) {
            w.copy(row)?
        }
    }
    r.put(start, (w.at - start - 1) / width);
    Ok(())
}
fn roster(w: &mut Tape, mask: u32, old: &Cast, cast: &Cast) -> Check {
    w.emit([mask, mask.count_ones()])?;
    for id in 0..8 {
        if mask & (1 << id) == 0 {
            continue;
        }
        let from = if old.mask & (1 << id) != 0 { old } else { cast };
        w.copy(from.actor(id)?)?
    }
    Ok(())
}
impl Script {
    fn depart(self, cast: &Cast, gone: u32) -> Check {
        let old = self.inactive()?;
        require(old.mask & cast.mask == 0, Fault::Conflict)?;
        let leaving = Cast {
            mask: gone,
            people: cast.people,
            tables: cast.tables,
        };
        // Source actor offsets still correspond to the complete roster.
        let mut w = self.reserve(GRADES, PAGE);
        roster(&mut w, gone | old.mask, &old, cast)?;
        for i in 0..10 {
            if scene_only(i) {
                w.put(0)?
            } else {
                write_merged(&mut w, &old, &leaving, i)?
            }
        }
        self.save(INACTIVE, ASIDE, w.since(GRADES))
    }
    pub fn partition(self, scene: &Scene, live: u32) -> Check {
        let roster_before = &scene.cast;
        require(live & !roster_before.mask == 0, Fault::Invalid)?;
        if live == roster_before.mask {
            return scene.publish(self);
        }
        self.depart(roster_before, roster_before.mask & !live)?;
        let mut w = self.draft();
        w.copy(scene.prefix())?;
        w.copy(scene.selectors)?;
        roster(&mut w, live, &Cast::default(), roster_before)?;
        for (i, &width) in WIDTHS.iter().enumerate() {
            let table = roster_before.tables[i];
            if scene_only(i) {
                w.copy(table)?
            } else {
                retained(&mut w, live, table, width)?
            }
        }
        self.swap(w)
    }
}
