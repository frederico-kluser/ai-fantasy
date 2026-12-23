//! Preserve a single set of stream cursors through request bands and
//! the final choice. Explanations use the original scores and the actual draw.
use super::*;
impl Script {
    pub fn answered(self, mut t: Tape) -> Check {
        let mut s = self.scene()?;
        self.rng(s.meta, t.take(33)?)?;
        self.draws(t.table(12)?)?;
        t.table(9)?;
        let rows = t.table(6)?;
        t.close()?;
        let mut w = self.reserve(OPTIONS, PAGE);
        w.put(rows.get(self.0, 0))?;
        for item in rows.rows(6) {
            w.copy(item.part(0, 3)?)?
        }
        s.cast.tables[BANDS] = w.since(OPTIONS);
        s.publish(self)?;
        let mut c = self.begin(Rule::Insight)?;
        c.put(self.v(SPEAKER))?;
        self.issue(c)
    }
    pub fn consulted(self, t: Tape) -> Check {
        self.reserve(SENSE, 24).copy(t.rest().part(0, 24)?)?;
        let mut c = self.begin(Rule::Candidates)?;
        c.put(self.v(SPEAKER))?;
        self.transfer(&mut c, t.rest())?;
        self.issue(c)
    }
    pub fn generated(self, mut t: Tape) -> Check {
        let items = t.table(12)?;
        t.close()?;
        require(items.n > 1, Fault::Missing)?;
        self.save(MENU, OPTIONS, items)?;
        let mut c = self.begin(Rule::Utility)?;
        c.put(self.v(SPEAKER))?;
        c.copy(Span::new(SENSE, 24))?;
        self.transfer(&mut c, self.section(MENU))?;
        self.issue(c)
    }
    #[inline(never)]
    pub fn graded(self, t: Tape) -> Check {
        self.save(GRADING, GRADES, t.rest())?;
        let mut readings = self.section(GRADING).read(self.0);
        let n = readings.word()?;
        for _ in 0..n {
            readings.take(4)?;
            readings.table(1)?;
        }
        self.keep(PAST, readings.since(GRADES));
        let grades = readings.table(20)?;
        readings.close()?;
        self.keep(GRADING, grades);
        let count = self.section(MENU).get(self.0, 0);
        require(count == grades.get(self.0, 0), Fault::Conflict)?;
        let mut c = self.begin(Rule::Verdict)?;
        c.emit([self.v(SPEAKER), count])?;
        self.set(ZIP, c.room(13 * count)?);
        self.issue(c)
    }
    // Write one ranked input per lane. The launch immediately following
    // Utility is the only one that uses this reservation.
    pub fn interleave(self) {
        let r = self.0;
        let dest = self.v(ZIP);
        if dest == 0 {
            return;
        }
        let list = self.section(MENU);
        let grades = self.section(GRADING);
        let n = list.get(r, 0);
        let mut j = r.lane;
        while j < n {
            let offset = dest + 13 * j;
            for k in 0..12 {
                r.put(offset + k, list.get(r, 1 + 12 * j + k))
            }
            r.put(offset + 12, grades.get(r, 1 + 20 * j));
            j += r.width
        }
    }
    fn finalists(self, w: &mut Tape, top: Span) -> Check {
        w.put(top.get(self.0, 0))?;
        for elected in top.rows(3) {
            let which = elected.get(self.0, 0);
            w.copy(self.section(MENU).item(which, 12)?.part(0, 11)?)?;
            w.copy(elected.part(1, 2)?)?;
            w.copy(self.section(GRADING).item(which, 20)?.part(1, 14)?)?;
        }
        Ok(())
    }
    fn explain(self, chosen: u32, t: &mut Tape) -> Check {
        let r = self.0;
        let mut w = self.trace();
        w.put(1)?;
        self.label(&mut w)?;
        w.put(self.section(MENU).get(r, 0))?;
        w.copy(t.take(2)?)?;
        w.copy(Span::new(SENSE + 8, 16))?;
        let g = self.section(GRADING).item(chosen, 20)?;
        for k in [15, 9, 16, 10, 17, 18, 19, 11] {
            w.put(g.get(r, k))?
        }
        w.copy(self.section(PAST))?;
        self.finalists(&mut w, t.table(3)?)?;
        self.set(TRACE, w.at);
        Ok(())
    }
    pub fn selected(self, mut t: Tape) -> Check {
        let s = self.scene()?;
        self.rng(s.meta, t.take(33)?)?;
        self.draws(t.table(12)?)?;
        let index = t.word()?;
        let label = self.section(MENU).item(index, 12)?.part(0, 11)?;
        self.reserve(LABEL, 11).copy(label)?;
        if self.detailed() {
            self.explain(index, &mut t)?;
            t.close()?;
        }
        self.validate()
    }
}
