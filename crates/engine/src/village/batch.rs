//! Portable views of complete, supervisor-verified village transfers.
use super::{Error, Mode, Record, Village, village};

/// Immutable results from a single [crate::LocalGpu] village submission.
/// Device measurements and transport headers are excluded from the public view.
pub struct VillageBatch {
    stride: usize,
    bytes: Vec<u8>,
}

impl std::fmt::Debug for VillageBatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VillageBatch")
            .field("count", &self.count())
            .finish()
    }
}

impl VillageBatch {
    pub(crate) fn checked(mode: Mode, count: usize, bytes: Vec<u8>) -> Result<Self, Error> {
        if !matches!(mode, Mode::Village | Mode::Advance)
            || !(1..=mode.limit() as usize).contains(&count)
        {
            return Err(Error::Shape);
        }
        let batch = Self {
            stride: mode.stride() * 4,
            bytes,
        };
        if batch.bytes.len() != count * batch.stride
            || (0..count).any(|i| batch.village(i).is_none())
        {
            return Err(Error::Reply);
        }
        Ok(batch)
    }

    /// Number of independently confirmed villages, in submission order.
    #[must_use]
    pub fn count(&self) -> usize {
        self.bytes.len() / self.stride
    }

    /// Borrow the confirmed revision at a zero-based batch position.
    #[must_use]
    pub fn village(&self, index: usize) -> Option<Village<'_>> {
        let start = index.checked_mul(self.stride)?;
        village(Record(self.bytes.get(start..)?.get(..self.stride)?))
    }
}
