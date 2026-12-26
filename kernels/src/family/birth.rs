//! VID-05. Replaying a sealed interval starts from its opening. Each
//! case has at most two addressed decisions and one enrollment.
use super::{
    care::People,
    plan::{Event, Plan, TERM},
    *,
};
#[derive(Clone, Copy, Default)]
pub(super) struct Case {
    id: u32,
    fact: u32,
    pub carrier: u32,
    pub helpers: u32,
    pub phase: u32,
    home: u32,
    mid: u32,
    due: u32,
    finished: u32,
    decisions: [[u32; 4]; 2],
    count: usize,
}
impl Case {
    pub fn active(&self) -> bool {
        matches!(self.phase, 2 | 3)
    }
    fn decide(&mut self, l: List, key: Key, t: u32, stage: u32) -> Check<bool> {
        let mode = l.at(self.id, 6);
        if mode != 0 {
            return Ok(stage == 0 || mode == 1);
        }
        let threshold = [[5000, 2500], [9000, 7500]][stage as usize][l.at(self.id, 5) as usize];
        let addr = [0x40000001, (self.fact << 8) | (50 + stage), self.carrier, t];
        let r = key.draw(addr, 10000, 64).ok_or(Fault::Rejected)?;
        self.decisions[self.count] = [threshold, r.word, r.attempt, r.value];
        self.count += 1;
        Ok(r.value < threshold)
    }
    fn start(p: &People<'_>, l: List, key: Key, e: Event) -> Check<Self> {
        let carrier = l.at(e.i, 2);
        let mut item = Self {
            id: e.i,
            fact: e.fact,
            carrier,
            helpers: l.at(e.i, 4),
            home: p.home[carrier as usize],
            mid: NONE,
            due: NONE,
            finished: e.t,
            ..Self::default()
        };
        if p.dead & (1 << carrier) != 0 || STEPS[p.pos(carrier, e.t)?][1] != 3 {
            return Ok(item);
        }
        item.phase = 1;
        if item.decide(l, key, e.t, 0)? {
            item.phase = 2;
            item.due = e.t + TERM;
            item.finished = NONE
        }
        Ok(item)
    }
    fn write(self, c: &mut Call) -> Check {
        c.emit([
            self.fact,
            self.home,
            self.phase,
            self.mid,
            self.due,
            self.finished,
            self.count as u32,
        ])?;
        for &r in &self.decisions[..self.count] {
            c.emit(r)?
        }
        Ok(())
    }
}
#[derive(Default)]
struct Timeline {
    cases: [Case; 8],
    n: usize,
    births: [[u32; 9]; 8],
    count: usize,
}
impl Timeline {
    fn stop(&mut self, id: u32, t: u32) {
        for v in &mut self.cases[..self.n] {
            if v.carrier == id && v.active() {
                v.phase = 4;
                v.finished = t
            }
        }
    }
    fn progress(&mut self, p: &mut People<'_>, l: List, key: Key, e: Event) -> Check {
        let row = self.cases[..self.n]
            .iter_mut()
            .find(|v| v.fact == e.fact)
            .ok_or(Fault::Missing)?;
        if !row.active() {
            return Ok(());
        }
        if e.kind == 3 {
            row.phase = 3;
            row.mid = e.t;
            return Ok(());
        }
        require(row.phase == 3 && e.t == row.due, Fault::Time)?;
        row.phase = 5;
        row.finished = e.t;
        if row.decide(l, key, e.t, 1)? {
            row.phase = 6;
            self.births[self.count] = p.enroll(l, e.i, e.t)?;
            self.count += 1
        }
        Ok(())
    }
    fn apply(&mut self, p: &mut People<'_>, plan: &Plan, key: Key, e: Event) -> Check {
        match e.kind {
            0 => {
                let id = plan.losses.at(e.i, 2);
                self.stop(id, e.t);
                p.loss(id)?
            }
            1 => {
                p.relocate(plan.moves, e.i)?;
                for v in &mut self.cases[..self.n] {
                    if v.active() {
                        v.home = p.home[v.carrier as usize]
                    }
                }
            }
            2 | 3 => self.progress(p, plan.cases, key, e)?,
            _ => {
                let target = plan.cases.at(e.i, 2);
                require(
                    !self.cases[..self.n]
                        .iter()
                        .any(|v| v.carrier == target && v.active()),
                    Fault::Conflict,
                )?;
                self.cases[self.n] = Case::start(p, plan.cases, key, e)?;
                self.n += 1
            }
        }
        Ok(())
    }
    fn write(&self, c: &mut Call, p: &People<'_>, t: u32) -> Check {
        c.emit([p.next, p.dead, self.n as u32])?;
        for item in &self.cases[..self.n] {
            item.write(c)?
        }
        c.put(self.count as u32)?;
        for &b in &self.births[..self.count] {
            c.emit(b)?
        }
        p.write(c, &self.cases[..self.n], t)
    }
}
pub(super) fn run(c: &mut Call, calendar: &Calendar, key: Key, since: u32, until: u32) -> Check {
    let floor = c.next()?;
    let dead = c.next()?;
    let used = c.table(1)?;
    let mut p = People::open(c, calendar, dead, since)?;
    let plan = Plan::read(c)?;
    p.next = plan.validate(&p, since, used, floor)?;
    let mut line = Timeline::default();
    let mut prev = None;
    while let Some(e) = plan.next(prev, until) {
        line.apply(&mut p, &plan, key, e)?;
        prev = Some(e)
    }
    line.write(c, &p, until)
}
