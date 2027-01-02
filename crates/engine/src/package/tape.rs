//! Private HCU1 transcript. Only commands are replay inputs. The output
//! sections are compared byte-for-byte after fresh supervised dispatches.
use super::*;
use crate::world::LIMIT;
use std::sync::Arc;

#[cfg(test)]
mod tests;

const SAVE: u64 = 0x4558_4530_3200_0002;
const COUNT: usize = 256;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Step<'a> {
    Game(&'a str),
    Fork(u64),
}

pub(super) fn step(data: &[u8]) -> Result<Step<'_>, Error> {
    if !(1..=256).contains(&data.len()) || data.iter().any(|b| !(32..=126).contains(b)) {
        return Err(Error::Format);
    }
    let line = std::str::from_utf8(data).map_err(|_| Error::Format)?;
    let Some(n) = line.strip_prefix('@') else {
        return Ok(Step::Game(line));
    };
    let branch = n.parse::<u64>().map_err(|_| Error::Format)?;
    if branch == 0 || n != branch.to_string() {
        return Err(Error::Format);
    }
    Ok(Step::Fork(branch))
}

pub(super) fn parts<'a>(image: &[u8], data: &'a [u8]) -> Result<Vec<&'a [u8]>, Error> {
    let parts = wire::sections(SAVE, data)?;
    let [world, catalog, actions @ ..] = parts.as_slice() else {
        return Err(Error::Format);
    };
    if *world != image {
        return Err(Error::Mismatch);
    }
    if catalog.len() % 4 != 0 || actions.len() > COUNT {
        return Err(Error::Format);
    }
    Ok(parts)
}

pub(super) fn read<'a>(image: &[u8], data: &'a [u8]) -> Result<Vec<Step<'a>>, Error> {
    parts(image, data)?[2..]
        .iter()
        .map(|row| {
            let fields = wire::split(row)?;
            match fields.as_slice() {
                [line, _, _] => step(line),
                _ => Err(Error::Format),
            }
        })
        .collect()
}

#[derive(Clone)]
pub(super) struct Tape {
    frames: Vec<Arc<[u8]>>,
    bytes: usize,
}

impl Tape {
    pub(super) fn new(image: Vec<u8>, catalog: Vec<u8>) -> Result<Self, Error> {
        let mut out = Self {
            frames: vec![],
            bytes: 32,
        };
        out.push(image)?;
        out.push(catalog)?;
        Ok(out)
    }

    fn push(&mut self, row: Vec<u8>) -> Result<(), Error> {
        let size = self.bytes + 8 + row.len();
        if row.is_empty() || size > LIMIT || self.frames.len() >= COUNT + 2 {
            return Err(Error::Format);
        }
        self.frames.push(Arc::from(row));
        self.bytes = size;
        Ok(())
    }

    pub(super) fn add(&mut self, line: &str, reply: &str, trace: Vec<u8>) -> Result<(), Error> {
        if step(line.as_bytes())? != Step::Game(line) {
            return Err(Error::Format);
        }
        self.push(wire::records(&[line.as_bytes(), reply.as_bytes(), &trace])?)
    }

    // A camera move or an extra branch must never displace an unpaid
    // response. Every remaining day needs at most WAIT and REPORT.
    pub(super) fn room(&self, days: usize, pending: bool) -> Result<(), Error> {
        let left = 30usize.checked_sub(days).ok_or(Error::Format)?;
        let required = (2 * left).saturating_sub(usize::from(pending));
        if self.frames.len() + required >= COUNT + 2 {
            return Err(Error::Format);
        }
        Ok(())
    }

    pub(super) fn fork(&mut self, id: u64) -> Result<(), Error> {
        if id == 0 {
            return Err(Error::Format);
        }
        self.push(wire::records(&[
            format!("@{id}").as_bytes(),
            b"fork",
            &id.to_le_bytes(),
        ])?)
    }

    pub(super) fn save(&self) -> Result<Vec<u8>, Error> {
        wire::envelope(SAVE, &self.frames)
    }

    pub(super) fn verify(&self, expected: &[u8]) -> Result<(), Error> {
        if expected != self.save()? {
            return Err(Error::Mismatch);
        }
        Ok(())
    }
}
