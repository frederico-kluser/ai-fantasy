//! A private, fixed-size response from the matching worker binary.
//! Never forward untrusted stdout, struct padding or local IDs to reports.

use super::{ComputeCapability, Error, Limits, Policy, Profile, Stats};
use std::io::{Read, Write};

type Words = [u64; 17];
const ERRORS: [Error; 15] = [
    Error::Unavailable,
    Error::MissingSymbol,
    Error::NoDevice,
    Error::Permission,
    Error::Ambiguous,
    Error::Duplicate,
    Error::InvalidSelector,
    Error::UnknownSelector,
    Error::Model,
    Error::Capability,
    Error::Limits,
    Error::Memory,
    Error::Context,
    Error::Inventory,
    Error::Protocol,
];

fn error_words(error: Error) -> Words {
    let mut words = [0; 17];
    if let Error::Driver(code) = error {
        words[0] = 16;
        words[1] = u64::from(code as u32);
    } else {
        words[0] = ERRORS.iter().position(|e| *e == error).unwrap_or(14) as u64 + 1;
    }
    words
}

fn narrow<T: TryFrom<u64>>(value: u64) -> Result<T, Error> {
    T::try_from(value).map_err(|_| Error::Protocol)
}

impl Policy {
    // Keep success 0 and all error codes in the original positions.
    fn success(self) -> u64 {
        match self {
            Self::Reference => 0,
            Self::Local => 17,
        }
    }
}

impl Profile {
    fn words(self) -> Words {
        let l = self.stats.limits;
        let cc = self.stats.compute;
        let [bx, by, bz] = l.block.map(u64::from);
        let [gx, gy, gz] = l.grid.map(u64::from);
        [
            self.policy.success(),
            self.version.into(),
            self.nvidia as u64,
            self.intel as u64,
            cc.major.into(),
            cc.minor.into(),
            self.stats.bytes,
            l.threads.into(),
            bx,
            by,
            bz,
            gx,
            gy,
            gz,
            l.shared.into(),
            l.warp.into(),
            l.processors.into(),
        ]
    }

    /// Send an anonymous report or status to an isolated pipe.
    ///
    /// # Errors
    ///
    /// A failed write invalidates the response.
    pub fn send(result: Result<Self, Error>, mut pipe: impl Write) -> Result<(), Error> {
        let words = result.map_or_else(error_words, Self::words);
        for word in words {
            pipe.write_all(&word.to_le_bytes())
                .map_err(|_| Error::Protocol)?;
        }
        pipe.flush().map_err(|_| Error::Protocol)
    }

    /// Read a complete frame from the private worker and recheck its limits.
    ///
    /// # Errors
    ///
    /// Reject truncated frames, unknown tags and impossible measurements.
    pub fn receive(pipe: impl Read) -> Result<Self, Error> {
        Self::receive_for(pipe, Policy::Reference)
    }

    /// Read an opt-in simulation profile, rejecting a reference response.
    ///
    /// # Errors
    ///
    /// Reject a different policy, truncation or invalid measurements.
    pub fn receive_local(pipe: impl Read) -> Result<Self, Error> {
        Self::receive_for(pipe, Policy::Local)
    }

    fn receive_for(mut pipe: impl Read, policy: Policy) -> Result<Self, Error> {
        let mut data = [[0_u8; 8]; 17];
        pipe.read_exact(data.as_flattened_mut())
            .map_err(|_| Error::Protocol)?;
        let words = data.map(u64::from_le_bytes);
        match words[0] {
            tag if tag == policy.success() => Self::decode(words, policy),
            n @ 1..=15 => Err(ERRORS[n as usize - 1]),
            16 => Err(Error::Driver(narrow::<u32>(words[1])? as i32)),
            _ => Err(Error::Protocol),
        }
    }

    fn decode(w: Words, policy: Policy) -> Result<Self, Error> {
        let version = narrow(w[1])?;
        let nvidia = narrow::<usize>(w[2])?;
        let intel = narrow::<usize>(w[3])?;
        if version == 0 || nvidia == 0 || nvidia.saturating_add(intel) > 128 {
            return Err(Error::Protocol);
        }
        let compute = ComputeCapability {
            major: narrow(w[4])?,
            minor: narrow(w[5])?,
        };
        let limits = Limits {
            threads: narrow(w[7])?,
            block: [narrow(w[8])?, narrow(w[9])?, narrow(w[10])?],
            grid: [narrow(w[11])?, narrow(w[12])?, narrow(w[13])?],
            shared: narrow(w[14])?,
            warp: narrow(w[15])?,
            processors: narrow(w[16])?,
        };
        let stats = Stats {
            compute,
            bytes: w[6],
            limits,
        };
        stats.check()?;
        Ok(Self {
            policy,
            version,
            nvidia,
            intel,
            stats,
        })
    }
}
