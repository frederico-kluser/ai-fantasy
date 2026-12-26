//! Evidence accumulates only while the tendency remains strong with a
//! stable sign. Every contribution is added before clamping the signal.
use crate::conduct::{ABSENT, Conduct};
use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
};
#[derive(Default, Clone, Copy)]
struct Evidence {
    acts: u32,
    slices: u32,
    last: u32,
}
type Signals = [i32; 10];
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
