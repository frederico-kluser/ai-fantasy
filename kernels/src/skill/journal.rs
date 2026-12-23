//! Validate every reference before replaying even one lesson.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Event {
    row: List,
    pub p: usize,
    pub m: Option<Method>,
}
impl Event {
    pub fn get(self, k: u32) -> u32 {
        self.row.at(k, 0)
    }
    pub fn kind(self) -> u32 {
        self.get(1)
    }
    pub fn at(self) -> u32 {
        self.get(3)
    }
    pub fn id(self) -> u32 {
        self.get(0)
    }
    pub fn receipt(self, reason: u32) -> Receipt {
        Receipt([self.id(), reason, 0, 0, 0, NONE, 0])
    }
    pub fn len(self) -> u32 {
        self.row.n
    }
    pub fn method(self) -> Check<Method> {
        self.m.ok_or(Fault::Invalid)
    }
    /// Rebuild a validated reference from its immutable slice. Personal
    /// clocks have advanced since admission, so only resolve IDs here.
    pub(super) fn restore(row: List, w: &Workshop) -> Check<Self> {
        let p = w.person(row.at(2, 0))?;
        let m = if row.at(1, 0) == 5 {
            None
        } else {
            Some(w.catalog.find(row.at(4, 0))?)
        };
        Ok(Self { row, p, m })
    }
    fn read(row: List, w: &Workshop) -> Check<Self> {
        require(
            row.n >= 4 && row.at(0, 0) > 0 && row.at(1, 0) <= 6,
            Fault::Invalid,
        )?;
        let p = w.person(row.at(2, 0))?;
        let mut e = Self { row, p, m: None };
        let first = w.time.max(w.until[p]);
        require((first..=w.cut).contains(&e.at()), Fault::Invalid)?;
        if e.kind() == 5 {
            require(row.n == 4, Fault::Invalid)?
        } else {
            require(row.n >= 6, Fault::Invalid)?;
            e.m = Some(w.catalog.find(e.get(4))?);
            e.check(w)?
        }
        Ok(e)
    }
    fn check(self, w: &Workshop) -> Check {
        if self.kind() == 6 {
            require(
                w.experiment != NONE && self.get(4) == w.experiment,
                Fault::Invalid,
            )?;
            require((7..=14).contains(&self.len()), Fault::Invalid)?;
            return require((6..self.len()).all(|i| self.get(i) > 0), Fault::Invalid);
        }
        if self.kind() == 0 {
            require(
                self.len() == 9 && self.get(5) > 0 && self.get(8) <= 10000,
                Fault::Invalid,
            )?;
            return self.part(6, self.method()?);
        }
        let lesson = self.kind() == 1;
        if !lesson {
            require(self.len() >= 7 && self.get(6) <= 10000, Fault::Invalid)?
        }
        let mut k = if lesson { 5 } else { 7 };
        let mut audience = 0_u32;
        while k < self.len() {
            require(
                k + 4 <= self.len() && self.get(k + 2) <= 10000,
                Fault::Invalid,
            )?;
            let p = w.person(self.get(k))?;
            require(p != self.p && audience & (1 << p) == 0, Fault::Invalid)?;
            audience |= 1 << p;
            k = self.parts(k + 3)?;
        }
        require(!lesson || audience.count_ones() == 1, Fault::Invalid)
    }
    fn parts(self, k: u32) -> Check<u32> {
        let n = self.get(k);
        require(
            (1..=8).contains(&n) && k + 1 + 2 * n <= self.len(),
            Fault::Invalid,
        )?;
        let mut seen = 0;
        for i in 0..n {
            let index = k + 1 + 2 * i;
            self.part(index, self.method()?)?;
            let bit = 1 << self.get(index);
            require(seen & bit == 0, Fault::Invalid)?;
            seen |= bit;
        }
        Ok(k + 1 + 2 * n)
    }
    fn part(self, k: u32, m: Method) -> Check {
        require(
            (1..=m.n()).contains(&self.get(k)) && self.get(k + 1) > 0,
            Fault::Invalid,
        )
    }
}
#[derive(Clone, Copy)]
pub(super) struct Receipt(pub [u32; 7]);
impl Receipt {
    pub fn empty() -> Self {
        Self([0; 7])
    }
}
pub(super) fn schedule(c: &mut Call, w: &Workshop, rows: &mut [Option<List>; EVENTS]) -> Check {
    let n = c.range(0, EVENTS as u32)?;
    for i in 0..n as usize {
        let e = Event::read(c.table(1)?, w)?;
        let mut dest = i;
        for (j, prev) in rows[..i].iter().flatten().enumerate() {
            require(prev.at(0, 0) != e.id(), Fault::Invalid)?;
            if (prev.at(3, 0), prev.at(0, 0)) > (e.at(), e.id()) {
                dest = dest.min(j)
            }
        }
        for j in (dest..i).rev() {
            rows[j + 1] = rows[j]
        }
        rows[dest] = Some(e.row)
    }
    Ok(())
}
impl Workshop {
    #[inline(never)]
    pub(super) fn apply(&mut self, c: &mut Call, e: Event) -> Check<Receipt> {
        if self.active & (1 << e.p) == 0 {
            return Ok(e.receipt(1));
        }
        if e.kind() == 5 {
            self.active &= !(1 << e.p);
            return Ok(e.receipt(0));
        }
        let seconds = if e.kind() == 0 {
            0
        } else {
            e.method()?.duration()
        };
        let Some(from) = e.at().checked_sub(seconds) else {
            return Ok(e.receipt(3));
        };
        if from < self.until[e.p] {
            return Ok(e.receipt(3));
        }
        match e.kind() {
            0 => self.study(c, e),
            1 => self.teach(c, e, from),
            #[cfg(feature = "milling")]
            6 => self.experiment(c, e, from),
            _ => self.perform(c, e, from),
        }
    }
}
