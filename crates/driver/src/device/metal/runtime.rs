//! One kernel at a time. Each post-launch transfer retains its own command.
//! Only the reviewed Rust-generated libraries embedded by the caller may run.

use super::{
    Error,
    memory::{self, ROOT},
};
use std::ffi::CStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub(super) mod arenas;
pub(super) mod capacity;
mod copies;
mod ffi;
pub(super) mod leases;
pub(super) mod monitor;
pub(super) mod pricing;
pub(super) mod publication;
#[cfg(test)]
mod tests;

const MIB: u64 = 1 << 20;
static PENDING: Mutex<bool> = Mutex::new(false);

enum Grid {
    Scalar,
    Cooperative,
}

impl Grid {
    fn new(entry: &CStr) -> Self {
        if super::village::entry(entry).is_some() {
            Self::Cooperative
        } else {
            Self::Scalar
        }
    }

    fn groups(&self, rows: u32, block: u32) -> u32 {
        match self {
            Self::Cooperative => rows,
            Self::Scalar => rows.div_ceil(block),
        }
    }
}

fn shape(entry: &CStr, size: usize, rows: u32, block: u32) -> Result<(), Error> {
    if rows == 0 || !matches!(block, 64 | 128 | 256) || size > (16 << 20) {
        return Err(Error::Input);
    }
    let words = match entry.to_bytes() {
        b"hc_dispatch_v1" if rows <= 1025 => 32 + 4 * u64::from(rows),
        b"hc_draws_v1" if rows <= 1025 => 32 + 11 * u64::from(rows),
        b"hc_society_v1" => super::pages::size(rows, block)? as u64 / 4,
        b"hc_history_v1" => super::rules::batch(rows, block)?.size() as u64 / 4,
        b"hc_memory_v1" if rows == memory::ROWS => memory::BYTES as u64 / 4,
        _ => {
            let mode = super::village::entry(entry).ok_or(Error::Input)?;
            let batch =
                crate::device::probe::Batch::new(mode, rows, block).map_err(|_| Error::Input)?;
            batch.size() as u64 / 4
        }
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

fn submit(
    device: &ffi::Device,
    command: ffi::Command,
    pending: &mut bool,
    stage: u32,
) -> Result<(), Error> {
    super::worker::permit(stage)?;
    device.check(0)?;
    // A timeout or failed sensor leaves admission closed for this process.
    *pending = true;
    let start = Instant::now();
    command.commit();
    wait(&command, start)?;
    *pending = false;
    Ok(())
}

fn generations(
    device: &ffi::Device,
    pipeline: &ffi::Pipeline,
    buffer: &mut ffi::Buffer,
    block: u32,
    pending: &mut bool,
) -> Result<[u8; ROOT], Error> {
    leases::sample(device, "upload", buffer, &[])?;
    let base = buffer.address()?;
    // SAFETY: nothing has been submitted and Rust has sole access.
    let bytes = unsafe { buffer.contents()? };
    let mut lease = memory::prepare(bytes, base, block)?;
    let index = device.encode(pipeline, buffer, memory::ROWS, block)?;
    submit(device, index, pending, 14)?;
    // SAFETY: Index completed. Validate the permutation and both boundaries before Step.
    let bytes = unsafe { buffer.contents()? };
    lease.indexed(bytes, base, block)?;
    eprintln!("Metal index rows={} width={block} verified", memory::ROWS);
    let header = *bytes.first_chunk::<ROOT>().ok_or(Error::Input)?;
    leases::sample(device, "index", buffer, &[])?;
    let first = device.encode(pipeline, buffer, memory::ROWS, block)?;
    submit(device, first, pending, 3)?;
    // SAFETY: command A completed before the scratch address is reused.
    lease.reuse(unsafe { buffer.contents()? }, base, block)?;
    leases::sample(device, "first", buffer, &[])?;
    let second = device.encode(pipeline, buffer, memory::ROWS, block)?;
    submit(device, second, pending, 4)?;
    // SAFETY: command B completed. Check both generations before readback.
    let [slot, offset, first, last] = lease.finish(unsafe { buffer.contents()? }, base, block)?;
    eprintln!(
        "Metal slot={slot} offset={offset} first_generation={first} last_generation={last} retired=1"
    );
    // SAFETY: both dispatches completed and the lease verified the full body.
    let pair = memory::samples(unsafe { buffer.contents()? })?;
    leases::sample(device, "second", buffer, &[])?;
    *pending = true;
    copies::exercise(device, &pair, Some(buffer))?;
    *pending = false;
    Ok(header)
}

fn idle() -> Result<std::sync::MutexGuard<'static, bool>, Error> {
    let pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    if *pending {
        return Err(Error::Dispatch);
    }
    Ok(pending)
}

pub(super) fn run(
    library: &[u8],
    entry: &CStr,
    frame: &mut [u8],
    rows: u32,
    block: u32,
) -> Result<String, Error> {
    shape(entry, frame.len(), rows, block)?;
    let mut pending = idle()?;
    super::worker::permit(1)?;
    pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let (pipeline, trace) = leases::pipeline(&device, library, entry, block)?;
    super::worker::permit(2)?;
    let mut buffer = device.buffer(frame)?;
    let header = if entry == c"hc_memory_v1" {
        Some(generations(
            &device,
            &pipeline,
            &mut buffer,
            block,
            &mut pending,
        )?)
    } else {
        let command = device.encode(&pipeline, &buffer, rows, block)?;
        submit(&device, command, &mut pending, 3)?;
        None
    };
    let root = header.as_slice().as_flattened();
    // SAFETY: command status confirms completion and no other owner exists.
    readback(frame, unsafe { buffer.contents()? }, root)?;
    drop(buffer);
    if let Some(trace) = trace {
        trace.finish(&device)?;
    }
    Ok(name)
}
