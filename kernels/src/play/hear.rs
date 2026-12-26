//! Bind the perceived listeners to the same reply, appraisal and fact.
//! Direct hearers alone affect the pace. All perspectives can be recorded.
use super::*;
pub(super) struct Heard {
    pub ticks: u32,
    pub interrupted: u32,
    answered: u32,
    pub views: Span,
    pub new_debts: Span,
    pub pending: Span,
}
impl Heard {
    pub fn read(s: Script) -> Check<Self> {
        let mut t = s.section(CONTACT).read(s.0);
        let event = Self {
            ticks: t.word()?,
            interrupted: t.word()?,
            answered: t.word()?,
            views: t.table(7)?,
            new_debts: t.table(8)?,
            pending: t.table(1)?,
        };
        t.table(2)?;
        t.table(1)?;
        t.table(2)?;
        t.close()?;
        Ok(event)
    }
    fn band(&self, s: Script, cast: &Cast) -> Check<u32> {
        if s.v(ROUTE) != 4 || self.answered == NONE {
            return Ok(NONE);
        }
        let fact = cast.tables[DEBTS].item(self.answered, 8)?.get(s.0, 2);
        let matches = |band: &Span| band.get(s.0, 0) == fact && band.get(s.0, 1) == s.v(SPEAKER);
        Ok(cast.tables[BANDS]
            .rows(3)
            .find(matches)
            .map_or(NONE, |b| b.get(s.0, 2)))
    }
    pub fn audience(&self, w: &mut Tape, with_tone: bool) -> Check {
        let r = w.r;
        w.put(self.views.get(r, 0))?;
        for v in self.views.rows(7) {
            w.copy(v.part(0, 2)?)?;
            if with_tone {
                w.put(v.get(r, 4))?
            }
        }
        Ok(())
    }
    fn direct(&self, r: Row) -> u32 {
        self.views
            .rows(7)
            .filter(|v| v.get(r, 1) == 0)
            .fold(0, |mask, v| mask | (1 << v.get(r, 0)))
    }
}
pub(super) struct Impact {
    band: u32,
    offenders: u32,
    weights: Span,
    pub actual: Span,
    pub deltas: Span,
    people: Span,
}
impl Impact {
    pub fn read(s: Script) -> Check<Self> {
        let mut t = s.section(CHANGES).read(s.0);
        let band = t.word()?;
        let offenders = t.word()?;
        let weights = t.table(2)?;
        t.table(2)?;
        let value = Self {
            band,
            offenders,
            weights,
            actual: t.table(2)?,
            deltas: t.table(5)?,
            people: t.table(ACTOR)?,
        };
        t.close()?;
        Ok(value)
    }
}
impl Script {
    pub fn heard(self, mut t: Tape) -> Check {
        let s = self.scene()?;
        self.rng(s.meta, t.take(33)?)?;
        self.draws(t.table(12)?)?;
        require(t.rest().n <= 8192, Fault::Capacity)?;
        self.save(CONTACT, OPTIONS, t.rest())?;
        let contact = Heard::read(self)?;
        let mut c = self.action(Rule::Reaction)?;
        c.put(contact.band(self, &s.cast)?)?;
        contact.audience(&mut c, true)?;
        self.issue(c)
    }
    pub fn appraised(self, t: Tape) -> Check {
        self.save(CHANGES, GRADES, t.rest())?;
        let impact = Impact::read(self)?;
        let mut c = self.action(Rule::Heading)?;
        c.put(Heard::read(self)?.direct(self.0))?;
        c.copy(impact.actual)?;
        self.issue(c)
    }
    fn post_action(self, people: Span) -> Check<Tape> {
        let s = self.scene()?;
        let mut c = self.command(Rule::Remember);
        require(people.n == s.cast.people.n, Fault::Conflict)?;
        self.transfer(&mut c, s.head())?;
        c.put(s.cast.mask)?;
        self.transfer(&mut c, people)?;
        let from = s.cast.tables[0].at;
        self.transfer(&mut c, Span::new(from, s.cast.end() - from))?;
        self.label(&mut c)?;
        Ok(c)
    }
    pub fn directed(self, t: Tape) -> Check {
        let at = OPTIONS + 8192;
        let mut plan = self.reserve(at, 1024);
        plan.copy(t.rest())?;
        self.keep(HEADING, plan.since(at));
        let a = Impact::read(self)?;
        let mut c = self.post_action(a.people)?;
        c.emit([a.band, a.offenders, NONE])?;
        Heard::read(self)?.audience(&mut c, false)?;
        c.copy(a.weights)?;
        self.issue(c)
    }
}
