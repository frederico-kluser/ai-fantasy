//! One shared allocation and one retained Metal command buffer per request.
//! Only the reviewed Rust-generated libraries embedded by the caller may run.

use super::{
    Error,
    memory::{self, ROOT},
};
use std::ffi::CStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

mod ffi;
pub(super) mod monitor;
#[cfg(test)]
mod tests;

const MIB: u64 = 1 << 20;
static PENDING: Mutex<bool> = Mutex::new(false);

fn shape(entry: &CStr, size: usize, rows: u32, block: u32) -> Result<(), Error> {
    if rows == 0 || !matches!(block, 64 | 128 | 256) || size > (16 << 20) {
        return Err(Error::Input);
    }
    let words = match entry.to_bytes() {
        b"hc_dispatch_v1" if rows <= 1025 => 32 + 4 * u64::from(rows),
        b"hc_draws_v1" if rows <= 1025 => 32 + 11 * u64::from(rows),
        b"hc_memory_v1" if rows == memory::ROWS => memory::BYTES as u64 / 4,
        _ => return Err(Error::Input),
    };
    if 4 * words != size as u64 {
        return Err(Error::Input);
    }
    Ok(())
}

// Reserve a 2 GiB margin inside Metal's own recommended working set.
// Shared buffers count once. There is no separate VRAM pool on Apple silicon.
fn budget(bytes: u64, max: u64, recommended: u64, used: u64) -> Result<(), Error> {
    let ceiling = recommended.saturating_sub(2048 * MIB).min(5120 * MIB);
    let peak = used.checked_add(bytes).ok_or(Error::Budget)?;
    if max == 0 || ceiling == 0 || bytes > max || peak > ceiling {
        return Err(Error::Budget);
    }
    Ok(())
}

fn completed(status: usize, elapsed: Duration) -> Result<bool, Error> {
    match status {
        5.. => Err(Error::Dispatch),
        _ if elapsed > Duration::from_millis(100) => Err(Error::Timeout),
        4 => Ok(true),
        _ => Ok(false),
    }
}

fn wait(command: &ffi::Command, start: Instant) -> Result<(), Error> {
    loop {
        let status = command.status();
        pressure()?;
        if completed(status, start.elapsed())? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_micros(100));
    }
}

// No GPU address is copied into the caller's frame, even on failure.
// The control words of a memory request are immutable across submission.
fn readback(frame: &mut [u8], bytes: &[u8], root: &[u8]) -> Result<(), Error> {
    if bytes.len() != frame.len() || !bytes.starts_with(root) {
        return Err(Error::Verification);
    }
    frame[root.len()..].copy_from_slice(&bytes[root.len()..]);
    Ok(())
}

pub(super) fn pressure() -> Result<(), Error> {
    ffi::pressure()
}

fn root(buffer: &mut ffi::Buffer, entry: &CStr, block: u32) -> Result<Option<[u8; ROOT]>, Error> {
    if entry != c"hc_memory_v1" {
        return Ok(None);
    }
    let address = buffer.address()?;
    // SAFETY: the GPU has no queued command and the frame is fully initialized.
    let bytes = unsafe { buffer.contents()? };
    memory::prepare(bytes, address, block)?;
    let mut header = [0; ROOT];
    header.copy_from_slice(&bytes[..ROOT]);
    Ok(Some(header))
}

pub(super) fn run(
    library: &[u8],
    entry: &CStr,
    frame: &mut [u8],
    rows: u32,
    block: u32,
) -> Result<String, Error> {
    shape(entry, frame.len(), rows, block)?;
    let mut pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    if *pending {
        return Err(Error::Dispatch);
    }
    super::worker::permit(1)?;
    pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let pipeline = device.pipeline(library, entry, block)?;
    super::worker::permit(2)?;
    let mut buffer = device.buffer(frame)?;
    let header = root(&mut buffer, entry, block)?;
    let root = header.as_slice().as_flattened();
    let command = device.encode(&pipeline, &buffer, rows, block)?;
    super::worker::permit(3)?;
    device.check(0)?;
    // A timeout or failed sensor leaves admission closed for this process.
    // Metal keeps the committed command's strong resource references.
    *pending = true;
    let start = Instant::now();
    command.commit();
    wait(&command, start)?;
    *pending = false;
    // SAFETY: command status confirms completion and no other owner exists.
    readback(frame, unsafe { buffer.contents()? }, root)?;
    Ok(name)
}
