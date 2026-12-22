//! The private pipe contains no CUDA handles, filenames or free text.
use super::{EXPECTED, Fault, MIN_FREE, NOT_FOUND, Receipt, Stage};
use std::io::{Read, Write};

const STAGES: [Stage; 10] = [
    Stage::Protocol,
    Stage::Create,
    Stage::Memory,
    Stage::Load,
    Stage::Entry,
    Stage::Binary,
    Stage::Missing,
    Stage::Unload,
    Stage::Destroy,
    Stage::Idle,
];

fn encode(i: i32) -> u64 {
    u64::from(i as u32)
}
fn decode(v: u64) -> Result<i32, Fault> {
    u32::try_from(v)
        .map(|i| i as i32)
        .map_err(|_| Fault::protocol())
}

const VERSION: u64 = 1;

impl Receipt {
    /// Send a fixed-size, versioned load result on the worker pipe.
    ///
    /// # Errors
    ///
    /// Fail if any portion is lost.
    pub fn send(result: Result<Self, Fault>, mut pipe: impl Write) -> std::io::Result<()> {
        let mut frame = [0_u64; 10];
        frame[0] = VERSION;
        match result {
            Ok(r) => {
                frame[6] = r.context_free;
                frame[7] = r.module_free;
                frame[8] = encode(EXPECTED);
                frame[9] = encode(NOT_FOUND);
            }
            Err(f) => {
                frame[1] = f.step as u64;
                frame[2] = encode(f.code);
                frame[3..6].copy_from_slice(&f.cleanup.map(encode));
            }
        }
        for word in frame {
            pipe.write_all(&word.to_le_bytes())?;
        }
        pipe.flush()
    }

    /// Receive only a completely verified success or an explicit fault.
    ///
    /// # Errors
    ///
    /// Reject corrupted frames, late failures and invalid telemetry.
    pub fn receive(mut pipe: impl Read) -> Result<Self, Fault> {
        let mut data = [[0; 8]; 10];
        pipe.read_exact(data.as_flattened_mut())
            .map_err(|_| Fault::protocol())?;
        let w = data.map(u64::from_le_bytes);
        if w[0] != VERSION {
            return Err(Fault::protocol());
        }
        if w[1] != 0 {
            let step = STAGES
                .iter()
                .find(|s| **s as u64 == w[1])
                .ok_or_else(Fault::protocol)?;
            return Err(Fault {
                step: *step,
                code: decode(w[2])?,
                cleanup: [decode(w[3])?, decode(w[4])?, decode(w[5])?],
            });
        }
        if w[2..6] != [0; 4] || w[6] < MIN_FREE || w[7] < MIN_FREE {
            return Err(Fault::protocol());
        }
        if decode(w[8])? != EXPECTED || decode(w[9])? != NOT_FOUND {
            return Err(Fault::protocol());
        }
        Ok(Self {
            context_free: w[6],
            module_free: w[7],
        })
    }
}
