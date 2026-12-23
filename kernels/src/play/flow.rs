//! A transfer is atomic. An invalid later instruction rolls back all prior
//! steps. Manual waiting is a real result and consumes no simulated time.
use super::*;
impl Script {
    pub fn open(self) -> Check {
        let r = self.0;
        let op = Rule::decode(r.arg(0)).ok_or(Fault::Unknown)?;
        require(op.mode() == Mode::Play, Fault::Unknown)?;
        let n = r.arg(1);
        require(n <= Mode::Play.inputs() as u32 - 2, Fault::Invalid)?;
        let mut src = self.reserve(FENCE as u32 + 2, n);
        let flags = src.word()?;
        let steps = src.word()?;
        let from_seed = self.options(op, flags, steps)?;
        self.set(STEPS, steps);
        self.set(CURSOR, src.at);
        for _ in 0..steps {
            src.sized()?;
        }
        self.set(INPUT_END, src.at);
        if from_seed {
            let mut c = self.command(if op == Rule::Series {
                Rule::Recast
            } else {
                Rule::Create
            });
            c.copy(src.rest())?;
            return self.issue(c);
        }
        self.save(STATE, A, src.sized()?)?;
        self.save(INACTIVE, ASIDE, src.sized()?)?;
        if self.meeting() {
            self.arrange(&mut src)?
        }
        src.close()?;
        require(
            self.scene()?.cast.mask & self.inactive()?.mask == 0,
            Fault::Conflict,
        )?;
        self.set(COUNT, OUTPUT);
        self.set(OUT, OUTPUT + 1);
        self.input()
    }
    #[inline(never)]
    pub fn generated_cast(self, mut receipt: Tape) -> Check {
        let draws = receipt.table(12)?;
        let active = receipt.sized()?;
        let hidden = receipt.sized()?;
        receipt.close()?;
        // The cast output overlaps the next module's larger input area.
        // Copy all live spans now, before issuing any deferred transfers.
        self.save(STATE, A, active)?;
        self.save(INACTIVE, ASIDE, hidden)?;
        let mut w = self.reserve(OUTPUT, HEAP - OUTPUT);
        if self.logged() {
            w.copy(draws)?
        }
        if self.v(FLAGS) & 4 != 0 {
            w.packet(active)?;
            w.packet(hidden)?
        }
        self.mark(&mut w)?;
        self.set(COUNT, w.room(1)?);
        if self.v(STEPS) == 0 {
            return self.complete_run(w, 0);
        }
        self.set(OUT, w.at);
        self.input()
    }
    pub fn input(self) -> Check {
        let mut src = Tape {
            r: self.0,
            at: self.v(CURSOR),
            end: self.v(INPUT_END),
        };
        let input = src.sized()?;
        require(input.n > 0, Fault::Invalid)?;
        if self.continued() {
            return self.resume(input);
        }
        self.set(ASK, (input.get(self.0, 0) == 2) as u32);
        self.set(CURSOR, src.at);
        let mut c = self.begin(Rule::Begin)?;
        c.copy(input)?;
        self.issue(c)
    }
    fn route(self, t: &mut Tape) -> Check {
        let route = t.word()?;
        let id = t.word()?;
        require(route <= 4 && (id < 8 || route == 1), Fault::Invalid)?;
        self.set(ROUTE, route);
        self.set(SPEAKER, id);
        self.set(INTERRUPT, t.word()?);
        Ok(())
    }
    fn control(self, s: &mut Scene, t: &mut Tape) -> Check {
        let r = self.0;
        let m = s.meta;
        r.put(m + 5, t.word()?);
        r.put(m + 46, t.word()?);
        if self.v(ASK) != 0 && r.get(m + 10) == 0 {
            r.put(m + 7, r.get(m + 4))
        }
        if self.v(ROUTE) == 2 {
            r.put(m + 8, r.get(m + 8) | (1 << self.v(SPEAKER)));
        }
        let wait = if self.v(ROUTE) == 0 {
            self.v(INTERRUPT) + 1
        } else {
            0
        };
        r.put(m + 10, wait);
        s.selectors = t.table(4)?;
        Ok(())
    }
    #[inline(never)]
    pub fn entered(self, mut t: Tape) -> Check {
        self.route(&mut t)?;
        let mut s = self.scene()?;
        self.control(&mut s, &mut t)?;
        let draws = t.table(12)?;
        if matches!(self.v(ROUTE), 2 | 3) {
            self.reserve(LABEL, 11).copy(t.take(11)?)?
        }
        self.rng(s.meta, t.take(33)?)?;
        self.start(&s, t.table(8)?)?;
        t.close()?;
        self.draws(draws)?;
        s.publish(self)?;
        match self.v(ROUTE) {
            0 => self.occupation(true),
            1 => self.silence(),
            2 | 3 => self.validate(),
            _ => self.reply(),
        }
    }
    fn silence(self) -> Check {
        let s = self.scene()?;
        let quiet = self.0.get(s.meta + 6) + 1;
        require(quiet != NONE, Fault::Time)?;
        self.0.put(s.meta + 6, quiet);
        self.notice(5, s.clock(self.0), [quiet])?;
        self.set(TICKS, 1);
        self.set(FOCUS, 0);
        self.set(LYING, 0);
        self.occupation(false)
    }
    pub fn validate(self) -> Check {
        let mut c = self.action(Rule::Legality)?;
        let mask = self.0.get(LABEL + 2);
        let targets = if mask == NONE { 0 } else { mask };
        require(targets <= 255, Fault::Range)?;
        c.put(targets.count_ones())?;
        for id in 0..8 {
            if targets & (1 << id) != 0 {
                c.put(id)?
            }
        }
        self.issue(c)
    }
    pub fn legal(self, mut t: Tape) -> Check {
        require(t.word()? == NONE, Fault::Denied)?;
        self.issue(self.action(Rule::Hearing)?)
    }
    fn reply(self) -> Check {
        let mut c = self.begin(Rule::Reply)?;
        c.emit([self.v(SPEAKER), 0, 0])?;
        self.issue(c)
    }
}
