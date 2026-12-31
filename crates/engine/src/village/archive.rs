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

    /// Synchronize and publish a new private HCV1 file in a trusted
    /// directory supporting hard links and directory synchronization.
    /// This never replaces an existing revision.
    ///
    /// # Errors
    /// Reports an existing destination, write, link or sync failure.
    /// The name can already be visible on failure after linking.
    #[cfg(unix)]
    pub fn publish(self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        crate::checkpoint::persist(path.as_ref(), |output| self.save(output))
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
        self.reopen_villages(&mut [from], block)
    }

    /// Reconstruct one to 64 independent HCV1 snapshots on the GPU in a
    /// single batch, preserving reader order. Each reader must end exactly
    /// at the snapshot boundary. Validate all envelopes before submission,
    /// then match every byte of every state before releasing any village.
    /// Replaying a valid archive proves consistency, not authorship.
    ///
    /// # Errors
    /// Returns [Error::Shape] before reading if the batch or block is
    /// unsupported, [Error::Archive] for malformed storage and
    /// [Error::Diverged] for any replay mismatch. Device and transport
    /// errors fail the entire operation. Readers may have been consumed.
    pub fn reopen_villages(&self, readers: &mut [impl Read], block: u32) -> Result<Output, Error> {
        replay(
            readers,
            block,
            |plans, width| self.villages(plans, width),
            Output::village,
        )
    }

    /// Continue up to 32 verified worlds at once. Each target is an absolute
    /// day in the same year. Only new days receive turns and settlements.
    ///
    /// # Errors
    /// Rejects a rewind, zero progress, invalid geometry, a target beyond day
    /// 365, or any failure to validate the full batch.
    pub fn advance(&self, plans: &[(Village<'_>, u32)], block: u32) -> Result<Output, Error> {
        self.continue_checked(&advancing(plans)?, block)
    }
}

pub(crate) fn replay<B>(
    readers: &mut [impl Read],
    block: u32,
    simulate: impl FnOnce(&[Plan], u32) -> Result<B, Error>,
    view: impl Fn(&B, usize) -> Option<Village<'_>>,
) -> Result<B, Error> {
    let count = u32::try_from(readers.len()).map_err(|_| Error::Shape)?;
    crate::driver::device::probe::Batch::new(Mode::Village, count, block)
        .map_err(|_| Error::Shape)?;
    let archives = readers
        .iter_mut()
        .map(read)
        .collect::<Result<Vec<_>, _>>()?;
    let plans = archives
        .iter()
        .map(|bytes| {
            let input = Record(&bytes[8..HEADER]);
            Plan(std::array::from_fn(|i| input.word(i)))
        })
        .collect::<Vec<_>>();
    let output = simulate(&plans, block)?;
    for (index, bytes) in archives.iter().enumerate() {
        confirm(bytes, view(&output, index).ok_or(Error::Reply)?)?;
    }
    Ok(output)
}

pub(crate) fn advancing<'a>(
    plans: &[(Village<'a>, u32)],
) -> Result<Vec<(Record<'a>, [u32; 24])>, Error> {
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
    Ok(rows)
}
