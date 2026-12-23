//! Coercion and approval can produce identical public gestures.
use super::*;
use assessment::View;

struct Decision {
    act: u32,
    view: View,
    eyes: Index,
    relevant: Index,
    pressure: i32,
    score: i32,
    choice: u32,
    cause: u32,
}
fn action(score: i32) -> u32 {
    match score.cmp(&0) {
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
        core::cmp::Ordering::Less => 2,
    }
}
fn cause(open: bool, taken: u32, base: i32, approval: i32) -> u32 {
    if !open {
        4
    } else if taken == 0 {
        3
    } else if taken != action(base) {
        1
    } else if taken != action(approval) {
        0
    } else {
        2
    }
}
impl Scope {
    fn audience(&self, act: u32) -> Check<Index> {
        let mut eyes = Index::new();
        let at = self.occasions.at(act, 1);
        if !self.active(self.who, at) {
            return Ok(eyes);
        }
        let meeting = self.occasions.at(act, 3);
        let t = self.meetings;
        let mut here = false;
        for j in 0..t.n {
            if t.at(j, 0) != meeting || t.at(j, 1) > at || at >= t.at(j, 2) {
                continue;
            }
            let id = t.at(j, 3);
            if id == self.who {
                here = true
            } else if self.active(id, at) {
                eyes.insert(id, |_| 0)?
            }
        }
        if !here {
            eyes.n = 0
        }
        Ok(eyes)
    }
    fn consent(&self, i: u32, eyes: &Index) -> Check<bool> {
        let other = self.occasions.at(i, 4);
        if other == NONE {
            return Ok(eyes.n > 0);
        }
        if !eyes.ordered().contains(&other) {
            return Ok(false);
        }
        let at = self.occasions.at(i, 1);
        let a = self.link(self.who, other, at)?;
        let b = self.link(other, self.who, at)?;
        Ok(self.links.at(a, 5) == 1 && self.links.at(b, 5) == 1)
    }
    fn resolve(&self, act: u32, notes: &Index) -> Check<Decision> {
        let t = self.occasions;
        let p = find(self.practices, t.at(act, 2)).ok_or(Fault::Conflict)?;
        let view = self.assess(p, t.at(act, 1))?;
        let eyes = self.audience(act)?;
        let open = self.consent(act, &eyes)? && view.example.is_some();
        let (relevant, pressure) = self.pressures(notes, act, &eyes)?;
        let base = view.approval + view.influence;
        let score = base + pressure;
        let choice = if open { action(score) } else { 0 };
        let cause = cause(open, choice, base, view.approval);
        Ok(Decision {
            act,
            view,
            eyes,
            relevant,
            pressure,
            score,
            choice,
            cause,
        })
    }
    fn private(&self, c: &mut Call, d: &Decision) -> Check {
        let v = |k| self.occasions.at(d.act, k);
        c.emit([
            1,
            v(0),
            v(1),
            v(2),
            v(3),
            v(4),
            d.view.approval as u32,
            d.view.influence as u32,
            d.pressure as u32,
            d.score as u32,
            d.choice,
            d.cause,
        ])?;
        d.eyes.emit(c)?;
        self.trace(c, &d.view)?;
        c.put(d.relevant.n as u32)?;
        for &j in d.relevant.ordered() {
            self.notice(c, j)?;
            let expected = self.expected(j)?;
            c.put(if d.choice == 0 {
                0
            } else if d.choice == expected {
                1
            } else {
                2
            })?
        }
        Ok(())
    }
    pub(super) fn decide(
        &self,
        c: &mut Call,
        i: u32,
        notes: &Index,
        reader: Option<(u32, u32)>,
    ) -> Check {
        let d = self.resolve(i, notes)?;
        let Some((observer, when)) = reader else {
            return self.private(c, &d);
        };
        let v = |k| self.occasions.at(i, k);
        if d.choice != 0 && v(1) <= when && d.eyes.ordered().contains(&observer) {
            c.emit([1, self.who, v(1), v(3), v(2), d.choice])?
        }
        Ok(())
    }
}
