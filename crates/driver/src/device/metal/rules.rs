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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Library {
    History,
    Geography,
    Resident,
    Planning,
    Production,
    Encounter,
    Trade,
}

fn library(row: &[u8; 4 * Mode::History.inputs()]) -> Result<Library, Error> {
    let words = row.as_chunks::<4>().0;
    let rule = Rule::decode(u32::from_le_bytes(words[0])).ok_or(Error::Input)?;
    if !supports(rule) || u32::from_le_bytes(words[1]) as usize > MAX_INPUT {
        return Err(Error::Input);
    }
    Ok(match rule {
        Rule::Geography => Library::Geography,
        Rule::Resident => Library::Resident,
        Rule::Planning => Library::Planning,
        Rule::Production => Library::Production,
        Rule::Encounter => Library::Encounter,
        Rule::Trade => Library::Trade,
        _ => Library::History,
    })
}

pub(super) fn check(count: u32, block: u32, input: &[u8]) -> Result<Batch, Error> {
    admit(count, block, input).map(|(batch, _)| batch)
}

// The parent and worker validate the entire physical command independently.
// Library selection is derived from the rule tags, never from an IPC option.
pub(super) fn admit(count: u32, block: u32, input: &[u8]) -> Result<(Batch, Library), Error> {
    let batch = batch(count, block)?;
    if input.len() != batch.input_bytes() {
        return Err(Error::Input);
    }
    let rows = input.as_chunks::<{ 4 * Mode::History.inputs() }>().0;
    let (first, rest) = rows.split_first().ok_or(Error::Input)?;
    let image = library(first)?;
    for row in rest {
        if library(row)? != image {
            return Err(Error::Input);
        }
    }
    Ok((batch, image))
}

pub(super) fn verify(batch: Batch, frame: Vec<u8>, input: &[u8]) -> Result<Vec<u8>, Error> {
    batch
        .validate(&frame, input)
        .map_err(|_| Error::Verification)?;
    Ok(frame)
}

#[cfg(test)]
mod tests;
