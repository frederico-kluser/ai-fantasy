//! Bounded word spans. No GPU address is accepted from a packet.
//! Every subspan is carved from a previously admitted region.
use crate::{
    device::Row,
    rules::{Check, Fault, require},
};

#[derive(Clone, Copy, Default)]
pub(crate) struct Span {
    pub at: u32,
    pub n: u32,
}
impl Span {
    pub const fn new(at: u32, n: u32) -> Self {
        Self { at, n }
    }
    pub fn read(self, r: Row) -> Tape {
        Tape {
            r,
            at: self.at,
            end: self.at + self.n,
        }
    }
    pub fn get(self, r: Row, k: u32) -> u32 {
        assert!(k < self.n);
        r.get(self.at + k)
    }
    pub fn data(self) -> Self {
        assert!(self.n > 0);
        Self::new(self.at + 1, self.n - 1)
    }
    pub fn part(self, off: u32, n: u32) -> Check<Self> {
        require(off <= self.n && n <= self.n - off, Fault::Invalid)?;
        Ok(Self::new(self.at + off, n))
    }
    pub fn item(self, i: u32, width: u32) -> Check<Self> {
        let offset = i.checked_mul(width).ok_or(Fault::Invalid)?;
        self.data().part(offset, width)
    }
    pub fn rows(self, width: u32) -> impl Iterator<Item = Span> {
        assert!(self.n > 0 && width > 0 && (self.n - 1).is_multiple_of(width));
        (0..(self.n - 1) / width).map(move |i| Span::new(self.at + 1 + i * width, width))
    }
}
pub(crate) struct Tape {
    pub r: Row,
    pub at: u32,
    pub end: u32,
}
impl Tape {
    pub fn rest(&self) -> Span {
        Span::new(self.at, self.end - self.at)
    }
    pub fn since(&self, start: u32) -> Span {
        assert!(start <= self.at);
        Span::new(start, self.at - start)
    }
    pub fn close(self) -> Check {
        require(self.at == self.end, Fault::Invalid)
    }
    #[inline(never)]
    pub fn take(&mut self, n: u32) -> Check<Span> {
        require(n <= self.end - self.at, Fault::Invalid)?;
        let start = self.at;
        self.at += n;
        Ok(Span::new(start, n))
    }
    pub fn word(&mut self) -> Check<u32> {
        let word = self.take(1)?;
        Ok(self.r.get(word.at))
    }
    pub fn sized(&mut self) -> Check<Span> {
        let n = self.word()?;
        self.take(n)
    }
    #[inline(never)]
    pub fn table(&mut self, width: u32) -> Check<Span> {
        let start = self.at;
        let n = self.word()?;
        self.take(n.checked_mul(width).ok_or(Fault::Invalid)?)?;
        Ok(self.since(start))
    }
    #[inline(never)]
    pub fn room(&mut self, n: u32) -> Check<u32> {
        require(n <= self.end - self.at, Fault::Capacity)?;
        let start = self.at;
        self.at += n;
        Ok(start)
    }
    pub fn put(&mut self, x: u32) -> Check {
        let dest = self.room(1)?;
        self.r.put(dest, x);
        Ok(())
    }
    pub fn emit<const N: usize>(&mut self, values: [u32; N]) -> Check {
        let dest = self.room(N as u32)?;
        for (i, x) in values.into_iter().enumerate() {
            self.r.put(dest + i as u32, x)
        }
        Ok(())
    }
    #[inline(never)]
    pub fn copy(&mut self, src: Span) -> Check {
        let dest = self.room(src.n)?;
        for i in 0..src.n {
            self.r.put(dest + i, self.r.get(src.at + i))
        }
        Ok(())
    }
    pub fn packet(&mut self, src: Span) -> Check {
        self.put(src.n)?;
        self.copy(src)
    }
    pub fn seal(&self, at: u32) {
        assert!(at < self.at);
        self.r.put(at, self.at - at - 1)
    }
}
