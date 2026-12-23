//! A projection is constructed at the decision boundary on the GPU.
//! This operation never emits a complete cut, another turn, raw draws,
//! hidden tone, or the explanation belonging to a different speaker.
use super::*;
const LISTENER: u32 = HEAP + 88;
impl Script {
    pub fn witness(self) -> bool {
        self.0.arg(0) == Rule::Witness as u32
    }
    pub fn observer(self) -> u32 {
        self.0.arg(2)
    }
    pub(super) fn listen(self, id: u32, h: &Heard) {
        let r = self.0;
        if let Some(v) = h.views.rows(7).find(|v| v.get(r, 0) == self.observer()) {
            for i in 0..5 {
                r.put(LISTENER + i, v.get(r, i))
            }
            r.put(LISTENER + 5, id)
        }
    }
    pub fn showing(self, tick: u32, turn: Span, w: &mut Tape) -> Check {
        let r = self.0;
        r.put(LISTENER, NONE);
        w.emit([0, tick])?;
        if let Some(mine) = turn
            .rows(8)
            .find(|entry| entry.get(r, 0) == self.observer())
        {
            w.put(1)?;
            w.copy(mine)
        } else {
            w.put(0)
        }
    }
    fn report_claim(self, cast: &Cast, t: &mut Tape) -> Check {
        let r = self.0;
        if r.get(LABEL) != 3 || !(3..=5).contains(&r.get(LABEL + 3)) {
            return t.put(0);
        }
        let episode = r.get(LABEL + 4);
        let mine = |entry: &Span| entry.get(r, 0) == self.observer() && entry.get(r, 1) == episode;
        let copy = cast.tables[COPIES].rows(12).find(mine);
        let Some(m) = copy.filter(|m| m.get(r, 9) > 0) else {
            return t.put(0);
        };
        let claims = cast.tables[EVIDENCE];
        let known = claims
            .rows(8)
            .filter(mine)
            .any(|c| c.get(r, 5) == r.get(LISTENER + 5));
        if !known {
            return t.put(0);
        }
        t.emit([1, episode, m.get(r, 9)])?;
        let start = t.room(1)?;
        for c in claims.rows(8).filter(mine) {
            let id = c.get(r, 5);
            let mut at = t.room(1)?;
            while at > start + 1 && r.get(at - 1) > id {
                r.put(at, r.get(at - 1));
                at -= 1
            }
            r.put(at, id)
        }
        t.seal(start);
        Ok(())
    }
    pub fn project(self, s: &Scene, w: &mut Tape, detail: Span) -> Check {
        if self.v(SPEAKER) == self.observer() {
            w.copy(detail)?
        } else {
            w.put(0)?
        }
        if self.0.get(LISTENER) != NONE {
            w.put(1)?;
            w.copy(Span::new(LISTENER, 6))?;
            w.put(self.v(START_TIME))?;
            self.report_claim(&s.cast, w)?;
        } else {
            w.put(0)?
        }
        w.seal(self.v(BLOCK));
        Ok(())
    }
}
