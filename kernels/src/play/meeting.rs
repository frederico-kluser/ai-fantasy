//! One absolute village clock surrounds the scene. The archive receives
//! the decision once, even when the body ticks are resumed separately.
//! This command cannot request a decision trace, so its private scratch
//! occupies only the otherwise unused end of the trace page.
use super::*;

const BASE: u32 = LOG_END - 2752;
const NOW: u32 = BASE + 10;
const FACT: u32 = BASE + 12;
const DUE: u32 = BASE + 14;
const PAST_EVENTS: u32 = BASE + 32;
const INBOX: u32 = BASE + 700;
const TIMES: u32 = BASE + 1030;
const ARCHIVE: u32 = BASE + 1400;
const PERIOD: u32 = 36;
const RECEIPTS: u32 = 38;
const NOMINAL: u32 = 40;
const _: () = assert!(BASE >= LOG_END - 4096 && ARCHIVE + 1072 <= LOG_END);

fn bounded(t: &mut Tape, capacity: u32) -> Check<Span> {
    require(t.at < t.end, Fault::Invalid)?;
    require(t.r.get(t.at) <= capacity, Fault::Capacity)?;
    t.table(5)
}
fn events(r: Row, start: u32) -> Span {
    Span::new(start, 1 + 5 * r.get(start))
}
fn plus(at: u32, n: u32) -> Check<u32> {
    at.checked_add(n * 5)
        .filter(|&t| t < NONE)
        .ok_or(Fault::Time)
}

impl Script {
    pub fn meeting(self) -> bool {
        self.0.arg(0) == Rule::Confer as u32
    }
    pub fn continued(self) -> bool {
        self.meeting() && self.0.arg(2) == 2
    }
    fn pause(self) -> bool {
        self.0.arg(2) == 1 && self.v(NEXT) + 1 == self.v(STEPS)
    }

    #[inline(never)]
    pub fn arrange(self, src: &mut Tape) -> Check {
        self.reserve(BASE, 19).copy(src.take(19)?)?;
        self.reserve(PAST_EVENTS, 641).copy(bounded(src, 128)?)?;
        self.reserve(INBOX, 321).copy(bounded(src, 64)?)?;
        let r = self.0;
        let s = self.scene()?;
        let n = r.get(BASE + 6).count_ones();
        require((1..=8).contains(&n), Fault::Conflict)?;
        let cast = (1 << n) - 1;
        require(s.cast.mask & !cast == 0, Fault::Conflict)?;
        require(s.clock(r) != 0 || s.cast.mask == cast, Fault::Conflict)?;
        require(r.get(s.meta + 11) == 0, Fault::Rejected)?;
        self.pending(s.cast.mask)
    }
    fn pending(self, live: u32) -> Check {
        let r = self.0;
        let ticks = r.get(DUE + 2);
        let route = r.get(DUE + 1);
        let mask = r.get(DUE + 3) | r.get(DUE + 4);
        require(ticks <= 6, Fault::Range)?;
        require(plus(r.get(NOW), ticks)? == r.get(DUE), Fault::Time)?;
        require(self.continued() == (ticks > 0), Fault::Invalid)?;
        if ticks == 0 {
            return require(route == 0 && mask == 0, Fault::Invalid);
        }
        require((1..=4).contains(&route), Fault::Invalid)?;
        require(route != 1 || (mask == 0 && ticks == 1), Fault::Conflict)?;
        require(mask & !live == 0, Fault::Conflict)
    }
    pub fn resume(self, input: Span) -> Check {
        let r = self.0;
        require(input.n == 1 && input.get(r, 0) == 6, Fault::Invalid)?;
        let scene = self.scene()?;
        require(r.get(scene.meta + 10) == 0, Fault::Conflict)?;
        self.set(ROUTE, r.get(DUE + 1));
        self.set(TICKS, r.get(DUE + 2));
        self.set(FOCUS, r.get(DUE + 3));
        self.set(LYING, r.get(DUE + 4));
        self.start(&scene, Span::default())?;
        self.window()
    }
    pub fn occupation(self, wait: bool) -> Check {
        if !self.meeting() {
            return if wait {
                self.close_step()
            } else {
                self.clock()
            };
        }
        if wait {
            self.set(TICKS, 0);
            self.set(FOCUS, 0);
            self.set(LYING, 0);
        }
        self.window()
    }
    fn window(self) -> Check {
        let ticks = self.v(TICKS);
        self.set(NOMINAL, ticks);
        let mut w = self.command(Rule::Window);
        w.copy(Span::new(NOW, 2))?;
        w.put(if self.pause() { 0 } else { ticks })?;
        self.transfer(&mut w, events(self.0, PAST_EVENTS))?;
        self.transfer(&mut w, events(self.0, INBOX))?;
        self.issue(w)
    }
    fn save_clock(self, head: Span) -> Check {
        let r = self.0;
        let now = head.get(r, 1);
        r.put(NOW, now);
        r.put(NOW + 1, head.get(r, 2));
        let mut w = self.reserve(DUE, 5);
        let ticks = self.v(NOMINAL);
        if self.pause() && ticks > 0 {
            w.emit([
                plus(now, ticks)?,
                self.v(ROUTE),
                ticks,
                self.v(FOCUS),
                self.v(LYING),
            ])
        } else {
            w.emit([now, 0, 0, 0, 0])
        }
    }
    #[inline(never)]
    pub fn scheduled(self, mut t: Tape) -> Check {
        let header = t.take(6)?;
        let applied = bounded(&mut t, 64)?;
        let mut period = self.reserve(TIMES, 327);
        period.copy(t.since(header.at))?;
        self.keep(PERIOD, period.since(TIMES));
        self.reserve(INBOX, 321).copy(bounded(&mut t, 64)?)?;
        t.close()?;
        let old = events(self.0, PAST_EVENTS);
        let mut history = self.reserve(PAST_EVENTS + old.n, 641 - old.n);
        history.copy(applied.data())?;
        self.0.put(PAST_EVENTS, (history.at - PAST_EVENTS - 1) / 5);
        self.save_clock(header)?;
        let ticks = header.get(self.0, 3);
        self.set(TICKS, ticks);
        if ticks > 0 {
            return self.clock();
        }
        if header.get(self.0, 4) > 0 {
            self.stopped()?
        }
        self.close_step()
    }
    fn stopped(self) -> Check {
        let r = self.0;
        let s = self.scene()?;
        let end = if s.cast.mask.count_ones() <= 1 {
            1
        } else {
            2 * (r.get(s.meta + 6) >= 60) as u32
        };
        if end != 0 {
            r.put(s.meta + 11, end);
            self.notice(6, s.clock(r), [end])?
        }
        Ok(())
    }
    pub fn close_step(self) -> Check {
        if !self.meeting() {
            return self.complete_entry();
        }
        let mut w = self.command(Rule::Minutes);
        w.copy(Span::new(BASE, 10))?;
        w.copy(Span::new(FACT, 2))?;
        w.put(self.v(START_TIME))?;
        self.transfer(&mut w, self.section(PERIOD))?;
        self.transfer(&mut w, Span::new(LOG, self.v(EVENTS) - LOG))?;
        self.issue(w)
    }
    pub fn deposited(self, t: Tape) -> Check {
        let src = t.rest();
        self.reserve(FACT, 2).copy(src.part(0, 2)?)?;
        self.reserve(ARCHIVE, LOG_END - ARCHIVE).copy(src)?;
        self.keep(RECEIPTS, Span::new(ARCHIVE, src.n));
        self.complete_entry()
    }
    pub fn minute_log(self, w: &mut Tape) -> Check {
        w.emit([self.v(NOMINAL), self.v(FOCUS), self.v(LYING)])?;
        w.copy(self.section(PERIOD))?;
        w.copy(self.section(RECEIPTS))
    }
    pub fn continuation(self, w: &mut Tape) -> Check {
        w.copy(Span::new(BASE, 19))?;
        w.copy(events(self.0, PAST_EVENTS))?;
        w.copy(events(self.0, INBOX))
    }
}
