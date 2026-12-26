//! A step block may include logs, private traces and an exact cut.
//! Draws arrive in execution order. Events are held until the last tick
//! so that every block has the same canonical order as the legacy journal.
use super::*;
const DETAIL: u32 = LOG_END - 4096;
impl Script {
    pub fn logged(self) -> bool {
        self.v(FLAGS) & 1 != 0
    }
    pub fn detailed(self) -> bool {
        self.v(FLAGS) & 2 != 0
    }
    pub fn start(self, scene: &Scene, turn: Span) -> Check {
        let tick = scene.clock(self.0);
        self.set(START_TIME, tick);
        let mut w = self.out();
        self.set(BLOCK, w.at);
        if self.witness() {
            self.showing(tick, turn, &mut w)?
        } else {
            w.emit([0, tick, 0, self.v(ROUTE), 0, 0])?
        }
        if self.logged() {
            w.put(0)?
        }
        self.set(OUT, w.at);
        self.0.put(LOG, 0);
        self.set(EVENTS, LOG + 1);
        let mut detail = self.reserve(DETAIL, LOG_END - DETAIL);
        if self.detailed() {
            if !self.witness() {
                detail.copy(turn)?;
            }
            detail.put(0)?;
        }
        self.set(TRACE, detail.at);
        Ok(())
    }
    pub fn trace(self) -> Tape {
        Tape {
            r: self.0,
            at: self.v(TRACE) - 1,
            end: LOG_END,
        }
    }
    pub fn draws(self, data: Span) -> Check {
        if !self.logged() {
            return Ok(());
        }
        let mut w = self.out();
        w.copy(data.data())?;
        let count = self.v(BLOCK) + 6;
        self.0.put(count, self.0.get(count) + data.get(self.0, 0));
        self.set(OUT, w.at);
        Ok(())
    }
    pub fn event(self, kind: u32, tick: u32) -> Check<Tape> {
        let mut w = Tape {
            r: self.0,
            at: self.v(EVENTS),
            end: DETAIL,
        };
        w.emit([0, kind, tick])?;
        Ok(w)
    }
    pub fn append(self, w: Tape) {
        w.seal(self.v(EVENTS));
        self.set(EVENTS, w.at);
        self.0.put(LOG, self.0.get(LOG) + 1)
    }
    pub fn notice<const N: usize>(self, kind: u32, tick: u32, data: [u32; N]) -> Check {
        if self.logged() {
            let mut w = self.event(kind, tick)?;
            w.emit(data)?;
            self.append(w)
        }
        Ok(())
    }
    fn packet(self, w: &mut Tape) -> Check {
        w.packet(self.section(STATE))?;
        w.packet(self.section(INACTIVE))
    }
    fn complete_block(self, scene: &Scene, w: &mut Tape) -> Check {
        let r = self.0;
        if self.witness() {
            return self.project(scene, w, Span::new(DETAIL, self.v(TRACE) - DETAIL));
        }
        let at = self.v(BLOCK);
        r.put(at + 2, scene.clock(r));
        r.put(at + 4, r.get(scene.meta + 10));
        r.put(at + 5, r.get(scene.meta + 11));
        if self.logged() {
            w.copy(Span::new(LOG, self.v(EVENTS) - LOG))?
        }
        if self.detailed() {
            w.copy(Span::new(DETAIL, self.v(TRACE) - DETAIL))?
        }
        if self.v(FLAGS) & 4 != 0 {
            self.packet(w)?
        }
        if self.meeting() {
            self.minute_log(w)?
        }
        self.mark(w)?;
        w.seal(at);
        Ok(())
    }
    #[inline(never)]
    pub fn complete_entry(self) -> Check {
        let scene = self.scene()?;
        let mut w = self.out();
        self.complete_block(&scene, &mut w)?;
        let n = self.v(NEXT) + 1;
        self.set(NEXT, n);
        self.set(OUT, w.at);
        if n < self.v(STEPS) {
            return self.input();
        }
        self.complete_run(w, n)
    }
    pub fn complete_run(self, mut w: Tape, n: u32) -> Check {
        if !self.witness() {
            self.packet(&mut w)?;
        }
        if self.meeting() {
            self.continuation(&mut w)?
        }
        self.0.put(self.v(COUNT), n);
        self.0.put(STATUS, 0);
        self.0.put(STATUS + 1, w.at - OUTPUT);
        self.0.put(HEADER, 0);
        Ok(())
    }
}
