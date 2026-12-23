//! Observable act events are emitted in causal order. A status record
//! groups the deltas for one character, retaining source order within it.
use super::*;
use crate::verbs::ACTS;
pub(super) struct Record {
    pub id: u32,
    band: u32,
    commitments: Span,
    known: Span,
}
impl Record {
    pub fn read(t: &mut Tape) -> Check<Self> {
        let fact = t.take(17)?;
        Ok(Self {
            id: fact.get(t.r, 0),
            band: fact.get(t.r, 3),
            commitments: t.table(5)?,
            known: t.table(4)?,
        })
    }
    fn base(&self, s: Script, kind: u32) -> Check<Tape> {
        let mut w = s.event(kind, s.v(START_TIME))?;
        w.put(self.id)?;
        s.label(&mut w)?;
        w.put(self.band)?;
        Ok(w)
    }
    fn act(&self, s: Script, h: &Heard) -> Check {
        let mut w = self.base(s, 0)?;
        w.emit([h.ticks, h.interrupted, h.views.get(s.0, 0)])?;
        for seen in h.views.rows(7) {
            w.copy(seen.part(0, 5)?)?
        }
        s.append(w);
        Ok(())
    }
    fn change(&self, s: Script, deltas: Span, id: u32) -> Check {
        let all = deltas.rows(5).chain(self.commitments.rows(5));
        let mut rows = all.filter(|d| d.get(s.0, 1) == id).peekable();
        if rows.peek().is_none() {
            return Ok(());
        }
        let mut w = s.event(1, s.v(START_TIME))?;
        w.emit([self.id, id, 0])?;
        let at = w.room(1)?;
        let mut count = 0;
        for d in rows {
            w.copy(d)?;
            count += 1
        }
        s.0.put(at, count);
        s.append(w);
        Ok(())
    }
    pub fn publish(&self, s: Script, h: &Heard, deltas: Span) -> Check {
        if s.witness() {
            s.listen(self.id, h);
            return Ok(());
        }
        if !s.logged() {
            return Ok(());
        }
        self.act(s, h)?;
        for id in 0..8 {
            self.change(s, deltas, id)?
        }
        if ACTS[s.0.get(LABEL) as usize][0] != 0 {
            let mut w = self.base(s, 2)?;
            h.audience(&mut w, false)?;
            w.copy(self.known)?;
            s.append(w)
        }
        Ok(())
    }
}
