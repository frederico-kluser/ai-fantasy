use crate::rules::{Call, Check, Fault, List, require};
#[derive(Clone, Copy)]
pub(crate) struct Grid {
    pub width: u32,
    pub n: u32,
    pub cells: List,
}

impl Grid {
    pub(crate) fn shape(c: &mut Call, per: u32) -> Check<Self> {
        let width = c.range(1, 48)?;
        let n = width * c.range(1, 48)?;
        let cells = c.table(1)?;
        require(cells.n == n.div_ceil(per), Fault::Invalid)?;
        Ok(Self { width, n, cells })
    }
    #[inline(never)]
    pub fn read(c: &mut Call) -> Check<Self> {
        let g = Self::shape(c, 6)?;
        for k in 0..g.cells.n {
            let mut data = g.cells.at(k, 0);
            for _ in 0..(g.n - k * 6).min(6) {
                require(data & 7 != 7, Fault::Invalid)?;
                data >>= 5;
            }
            require(data == 0, Fault::Invalid)?;
        }
        Ok(g)
    }
    pub fn cell(self, i: u32) -> u32 {
        (self.cells.at(i / 6, 0) >> (5 * (i % 6))) & 31
    }
    pub fn kind(self, i: u32) -> u32 {
        self.cell(i) & 7
    }
}
