//! Parent-owned HCPR pressure diagnostics. Page allocation and each GPU
//! command have separate permits. Only verified checkpoints may advance
//! the recovery record retained by the parent.

use super::probe::memory::publication::FRAME;

pub(crate) enum Action<'a> {
    Reserve,
    Grant(u32),
    Ack(u32, &'a [u8; FRAME]),
}

pub(crate) type Hook<'a> = &'a mut dyn FnMut(Action<'_>) -> bool;

#[cfg(test)]
mod tests;

mod wire;
use super::{
    Error, Ready,
    link::Receipt,
    probe::{Job, Probe, memory::publication::words},
};
use hermeneutic_memory::{
    pressure::{Case, Report, Supervisor},
    publication::verify_step,
};
pub use wire::serve;

fn publication(block: u32) -> Result<Job, Error> {
    Probe::publication(block)
        .map(Job::Memory)
        .map_err(|_| Error::Protocol)
}

fn acknowledge(
    state: &mut Supervisor,
    width: u32,
    event: u32,
    bytes: &[u8; FRAME],
    now: u64,
) -> Result<(), Error> {
    let frame = words(bytes);
    let index = event.checked_sub(1).ok_or(Error::Protocol)? as usize;
    verify_step(width, index, &frame).map_err(|_| Error::Protocol)?;
    let root = frame[10];
    state
        .ack(event, root, frame[24 + 8 * root as usize], now)
        .map_err(|_| Error::Protocol)
}

mod parent;
pub use parent::{Cause, Failure, watch, watch_with_receipt};
