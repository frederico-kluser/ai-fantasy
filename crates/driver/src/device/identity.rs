//! Stable, process-local identity. Display is intentionally not implemented.

use super::Error;
use std::fmt;
use std::io::{Read, Write};

/// An opaque GPU UUID. Keep it out of reports, process arguments and logs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LocalId([u8; 16]);

impl fmt::Debug for LocalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalId([redacted])")
    }
}

impl LocalId {
    pub(super) fn new(bytes: [u8; 16]) -> Result<Self, Error> {
        if bytes == [0; 16] {
            return Err(Error::InvalidSelector);
        }
        Ok(Self(bytes))
    }

    /// Parse the complete GPU UUID, including the NVIDIA prefix.
    ///
    /// # Errors
    ///
    /// Abbreviations, wrong separators and zero identities are invalid.
    pub fn parse(token: &str) -> Result<Self, Error> {
        let text = token.strip_prefix("GPU-").ok_or(Error::InvalidSelector)?;
        if !text.is_ascii() || text.len() != 36 {
            return Err(Error::InvalidSelector);
        }
        let mut hex = text.split('-');
        let mut bytes = [0_u8; 16];
        let mut offset = 0;
        for length in [8, 4, 4, 4, 12] {
            let group = hex
                .next()
                .filter(|g| g.len() == length && g.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or(Error::InvalidSelector)?;
            for i in (0..length).step_by(2) {
                bytes[offset] =
                    u8::from_str_radix(&group[i..i + 2], 16).map_err(|_| Error::InvalidSelector)?;
                offset += 1;
            }
        }
        Self::new(bytes)
    }

    /// Write exactly one selector to a private worker pipe.
    ///
    /// # Errors
    ///
    /// Reject an incomplete write.
    pub fn send(self, pipe: &mut impl Write) -> Result<(), Error> {
        pipe.write_all(&self.0).map_err(|_| Error::Protocol)
    }

    /// Read exactly one selector from the owning supervisor's pipe.
    ///
    /// # Errors
    ///
    /// Reject a truncated or null identity.
    pub fn receive(pipe: &mut impl Read) -> Result<Self, Error> {
        let mut bytes = [0; 16];
        pipe.read_exact(&mut bytes).map_err(|_| Error::Protocol)?;
        Self::new(bytes)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Adapter {
    Integrated,
    Nvidia {
        id: LocalId,
        device: i32,
        eligible: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Chosen {
    pub id: LocalId,
    pub device: i32,
}

fn unique(list: &[Adapter]) -> Result<(), Error> {
    for (i, card) in list.iter().enumerate() {
        let Adapter::Nvidia { id, .. } = card else {
            continue;
        };
        if list[..i]
            .iter()
            .any(|a| matches!(a,Adapter::Nvidia{id:seen,..} if seen==id))
        {
            return Err(Error::Duplicate);
        }
    }
    Ok(())
}

pub(super) fn pick(list: &[Adapter], requested: Option<LocalId>) -> Result<Chosen, Error> {
    choose(list, requested, Error::Model)
}

pub(super) fn pick_local(list: &[Adapter]) -> Result<Chosen, Error> {
    choose(list, None, Error::Capability)
}

fn choose(
    list: &[Adapter],
    requested: Option<LocalId>,
    incompatible: Error,
) -> Result<Chosen, Error> {
    unique(list)?;
    let mut selected = None;
    let mut missing = Error::NoDevice;
    for &card in list {
        let Adapter::Nvidia {
            id,
            device,
            eligible,
        } = card
        else {
            continue;
        };
        if requested.is_some_and(|key| key != id) {
            missing = Error::UnknownSelector;
            continue;
        }
        if !eligible {
            if requested.is_some() {
                return Err(incompatible);
            }
            missing = incompatible;
            continue;
        }
        let choice = Chosen { id, device };
        if selected.replace(choice).is_some() {
            return Err(Error::Ambiguous);
        }
    }
    selected.ok_or(missing)
}
