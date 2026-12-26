//! Packed scene layout. The two resident pages alternate on every
//! variable-length edit. A failed edit never becomes an observable scene.
use crate::{
    device::Row,
    rules::{Check, Fault, require},
    tape::{Span, Tape},
};
pub(crate) const FACTS: usize = 0;
pub(crate) const COPIES: usize = 1;
pub(crate) const EVIDENCE: usize = 2;
pub(crate) const DEBTS: usize = 3;
pub(crate) const BANDS: usize = 4;
pub(crate) const WALKERS: usize = 5;
pub(crate) const APPLIED: usize = 6;
pub(crate) const PLEDGES: usize = 7;
pub(crate) const LINKS: usize = 8;
pub(crate) const TENDENCIES: usize = 9;
pub(crate) const WIDTHS: [u32; 10] = [17, 12, 8, 8, 3, 4, 2, 8, 4, 5];
pub(crate) const ACTOR: u32 = 287;
const LIMITS: [u32; 10] = [512, 2048, 1024, 128, 128, 8, 800, 96, 128, 80];
#[derive(Default)]
pub(crate) struct Cast {
    pub mask: u32,
    pub people: Span,
    pub tables: [Span; 10],
}
impl Cast {
    #[inline(never)]
    pub fn read(t: &mut Tape) -> Check<Self> {
        let mask = t.word()?;
        require(mask <= 255, Fault::Range)?;
        let people = t.table(ACTOR)?;
        require(people.get(t.r, 0) == mask.count_ones(), Fault::Invalid)?;
        let mut tables = [Span::default(); 10];
        for i in 0..10 {
            tables[i] = t.table(WIDTHS[i])?;
            require(tables[i].get(t.r, 0) <= LIMITS[i], Fault::Capacity)?
        }
        Ok(Self {
            mask,
            people,
            tables,
        })
    }
    pub fn actor(&self, id: u32) -> Check<Span> {
        require(id < 8 && self.mask & (1 << id) != 0, Fault::Missing)?;
        self.people
            .item((self.mask & ((1 << id) - 1)).count_ones(), ACTOR)
    }
    #[inline(never)]
    pub fn write(&self, w: &mut Tape) -> Check {
        w.put(self.mask)?;
        w.copy(self.people)?;
        for t in self.tables {
            w.copy(t)?
        }
        Ok(())
    }
    pub fn end(&self) -> u32 {
        let last = self.tables[TENDENCIES];
        last.at + last.n
    }
}
pub(crate) struct Scene {
    pub base: u32,
    pub meta: u32,
    pub selectors: Span,
    pub cast: Cast,
}
impl Scene {
    #[inline(never)]
    pub fn read(mut src: Tape) -> Check<Self> {
        let base = src.at;
        src.take(2)?;
        src.table(1)?;
        src.take(11)?;
        let meta = src.take(12)?.at;
        require(src.word()? == 1, Fault::Invalid)?;
        src.take(34)?;
        let selectors = src.table(4)?;
        let cast = Cast::read(&mut src)?;
        src.close()?;
        Ok(Self {
            base,
            meta,
            selectors,
            cast,
        })
    }
    pub fn prefix(&self) -> Span {
        Span::new(self.base, self.meta + 47 - self.base)
    }
    pub fn head(&self) -> Span {
        Span::new(self.base, self.cast.people.at - self.base - 1)
    }
    pub fn clock(&self, r: Row) -> u32 {
        r.get(self.meta + 1)
    }
}
