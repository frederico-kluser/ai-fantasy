use crate::{
    rules::{Call, Check, Fault, List, require},
    terrain::Grid,
};
impl Grid {
    pub fn pos(self, c: &mut Call) -> Check<u32> {
        c.range(0, self.n - 1)
    }
    fn template(self, i: u32) -> Check<u32> {
        let raw = (self.cells.at(i / 4, 0) >> (8 * (i % 4))) as u8;
        let kind = match raw & 127 {
            b'.' => 0,
            b',' => 1,
            b'd' => 2,
            b'D' => 3,
            b'=' => 4,
            b'o' => 5,
            b'#' => 6,
            _ => return Err(Fault::Invalid),
        };
        Ok(kind | u32::from(raw >> 7) << 4)
    }
    fn border(self, i: u32) -> bool {
        i < self.width
            || i >= self.n - self.width
            || i.is_multiple_of(self.width)
            || (i + 1).is_multiple_of(self.width)
    }
    fn check(self, list: List, exits: bool) -> Check {
        require(list.n >= if exits { 1 } else { 8 }, Fault::Missing)?;
        let mut mask = [0u32; 72];
        for i in 0..list.n {
            let p = list.at(i, 0);
            require(p < self.n, Fault::Range)?;
            require(!exits || self.border(p), Fault::Invalid)?;
            require(self.template(p)? & 7 < 4, Fault::Invalid)?;
            let word = &mut mask[(p / 32) as usize];
            require(*word & (1 << (p % 32)) == 0, Fault::Duplicate)?;
            *word |= 1 << (p % 32);
        }
        Ok(())
    }
}
pub(super) fn parse(c: &mut Call) -> Check {
    let g = Grid::shape(c, 4)?;
    let exits = c.table(1)?;
    let starts = c.table(1)?;
    g.check(exits, true)?;
    g.check(starts, false)?;
    c.emit([g.width, g.n / g.width, g.n.div_ceil(6)])?;
    for k in 0..g.n.div_ceil(6) {
        let mut word = 0;
        for j in 0..(g.n - 6 * k).min(6) {
            let i = k * 6 + j;
            let exit = (0..exits.n).any(|x| exits.at(x, 0) == i);
            let cell = g.template(i)? | ((exit as u32) << 3);
            word |= cell << (j * 5)
        }
        c.put(word)?;
    }
    Ok(())
}
