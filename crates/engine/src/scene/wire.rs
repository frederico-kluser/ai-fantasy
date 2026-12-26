//! One cursor for bounded device packets and session archives.
use super::{Check, Failure};

#[derive(Clone, Copy)]
pub(super) struct Reader<'a>(pub(super) &'a [u32]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Check<&'a [u32]> {
        let (item, rest) = self.0.split_at_checked(n).ok_or(Failure::Format)?;
        self.0 = rest;
        Ok(item)
    }
    pub fn word(&mut self) -> Check<u32> {
        Ok(self.take(1)?[0])
    }
    pub fn count(&mut self) -> Check<usize> {
        Ok(self.word()? as usize)
    }
    pub fn block(&mut self) -> Check<&'a [u32]> {
        let len = self.count()?;
        self.take(len)
    }
    pub fn table(&mut self, width: usize) -> Check<&'a [u32]> {
        let n = self.count()?.checked_mul(width).ok_or(Failure::Format)?;
        self.take(n)
    }
    pub fn prefix(&self, tail: Reader<'_>) -> Check<&'a [u32]> {
        let n = self
            .0
            .len()
            .checked_sub(tail.0.len())
            .ok_or(Failure::Format)?;
        Ok(&self.0[..n])
    }
    pub fn close(self) -> Check<()> {
        if !self.0.is_empty() {
            return Err(Failure::Format);
        }
        Ok(())
    }
}
pub(super) fn marker(data: &[u32]) -> u64 {
    u64::from(data[data.len() - 1]) << 32 | u64::from(data[data.len() - 2])
}
pub(super) fn packet(w: &mut Vec<u32>, values: &[u32]) {
    w.push(values.len() as u32);
    w.extend_from_slice(values)
}
