use super::*;
impl Script {
    pub fn clock(self) -> Check {
        let s = self.scene()?;
        let mut c = self.command(Rule::Tick);
        self.transfer(&mut c, s.head())?;
        c.put(s.cast.mask)?;
        self.transfer(&mut c, s.cast.people)?;
        for i in [DEBTS, BANDS, WALKERS] {
            self.transfer(&mut c, s.cast.tables[i])?
        }
        c.emit([(self.v(ROUTE) == 1) as u32, self.v(FOCUS), self.v(LYING)])?;
        self.issue(c)
    }

    fn ignored(self, src: &mut Tape, tick: u32) -> Check {
        let who = src.word()?;
        let fact = src.word()?;
        let changes = src.table(5)?;
        if self.logged() {
            let mut w = self.event(1, tick)?;
            w.emit([fact, who, 1])?;
            w.copy(changes)?;
            self.append(w);
        }
        Ok(())
    }
    fn report_tick(self, src: &mut Tape, tick: u32) -> Check {
        src.take(5)?;
        self.draws(src.table(12)?)?;
        src.table(1)?;
        let readings = src.table(1)?;
        for v in readings.rows(1) {
            self.notice(3, tick, [v.get(self.0, 0)])?
        }
        let n = src.word()?;
        for _ in 0..n {
            if src.word()? == 1 {
                self.notice(4, tick, [src.word()?, src.word()?])?
            } else {
                self.ignored(src, tick)?
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub fn moved(self, mut t: Tape) -> Check {
        let r = self.0;
        let mut s = self.scene()?;
        self.rng(s.meta, t.take(33)?)?;
        self.report_tick(&mut t, s.clock(r))?;
        let mut tick = t.word()?;
        let live = t.word()?;
        r.put(s.meta + 8, t.word()?);
        r.put(s.meta + 9, t.word()?);
        let end = t.word()?;
        s.cast.people = t.table(ACTOR)?;
        require(
            s.cast.people.get(r, 0) == s.cast.mask.count_ones(),
            Fault::Conflict,
        )?;
        s.cast.tables[WALKERS] = t.table(4)?;
        s.cast.tables[DEBTS] = t.table(8)?;
        s.cast.tables[BANDS] = t.table(3)?;
        t.close()?;
        let mut left = self.v(TICKS) - 1;
        if live == 0 {
            tick = tick.checked_add(left).ok_or(Fault::Time)?;
            left = 0
        }
        self.set(TICKS, left);
        r.put(s.meta + 1, tick);
        if left == 0 && end != 0 {
            r.put(s.meta + 11, end);
            self.notice(6, tick, [end])?
        }
        self.partition(&s, live)?;
        if left == 0 {
            self.close_step()
        } else {
            self.clock()
        }
    }
}
