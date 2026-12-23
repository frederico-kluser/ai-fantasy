//! Versioned snapshot. The same bytes identify an uninterrupted world and a
//! continuation, independent of the supervisor, launch width and batch slot.
use super::{Error, Gpu, Mode, Output, Plan, Record, Village};
use std::io::{Read, Write};

const MAGIC: &[u8; 8] = b"HCV1LE\r\n";
const END: usize = 4 * (Mode::Village.stride() - hermeneutic_schema::batch::FENCE);
const HEADER: usize = 8 + 24 * 4;
const SIZE: usize = HEADER + END - 4 * 42;

impl<'a> Village<'a> {
    fn body(self) -> &'a [u8] {
        &self.0.0[42 * 4..END]
    }
    /// Write one portable binary checkpoint. Includes the entire private state.
    /// Finish and synchronize the destination before publishing it.
    ///
    /// # Errors
    /// Fails if the complete state could not be written.
    pub fn save(self, mut to: impl Write) -> std::io::Result<()> {
        to.write_all(MAGIC)?;
        to.write_all(&self.0.0[64..160])?;
        to.write_all(self.body())?;
        to.flush()
    }
}

fn read(mut from: impl Read) -> Result<Vec<u8>, Error> {
    let mut bytes = vec![0; SIZE];
    from.read_exact(&mut bytes).map_err(|_| Error::Archive)?;
    if &bytes[..8] != MAGIC || !matches!(from.read(&mut [0]), Ok(0)) {
        return Err(Error::Archive);
    }
    Ok(bytes)
}

fn confirm(bytes: &[u8], state: Village<'_>) -> Result<(), Error> {
    if state.body() != &bytes[HEADER..] {
        return Err(Error::Diverged);
    }
    Ok(())
}

impl Gpu {
    /// Open a checkpoint by replaying its plan on the device. Require exact
    /// agreement for every byte of state before exposing a trusted snapshot.
    ///
    /// # Errors
    /// Rejects truncation, extra bytes, changed state, or supervisor failure.
    pub fn reopen(&self, from: impl Read, block: u32) -> Result<Output, Error> {
        let bytes = read(from)?;
        let input = Record(&bytes[8..HEADER]);
        let plan = Plan(std::array::from_fn(|i| input.word(i)));
        let output = self.villages(&[plan], block)?;
        confirm(&bytes, output.village(0).ok_or(Error::Reply)?)?;
        Ok(output)
    }

    /// Continue up to 32 verified worlds at once. Each target is an absolute
    /// day in the same year. Only new days receive turns and settlements.
    ///
    /// # Errors
    /// Rejects a rewind, zero progress, invalid geometry, a target beyond day
    /// 365, or any failure to validate the full batch.
    pub fn advance(&self, plans: &[(Village<'_>, u32)], block: u32) -> Result<Output, Error> {
        if plans.len() > Mode::Advance.limit() as usize {
            return Err(Error::Shape);
        }
        let mut rows = Vec::with_capacity(plans.len());
        for &(prior, day) in plans {
            if day <= prior.days() || day > 365 {
                return Err(Error::Shape);
            }
            let mut next = prior.plan().words();
            next[4] = day;
            rows.push((prior.0, next))
        }
        self.continue_checked(&rows, block)
    }
}
