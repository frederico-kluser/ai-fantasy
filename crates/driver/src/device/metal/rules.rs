//! Shared wire checks for the supervisor and the isolated History worker.
use super::{Error, counter, supports};
use crate::device::probe::Batch;
use hermeneutic_schema::{
    batch::Mode,
    rule::{MAX_INPUT, Rule},
};

pub(super) fn batch(count: u32, block: u32) -> Result<Batch, Error> {
    if count > counter::LIMIT as u32 {
        return Err(Error::Input);
    }
    Batch::new(Mode::History, count, block).map_err(|_| Error::Input)
}

pub(super) fn check(count: u32, block: u32, input: &[u8]) -> Result<Batch, Error> {
    let batch = batch(count, block)?;
    if input.len() != batch.input_bytes() {
        return Err(Error::Input);
    }
    // Only transport bounds and the allowlist. The GPU resolves each payload.
    for row in input.as_chunks::<{ 4 * Mode::History.inputs() }>().0 {
        let words = row.as_chunks::<4>().0;
        let rule = Rule::decode(u32::from_le_bytes(words[0])).ok_or(Error::Input)?;
        if !supports(rule) || u32::from_le_bytes(words[1]) as usize > MAX_INPUT {
            return Err(Error::Input);
        }
    }
    Ok(batch)
}

pub(super) fn verify(batch: Batch, frame: Vec<u8>, input: &[u8]) -> Result<Vec<u8>, Error> {
    batch
        .validate(&frame, input)
        .map_err(|_| Error::Verification)?;
    Ok(frame)
}
