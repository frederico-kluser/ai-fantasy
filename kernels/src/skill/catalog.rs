//! Compute the dependency closure once per private workshop. Unknown
//! references, loops and aliased material and tools invalidate the input.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Method {
    row: List,
    pub index: usize,
}
impl Method {
    pub fn value(self, k: u32) -> u32 {
        self.row.at(k, 0)
    }
    pub fn id(self) -> u32 {
        self.value(0)
    }
    pub fn n(self) -> u32 {
        self.value(6)
    }
    pub fn duration(self) -> u32 {
        self.n() * self.value(1)
    }
    fn validate(self) -> Check {
        require(self.row.n >= 8, Fault::Invalid)?;
        require(
            self.id() > 0 && (1..=3600).contains(&self.value(1)),
            Fault::Invalid,
        )?;
        require(
            self.value(2) != self.value(3) && self.value(4) > 0,
            Fault::Invalid,
        )?;
        require((1..=31536000).contains(&self.value(5)), Fault::Invalid)?;
        require((1..=8).contains(&self.n()), Fault::Invalid)?;
        require(
            (7 + self.n()..=23 + self.n()).contains(&self.row.n),
            Fault::Invalid,
        )?;
        require((7..self.row.n).all(|k| self.value(k) > 0), Fault::Invalid)
    }
}
pub(super) struct Catalog {
    entries: [Option<List>; METHODS],
    pub n: usize,
    pub deps: [u32; METHODS],
}
impl Catalog {
    pub fn read(c: &mut Call) -> Check<Self> {
        let n = c.range(1, METHODS as u32)? as usize;
        let mut s = Self {
            entries: [None; METHODS],
            n,
            deps: [0; METHODS],
        };
        for i in 0..n {
            let m = Method {
                row: c.table(1)?,
                index: i,
            };
            m.validate()?;
            require(s.find(m.id()).is_err(), Fault::Invalid)?;
            s.entries[i] = Some(m.row)
        }
        for i in 0..n {
            let m = s.get(i)?;
            for k in 7 + m.n()..m.row.n {
                let j = s.find(m.value(k))?.index;
                require(s.deps[i] & (1 << j) == 0, Fault::Invalid)?;
                s.deps[i] |= 1 << j;
            }
        }
        s.close()?;
        Ok(s)
    }
    fn close(&mut self) -> Check {
        for k in 0..self.n {
            let requirements = self.deps[k];
            for row in &mut self.deps[..self.n] {
                if *row & (1 << k) != 0 {
                    *row |= requirements
                }
            }
        }
        require(
            (0..self.n).all(|i| self.deps[i] & (1 << i) == 0),
            Fault::Invalid,
        )
    }
    pub fn find(&self, id: u32) -> Check<Method> {
        let i = self.entries[..self.n]
            .iter()
            .position(|r| r.is_some_and(|l| l.at(0, 0) == id))
            .ok_or(Fault::Invalid)?;
        self.get(i)
    }
    pub fn get(&self, i: usize) -> Check<Method> {
        let row = self.entries[i].ok_or(Fault::Invalid)?;
        Ok(Method { row, index: i })
    }
}
