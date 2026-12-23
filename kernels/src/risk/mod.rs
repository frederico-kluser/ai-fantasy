//! MEN-04. Each effect receives one ticket, even when several tasks
//! describe it. A stake is valued once for each distinct recipient.
mod balance;
mod conduct;
use conduct::Promise;
mod effect;
mod learn;
mod weights;
use crate::draws::Key;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use learn::Past;
use weights::Distribution;
const EMPTY: u32 = i32::MIN as u32;
const N: usize = 12;
const WAIT: u32 = 3;
const ORDER: [u32; 5] = [3, 1, 0, 4, 2];
struct Policy {
    owner: u32,
    at: u32,
    key: Key,
    cause: u32,
    speed: u32,
    paralysis: u32,
    recall: u32,
    courage: u32,
    pressure: u32,
    variant: u32,
    factor: u32,
    wait: [u32; 3],
}
impl Policy {
    fn read(c: &mut Call) -> Check<Self> {
        let (owner, at, until) = (c.next()?, c.next()?, c.next()?);
        require(
            at < until && c.next()? == owner && c.next()? == at,
            Fault::Denied,
        )?;
        let key = Key(c.next()?, c.next()?);
        let cause = c.next()?;
        require(cause < 1 << 24, Fault::Rejected)?;
        let speed = c.range(0, 10000)?;
        let paralysis = c.range(0, 10000)?;
        let recall = 1 + 15 * c.range(0, 10000)? / 10000;
        let courage = c.range(0, 10000)?;
        let pressure = c.range(0, 10000)?;
        c.range(0, 10000)?;
        let variant = c.range(0, 2)?;
        let factor = match variant {
            0 => c.range(0, 0)?,
            1 => c.range(0, 10000)?,
            _ => c.range(10000, 20000)?,
        };
        let wait = [c.next()?, c.next()?, c.next()?];
        let enabled = wait[0] > 0 && wait[1] > 0 && (-10000..0).contains(&(wait[2] as i32));
        require(wait == [0; 3] || enabled, Fault::Invalid)?;
        Ok(Self {
            owner,
            at,
            key,
            cause,
            speed,
            paralysis,
            recall,
            courage,
            pressure,
            variant,
            factor,
            wait,
        })
    }
}
#[derive(Clone, Copy)]
struct Action {
    source: u32,
    id: u32,
    goals: List,
    seconds: u32,
    money: u32,
    score: u32,
    baseline: bool,
    gates: List,
    events: [[u32; 6]; 4],
    n: usize,
    totals: [u32; 5],
    group: u32,
    weight: u32,
}
impl Action {
    fn order(&self) -> (u32, u32) {
        (ORDER[self.source as usize], self.id)
    }
    #[inline(never)]
    fn read(c: &mut Call) -> Check<Self> {
        let (source, id, goals) = (c.range(0, 4)?, c.next()?, c.table(1)?);
        require(source != WAIT || id == 0, Fault::Denied)?;
        for i in 1..goals.n {
            require(goals.at(i - 1, 0) < goals.at(i, 0), Fault::Invalid)?
        }
        let (seconds, money, score, expected) = (c.next()?, c.next()?, c.next()?, c.next()?);
        let baseline = c.range(0, 1)? != 0;
        let gates = c.table(4)?;
        for i in 0..gates.n {
            require(
                gates.at(i, 0) > 0
                    && gates.at(i, 1) > 0
                    && gates.at(i, 2) <= 10000
                    && gates.at(i, 3) <= 1,
                Fault::Denied,
            )?
        }
        let l = c.table(4)?;
        require(l.n <= 4, Fault::Denied)?;
        let mut r = Self {
            source,
            id,
            goals,
            seconds,
            money,
            score,
            baseline,
            gates,
            events: [[0; 6]; 4],
            n: l.n as usize,
            totals: [EMPTY, EMPTY, EMPTY, 0, EMPTY],
            group: NONE,
            weight: 0,
        };
        r.validate(l, expected)?;
        Ok(r)
    }
    fn validate(&mut self, l: List, expected: u32) -> Check {
        if self.score == EMPTY || l.n == 0 {
            return require(expected == self.score && l.n == 0, Fault::Denied);
        }
        let mut mass = 0;
        let mut total = 0i64;
        for i in 0..l.n {
            let [step, why, p, value] = core::array::from_fn(|k| l.at(i, k as u32));
            require(why <= 2 && (1..=10000).contains(&p), Fault::Denied)?;
            self.events[i as usize] = [step, why, p, value, value, 0];
            mass += p;
            total += i64::from(p) * i64::from(value as i32);
        }
        require(
            mass == 10000 && (total / 10000) as u32 == expected,
            Fault::Denied,
        )
    }
    fn write(&self, c: &mut Call) -> Check {
        c.emit([self.source, self.id])?;
        c.emit(self.totals)?;
        c.emit([self.group, self.weight])
    }
}
struct Panel {
    actions: [Action; N],
    n: usize,
    chosen: usize,
    stakes: List,
    history: Past,
}
impl Panel {
    #[inline(never)]
    fn fill(&mut self, c: &mut Call) -> Check {
        let actions = &mut self.actions;
        for i in 1..self.n {
            let r = Action::read(c)?;
            let mut j = i;
            while j > 0 && actions[j - 1].order() > r.order() {
                actions[j] = actions[j - 1];
                j -= 1;
            }
            require(j == 0 || r.order() != actions[j - 1].order(), Fault::Denied)?;
            actions[j] = r
        }
        self.chosen = c.range(0, self.n as u32 - 1)? as usize;
        Ok(())
    }
    #[inline(never)]
    fn evaluate(&mut self, p: &Policy, promise: &Option<Promise>) -> Check<learn::Estimate> {
        let mut selected = learn::Estimate::default();
        let mut unused = (1u32 << self.stakes.n) - 1;
        for (i, row) in self.actions[..self.n].iter_mut().enumerate() {
            let estimate = self.history.learn(row, p)?;
            row.assess(self.stakes, p, &mut unused)?;
            if i == self.chosen {
                selected = estimate
            }
        }
        if let Some(rule) = promise {
            rule.template(self.stakes, &mut unused)?
        }
        require(unused == 0, Fault::Invalid)?;
        Ok(selected)
    }
    #[inline(never)]
    fn run(c: &mut Call, conduct: bool) -> Check {
        let p = Policy::read(c)?;
        let history = Past::read(c, &p)?;
        let stakes = c.table(10)?;
        let n = c.range(1, N as u32)? as usize;
        let mut panel = Self {
            actions: [Action::read(c)?; N],
            n,
            chosen: 0,
            stakes,
            history,
        };
        panel.fill(c)?;
        let promise = if conduct {
            Some(Promise::read(c, &p)?)
        } else {
            None
        };
        let details = panel.evaluate(&p, &promise)?;
        panel.distribute(&p, c, promise)?;
        c.put(panel.n as u32)?;
        for row in &panel.actions[..panel.n] {
            row.write(c)?
        }
        if conduct {
            return Ok(());
        }
        details.write(c)?;
        panel.actions[panel.chosen].branches(c, panel.stakes)
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Risk | Rule::Conduct => Panel::run(c, code == Rule::Conduct),
        Rule::Weigh => weights::weigh(c),
        Rule::Fallback => {
            let n = c.range(1, 1 << 31)?;
            c.put(weights::scale(n))
        }
        _ => Err(Fault::Unknown),
    }
}
