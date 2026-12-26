//! Commit the remembered account and its consequences. Obligations are
//! valued with the author's real intent, independently of listener beliefs.
use super::*;
use crate::people::Actor;
use events::Record;
struct Plan {
    leaving: u32,
    walkers: Span,
    learning: Span,
    crystal: Span,
}
impl Plan {
    fn read(s: Script, ticks: u32) -> Check<Self> {
        let mut t = s.section(HEADING).read(s.0);
        t.take(3)?;
        let leaving = t.word()?;
        require(
            t.word()? == ticks && (1..=6).contains(&ticks),
            Fault::Conflict,
        )?;
        s.set(TICKS, ticks);
        s.set(FOCUS, t.word()?);
        s.set(LYING, t.word()?);
        let plan = Self {
            leaving,
            walkers: t.table(4)?,
            learning: t.take(10)?,
            crystal: t.table(5)?,
        };
        t.close()?;
        Ok(plan)
    }
    fn apply(&self, s: Script, cast: &mut Cast) -> Check {
        let id = s.v(SPEAKER);
        let author = cast.actor(id)?;
        s.reserve(author.at + 11, 10).copy(self.learning)?;
        cast.tables[WALKERS] = self.walkers;
        let mut w = s.reserve(OPTIONS + 15000, 512);
        let at = w.room(1)?;
        let old = cast.tables[TENDENCIES];
        for who in 0..8 {
            if who == id {
                w.copy(self.crystal.data())?;
            } else {
                for row in old.rows(5).filter(|q| q.get(s.0, 0) == who) {
                    w.copy(row)?
                }
            }
        }
        s.0.put(at, (w.at - at - 1) / 5);
        cast.tables[TENDENCIES] = w.since(at);
        Ok(())
    }
}
impl Heard {
    fn pending_debts(&self, s: Script, old: Span, actual: Span) -> Check<Span> {
        let r = s.0;
        let mut w = s.reserve(OPTIONS + 10000, 2048);
        let at = w.at;
        w.put(self.new_debts.get(r, 0) + self.pending.get(r, 0))?;
        for pointer in self.pending.rows(1) {
            w.copy(old.item(pointer.get(r, 0), 8)?)?
        }
        for d in self.new_debts.rows(8) {
            w.copy(d.part(0, 7)?)?;
            let opinion = actual.rows(2).find(|v| v.get(r, 0) == d.get(r, 0));
            w.put(opinion.map_or_else(|| d.get(r, 7), |o| o.get(r, 1)))?
        }
        Ok(w.since(at))
    }
    fn settle(&self, s: Script, cast: &mut Cast, actual: Span) -> Check {
        let r = s.0;
        let pending = self.pending_debts(s, cast.tables[DEBTS], actual)?;
        let mut w = s.reserve(OPTIONS + 13000, 512);
        let at = w.room(1)?;
        for b in cast.tables[BANDS].rows(3) {
            let keep = pending
                .rows(8)
                .any(|d| d.get(r, 2) == b.get(r, 0) && d.get(r, 0) == b.get(r, 1));
            if keep {
                w.copy(b)?
            }
        }
        r.put(at, (w.at - at - 1) / 3);
        cast.tables[BANDS] = w.since(at);
        cast.tables[DEBTS] = pending;
        Ok(())
    }
}
fn reached(r: Row, old: &Cast, new: &Cast) -> Check<u32> {
    let mut changed = 0;
    require(old.mask == new.mask, Fault::Conflict)?;
    for id in 0..8 {
        if old.mask & (1 << id) == 0 {
            continue;
        }
        let before = Actor::snapshot(r, old.actor(id)?.at, id);
        let after = Actor::snapshot(r, new.actor(id)?.at, id);
        if before.outstanding(old.mask) & !after.outstanding(old.mask) != 0 {
            changed |= 1 << id
        }
    }
    Ok(changed)
}
impl Script {
    #[inline(never)]
    pub fn remembered(self, mut t: Tape) -> Check {
        let r = self.0;
        let mut s = self.scene()?;
        let note = Record::read(&mut t)?;
        let mut after = Cast::read(&mut t)?;
        t.close()?;
        let h = Heard::read(self)?;
        let impact = Impact::read(self)?;
        let plan = Plan::read(self, h.ticks)?;
        note.publish(self, &h, impact.deltas)?;
        h.settle(self, &mut after, impact.actual)?;
        plan.apply(self, &mut after)?;
        let reached = reached(r, &s.cast, &after)?;
        r.put(s.meta + 6, 0);
        r.put(s.meta + 7, NONE);
        r.put(s.meta + 8, plan.leaving);
        r.put(s.meta + 9, r.get(s.meta + 9) | reached);
        s.cast = after;
        s.publish(self)?;
        self.occupation(false)
    }
}
