//! Trusted packaged-world coordinator. Keep origins, checkpoints and the
//! internal ledgers out of the game connection. Install only complete
//! packages from a trusted source. HCU1 detects damage, not authorship.
use crate::{
    households::{Market, Terms},
    repair::month::Month,
    shifts::Schedule,
    world::{Error, wire},
};

mod inspection;
mod session;
mod tape;
pub use inspection::{Transaction, transactions};
pub use session::Session;

const OPENING: u64 = 0x4558_4530_3200_0001;
const FORMAT: &[u8] = b"CAL-02/1;100;4096;1000000;60;1;1;3;75;16;200,60,60;adaptive;42;80";
const TERMS: Terms = Terms {
    hours: 3,
    calls: [200, 60, 60],
    cycles: 16,
    minimum_skill: 0,
    learned: true,
};

/// The original, unadvanced village, including the initial private draws.
#[derive(Clone, Eq, PartialEq)]
pub struct Origin(Market);

impl Origin {
    /// Pack an existing, device-formed regular village. The creator must
    /// compare the installed image with this original before distribution.
    ///
    /// # Errors
    /// Rejects any world not exactly represented by this release profile.
    pub fn seal(market: &Market) -> Result<Vec<u8>, Error> {
        let s = market.schedule();
        let residents: Vec<u8> = s
            .opening()?
            .into_iter()
            .flatten()
            .flat_map(u32::to_le_bytes)
            .collect();
        let seed = s.clock().seed.to_le_bytes();
        let image = wire::envelope(OPENING, &[FORMAT, &seed, &residents])?;
        if Self::read(&image)?.market() != market {
            return Err(Error::Mismatch);
        }
        Ok(image)
    }

    /// Decode an installed opening without invoking any authoring tool.
    ///
    /// # Errors
    /// Refuses the wrong profile, a damaged roster or a noncanonical frame.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let parts = wire::sections(OPENING, bytes)?;
        let &[FORMAT, seed, people] = parts.as_slice() else {
            return Err(Error::Rules);
        };
        if people.len() != 100 * 12 * 4 {
            return Err(Error::Format);
        }
        let seed = u64::from_le_bytes(seed.try_into().map_err(|_| Error::Format)?);
        if !matches!(seed, 98711 | 98713) {
            return Err(Error::Rules);
        }
        let words: Vec<_> = people
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect();
        let s = Schedule::restore(seed, words.as_chunks().0)?;
        Ok(Self(Market::restored(s)))
    }

    /// Trusted comparison with the internal formation.
    #[must_use]
    pub fn market(&self) -> &Market {
        &self.0
    }

    /// Start at the confirmed formation midnight under the frozen recipe.
    ///
    /// # Errors
    /// Refuses an incompatible market.
    pub fn month(&self) -> Result<Month, Error> {
        Month::open(self.0.clone(), TERMS).map_err(|_| Error::Rules)
    }
}
