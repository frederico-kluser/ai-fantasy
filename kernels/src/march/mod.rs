//! The sequence within a social tick is observable. Every position is
//! settled before reading peers. A departing creditor can still be
//! affected by an earlier expiration, never by their own departure.
mod close;
use crate::{
    campaign,
    changes::single,
    people::bp,
    pulse,
    rules::{Call, Check, Fault, NONE, Rule, require},
    scene::{Scene, Theatre},
    space,
};

struct Ending {
    s: Scene,
    gone: u32,
    events: u32,
}
impl Ending {
    fn new(s: Scene) -> Self {
        let mut gone = 0;
        for id in s.ids() {
            let p = s.actor(id).cell();
            if s.turns.leaving & (1 << id) != 0 && s.now.stage.g.cell(p) & 8 != 0 {
                gone |= 1 << id
            }
        }
        Self { s, gone, events: 0 }
    }
    fn expired(&self, j: u32) -> bool {
        self.s.turns.tick.saturating_sub(self.s.book.debts.at(j, 6)) >= 12
    }
    fn involved(&self, j: u32) -> bool {
        let t = self.s.book.debts;
        self.gone & ((1 << t.at(j, 0)) | (1 << t.at(j, 1))) != 0
    }
    #[inline(never)]
    fn ignore(&mut self, c: &mut Call, j: u32, gone: u32) -> Check {
        let t = self.s.book.debts;
        let (who, to) = (t.at(j, 1), t.at(j, 0));
        if !self.s.here(who) || gone & (1 << who) != 0 {
            return Ok(());
        }
        self.events += 1;
        let a = self.s.actor(who);
        let anger = bp(400, 10000 + a.effective(2) / 2);
        c.emit([0, who, t.at(j, 2), 3])?;
        single(c, a, NONE, 3, anger)?;
        single(c, a, to, 12, -200)?;
        single(c, a, NONE, 26, 800)
    }
    fn settle(&mut self, c: &mut Call) -> Check {
        let at = c.reserve(1)?;
        let s = self.s;
        for i in 0..s.book.debts.n {
            if self.expired(i) {
                self.ignore(c, i, 0)?
            }
        }
        for id in s.ids().filter(|&id| self.gone & (1 << id) != 0) {
            let a = s.actor(id);
            c.emit([1, id, a.cell()])?;
            self.events += 1;
            campaign::reset(a);
        }
        for i in 0..s.book.debts.n {
            if self.involved(i) && !self.expired(i) {
                self.ignore(c, i, self.gone)?
            }
        }
        c.fill(at, self.events);
        self.publish(c)
    }
}
pub(crate) fn apply(op: Rule, c: &mut Call) -> Check {
    require(op == Rule::Tick, Fault::Unknown)?;
    let mut b = Theatre::moment(c)?;
    require(b.state.turns.tick < NONE - 1, Fault::Time)?;
    let walked = space::step(b.state)?;
    let s = b.state;
    let id = c.team().lane;
    let pending = if s.here(id) {
        s.actor(id).outstanding(s.live)
    } else {
        0
    };
    pulse::advance(c, &mut b, walked)?;
    if s.here(id) {
        let completed = pending & !s.actor(id).outstanding(s.live);
        s.put(512 + id, ((completed != 0) as u32) << id);
    }
    c.team().sync();
    if c.team().lane != 0 {
        return Ok(());
    }
    for i in s.ids() {
        b.state.turns.goals |= s.get(512 + i)
    }
    Ending::new(b.state).settle(c)
}
