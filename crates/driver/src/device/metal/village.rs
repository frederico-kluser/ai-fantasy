//! Wire bounds for the two cooperative pilot jobs. The device alone checks
//! the founding quotas and decides whether a prior state can be continued.
use super::Error;
use crate::device::probe::Batch;
use hermeneutic_schema::batch::Mode;

pub(super) const FOUND: u32 = 12;
pub(super) const ADVANCE: u32 = 13;
#[cfg(target_os = "macos")]
pub(super) const READBACK: u32 = 95;

pub(super) fn batch([job, rows, block]: [u32; 3]) -> Result<Batch, Error> {
    let mode = match job {
        FOUND => Mode::Village,
        ADVANCE => Mode::Advance,
        _ => return Err(Error::Input),
    };
    Batch::new(mode, rows, block).map_err(|_| Error::Input)
}

#[cfg(target_os = "macos")]
pub(super) fn command(mode: Mode, len: usize, block: u32) -> Result<[u32; 3], Error> {
    let job = match mode {
        Mode::Village => FOUND,
        Mode::Advance => ADVANCE,
        _ => return Err(Error::Input),
    };
    let step = mode.inputs() * 4;
    if !len.is_multiple_of(step) {
        return Err(Error::Input);
    }
    let rows = u32::try_from(len / step).map_err(|_| Error::Input)?;
    Ok([job, rows, block])
}

#[cfg(target_os = "macos")]
pub(super) fn entry(name: &std::ffi::CStr) -> Option<Mode> {
    [Mode::Village, Mode::Advance]
        .into_iter()
        .find(|mode| mode.entry() == name)
}

// Only the Metal village kernels write this receipt on lane zero.
const REFUSAL: u32 = 0x4843_01ff;
const REJECTED: u8 = 0;
const ACCEPTED: u8 = 1;
const CORRUPT: u8 = 2;

// Send no rows on rejection. A zero tag still requires the final RSS sample
// and a clean worker exit. The parent checks all accepted bytes independently.
pub(super) fn send(
    mut tx: impl std::io::Write,
    batch: Batch,
    frame: &[u8],
    input: &[u8],
) -> Result<(), Error> {
    let tag = match batch.receipts(frame, input, Some(REFUSAL)) {
        Ok(true) => ACCEPTED,
        Ok(false) => REJECTED,
        Err(_) => CORRUPT,
    };
    tx.write_all(&[tag]).map_err(|_| Error::Dispatch)?;
    if tag == ACCEPTED {
        tx.write_all(frame).map_err(|_| Error::Dispatch)?;
    }
    tx.flush().map_err(|_| Error::Dispatch)
}

pub(super) fn receive(mut rx: impl std::io::Read, limit: usize) -> Result<Vec<u8>, Error> {
    let mut tag = [0];
    rx.read_exact(&mut tag).map_err(|_| Error::Verification)?;
    match tag[0] {
        ACCEPTED => {}
        REJECTED => return Err(Error::Input),
        _ => return Err(Error::Verification),
    }
    let mut output = vec![0; limit];
    rx.read_exact(&mut output)
        .map_err(|_| Error::Verification)?;
    Ok(output)
}
