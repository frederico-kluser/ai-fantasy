//! The journal owns the original colony. Rehydration runs every recorded
//! command on the device and compares its outputs before returning anything.
use super::{
    tape::{self, Step, Tape},
    *,
};
use crate::{
    LocalGpu,
    game::session::village::{self, Village},
    society::SocietyError,
};

/// An installed session. Never expose a checkpoint or private cut to the game.
/// The host may clone a checkpoint to compare futures in separate processes.
#[derive(Clone)]
pub struct Session {
    width: u32,
    game: Village,
    tape: Tape,
}

fn refusal(e: village::Error) -> Error {
    match e {
        village::Error::Command | village::Error::Conflict | village::Error::Closed => {
            Error::Format
        }
        village::Error::Device(SocietyError::Refused(_)) => Error::Format,
        village::Error::Device(device) => Error::Device(device),
        village::Error::World(_) => Error::Mismatch,
    }
}

impl Session {
    /// Load the sealed formation and verify presenter permissions on the device.
    ///
    /// # Errors
    /// Rejects stale profiles, malformed openings and failed authorization.
    pub fn open(gpu: &mut LocalGpu, width: u32, image: &[u8]) -> Result<Self, Error> {
        let month = Origin::read(image)?.month()?;
        let (game, trace) = gpu.capture(|gpu| Village::open(gpu, month, width));
        Ok(Self {
            width,
            game: game.map_err(refusal)?,
            tape: Tape::new(image.to_owned(), trace)?,
        })
    }

    /// Coordinator-only unfiltered state at the latest settled midnight or pause.
    #[must_use]
    pub fn private(&self) -> &Village {
        &self.game
    }

    /// Process one game command. A change must be durably stored by the
    /// trusted coordinator before replying. Queries and retries do not append.
    ///
    /// # Errors
    /// Returns [Error::Format] for rejected requests. No refusal moves the session.
    pub fn apply(&mut self, gpu: &mut LocalGpu, line: &str) -> Result<(String, bool), Error> {
        if tape::step(line.as_bytes())? != Step::Game(line) {
            return Err(Error::Format);
        }
        let mut next = self.game.clone();
        let (reply, trace) = gpu.capture(|device| next.apply(device, line, self.width));
        let (answer, changed) = reply.map_err(refusal)?;
        if changed {
            if line.starts_with("LOCATE ") {
                self.tape
                    .room(next.month().days().len(), next.pending().is_some())?;
            }
            self.tape.add(line, &answer, trace)?;
            self.game = next;
        } else if !trace.is_empty() || self.game != next {
            return Err(Error::Mismatch);
        }
        Ok((answer, changed))
    }

    /// Reissue a pending journey under an unused branch ID selected by the host.
    ///
    /// # Errors
    /// Refuses non-increasing IDs, closed tickets and exhausted archives.
    pub fn fork(&mut self, branch: u64) -> Result<(), Error> {
        let mut next = self.game.clone();
        next.fork(branch).map_err(refusal)?;
        self.tape.room(next.month().days().len(), true)?;
        self.tape.fork(branch)?;
        self.game = next;
        Ok(())
    }

    /// Export the entire transcript including pending requests and source data.
    ///
    /// # Errors
    /// Rejects invalid sizes before publishing a partial history.
    pub fn save(&self) -> Result<Vec<u8>, Error> {
        self.tape.save()
    }

    /// Replay a private cut against the trusted, independently installed image.
    /// Inputs and responses are confirmed at the same logical order. No
    /// simulation decision is inferred from the file or accepted from a host.
    ///
    /// # Errors
    /// Propagates corruption, an incompatible world, divergence or GPU failure.
    pub fn resume(
        gpu: &mut LocalGpu,
        width: u32,
        image: &[u8],
        bytes: &[u8],
    ) -> Result<Self, Error> {
        let steps = tape::read(image, bytes)?;
        let mut game = Self::open(gpu, width, image)?;
        for step in steps {
            match step {
                Step::Game(line) => {
                    game.apply(gpu, line)?;
                }
                Step::Fork(branch) => game.fork(branch)?,
            }
        }
        game.tape.verify(bytes)?;
        Ok(game)
    }
}
