//! A promise needs an exchange heard in both directions. A request
//! for a promise cannot open one without the corresponding offer.
use super::Note;
use crate::{
    people::AXIS,
    rules::{Call, Check, Fault, NONE, require},
    scene::Scene,
};

type Contract = [u32; 7];
#[derive(Default)]
pub(super) struct Pledge(Option<Contract>);

fn active(s: Scene, from: u32, to: u32) -> Option<Contract> {
    let t = s.book.commitments;
    for j in 0..t.n {
        let x = |k| t.at(j, k);
        let parties = x(0) == to && x(3) == from && x(4) == to;
        if parties && x(6) == 0 && x(5) >= s.turns.slice {
            return Some(core::array::from_fn(|k| x(1 + k as u32)));
        }
    }
    None
}
fn free(s: Scene, id: u32) -> bool {
    let t = s.book.commitments;
    (0..t.n)
        .filter(|&i| t.at(i, 0) == id && t.at(i, 6) == 0)
        .count()
        < 12
}

impl Note {
    fn source(&self) -> Option<u32> {
        let s = self.s;
        let j = self.label.answered(s, self.id);
        if j == NONE {
            return None;
        }
        let i = s.book.index(s.book.debts.at(j, 2));
        let f = s.book.facts;
        if i == NONE || f.at(i, 1) == NONE {
            return None;
        }
        let speaker = f.at(i, 2);
        if f.at(i, 8) == NONE || f.at(i, 8) & (1 << self.id) == 0 {
            return None;
        }
        if self.label.specified(speaker) && self.view[speaker as usize] == 0 {
            Some(i)
        } else {
            None
        }
    }
    #[inline(never)]
    pub(super) fn pledge(&self) -> Check<Pledge> {
        let Some(i) = self.source() else {
            return Ok(Pledge(None));
        };
        let s = self.s;
        let f = |k| s.book.facts.at(i, k);
        let (a, b) = (f(2), self.id);
        let resolve = |mut v: Contract, status| {
            v[5] = status;
            v[6] = self.key;
            v
        };
        if f(6) == 7 && f(14) == 6 && self.label.act == 12 {
            return Ok(Pledge(active(s, b, a).map(|v| resolve(v, 2))));
        }
        if f(6) != 8 || self.label.act != 11 || self.band > 1 {
            return Ok(Pledge(None));
        }
        let held = active(s, a, b);
        if f(14) == 6 && held.is_none() && free(s, a) && free(s, b) {
            let due = s.turns.slice.checked_add(2).ok_or(Fault::Time)?;
            return Ok(Pledge(Some([f(0), self.key, a, b, due, 0, NONE])));
        }
        if f(14) == 0 {
            return Ok(Pledge(held.map(|v| resolve(v, 1))));
        }
        Ok(Pledge(None))
    }
}

impl Pledge {
    pub(super) fn trust(&self, c: &mut Call, s: Scene) -> Check {
        let Some([_, _, from, to, _, 1, _]) = self.0 else {
            return c.put(0);
        };
        let a = s.actor(to);
        let link = a.link(from);
        if a.get(link) < 0 {
            a.set(link, 0)
        }
        a.bump(link + AXIS, 600);
        c.emit([1, 1, to, from, 0, 600])
    }
    fn patch(&self, id: u32) -> Option<Contract> {
        self.0.filter(|x| x[2] == id || x[3] == id)
    }
    fn records(&self, s: Scene, id: u32, c: &mut Call) -> Check<u32> {
        let p = self.patch(id);
        let t = s.book.commitments;
        let mut arr = [[0; 7]; 13];
        let mut n = 0;
        for j in 0..t.n {
            if t.at(j, 0) != id || p.is_some_and(|x| x[1] == t.at(j, 2)) {
                continue;
            }
            require(n < 12, Fault::Capacity)?;
            arr[n] = core::array::from_fn(|k| t.at(j, k as u32 + 1));
            n += 1
        }
        if let Some(item) = p {
            let mut i = n;
            while i > 0 && arr[i - 1][1] > item[1] {
                arr[i] = arr[i - 1];
                i -= 1
            }
            arr[i] = item;
            n += 1
        }
        let skip = if n <= 12 {
            13
        } else {
            arr.iter().position(|v| v[5] != 0).unwrap_or(0)
        };
        for (j, &item) in arr[..n].iter().enumerate() {
            if j != skip {
                c.put(id)?;
                c.emit(item)?
            }
        }
        Ok(n.min(12) as u32)
    }
    pub(super) fn emit(&self, c: &mut Call, s: Scene) -> Check {
        let start = c.reserve(1)?;
        let mut n = 0;
        for id in s.ids() {
            n += self.records(s, id, c)?
        }
        c.fill(start, n);
        Ok(())
    }
}
