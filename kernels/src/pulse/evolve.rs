//! Evidence accumulates only while the tendency remains strong with a
//! stable sign. Every contribution is added before clamping the signal.
use crate::{
    people::*,
    rules::{Call, Check, Fault, List, NONE, require},
};
const ABSENT: i32 = -10001;
#[derive(Default, Clone, Copy)]
struct Evidence {
    acts: u32,
    slices: u32,
    last: u32,
}
type Signals = [i32; 10];
#[derive(Clone, Copy)]
struct Conduct {
    act: u32,
    tone: u32,
    object: u32,
    flags: u32,
    fear: u32,
    anger: u32,
    threat: u32,
    given: i32,
    received: i32,
}
impl Conduct {
    fn read(t: List, i: u32) -> Check<Self> {
        let x = |j| t.at(i, j);
        let object = x(3);
        require(
            x(1) < 20 && x(2) < 6 && (object == NONE || object < 9),
            Fault::Range,
        )?;
        require(
            x(4) < 32 && x(5) <= 10000 && x(6) <= 10000 && x(7) <= 10000,
            Fault::Range,
        )?;
        Ok(Self {
            act: x(1),
            tone: x(2),
            object,
            flags: x(4),
            fear: x(5),
            anger: x(6),
            threat: x(7),
            given: x(8) as i32,
            received: x(9) as i32,
        })
    }
    fn baseline(self, v: &mut Signals) {
        match (self.act, self.tone) {
            (6 | 10, 5) => {
                v[2] = 10000;
                v[0] = 5000;
                v[5] = -5000
            }
            (5, 2) => v[8] = 10000,
            (4 | 19, 3) => v[9] = 10000,
            (8, _) if self.object == 8 => v[9] = 10000,
            (9, _) => {
                v[6] = -10000;
                v[5] = 5000
            }
            (12, 5) => {
                v[6] = 5000;
                v[2] = 5000
            }
            (0 | 1, 0) => {
                v[3] = 5000;
                v[5] = 5000
            }
            (8, _) if self.object == 0 => v[5] = 10000,
            _ => (),
        }
    }
    fn signals(self) -> Signals {
        let mut v = [ABSENT; 10];
        self.baseline(&mut v);
        let mut add = |k: usize, increment: i32| {
            v[k] = bipolar(if v[k] == ABSENT {
                increment
            } else {
                v[k] + increment
            })
        };
        if self.flags & 1 != 0 {
            add(7, -10000)
        }
        if self.flags & 4 != 0 {
            add(7, -5000);
            add(5, -5000)
        }
        if self.avoids() {
            add(3, -5000);
            add(0, -5000)
        }
        if self.flags & 8 != 0 {
            add(4, -5000)
        }
        if self.control() {
            add(4, 10000)
        }
        if matches!(self.act, 13 | 18) && self.threat >= 6000 {
            add(0, -10000)
        }
        v
    }
    fn avoids(self) -> bool {
        (self.act == 14 && self.flags & 2 != 0) || (self.act == 17 && self.fear >= 5000)
    }
    fn control(self) -> bool {
        self.tone != 5
            && self.anger >= 7000
            && self.flags & 16 != 0
            && self.given >= 0
            && self.received <= -2
    }
}
impl Evidence {
    fn empty() -> Self {
        Self {
            acts: 0,
            slices: 0,
            last: NONE,
        }
    }
    fn track(&mut self, prior: i32, next: i32, slice: u32) -> Check {
        if next.abs() < 6000 || prior.signum() != next.signum() {
            *self = Self::empty();
        } else {
            self.acts = self.acts.checked_add(1).ok_or(Fault::Range)?;
            if self.last != slice {
                self.slices = self.slices.checked_add(1).ok_or(Fault::Range)?;
                self.last = slice
            }
        }
        Ok(())
    }
}
fn ten(c: &mut Call) -> Check<Signals> {
    let mut v = [0; 10];
    for i in &mut v {
        *i = signed(c)?
    }
    Ok(v)
}
pub(super) fn run(c: &mut Call) -> Check {
    let (mut traits, mut tendencies, shifts) = (ten(c)?, ten(c)?, ten(c)?);
    let mut evidence = [Evidence::empty(); 10];
    for e in &mut evidence {
        *e = Evidence {
            acts: c.next()?,
            slices: c.next()?,
            last: c.next()?,
        };
        require(
            e.slices <= e.acts && (e.slices == 0) == (e.last == NONE),
            Fault::Invalid,
        )?
    }
    let t = c.table(10)?;
    for i in 0..t.n {
        let slice = t.at(i, 0);
        require(slice != NONE, Fault::Range)?;
        let signals = Conduct::read(t, i)?.signals();
        for (k, signal) in signals.into_iter().enumerate() {
            let before = tendencies[k];
            if signal != ABSENT {
                tendencies[k] = mix(before, signal, 1000)
            }
            evidence[k].track(before, tendencies[k], slice)?;
            c.put(signal as u32)?
        }
    }
    for (i, e) in evidence.iter_mut().enumerate() {
        if e.acts >= 30 && e.slices >= 2 {
            traits[i] = bipolar(traits[i] + 500 * tendencies[i].signum());
            *e = Evidence::empty()
        }
    }
    c.emit(traits.map(|x| x as u32))?;
    c.emit(tendencies.map(|x| x as u32))?;
    for e in evidence {
        c.emit([e.acts, e.slices, e.last])?
    }
    c.emit(baselines(&traits, &shifts).map(|x| x as u32))
}
