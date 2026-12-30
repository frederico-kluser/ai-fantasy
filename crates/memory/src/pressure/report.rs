//! Final checks use the recorded milestones and an independent case matrix.

use super::{Case, EVENT_US, Error, LOW_DEVICE, RAM_READINGS, Reason, STOP_US};
use std::fmt::{self, Display, Formatter};

/// A copy of the parent's record, available even when the worker is lost.
/// All times are microseconds since the start of this attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    /// Selected attempt.
    pub case: Case,
    /// Last granted event, zero before the first grant.
    pub sent: u32,
    /// Last verified acknowledgment, zero before the first ACK.
    pub confirmed: u32,
    /// Last confirmed publication page.
    pub root: u32,
    /// Last confirmed revision, zero until a verified ACK exists.
    pub revision: u32,
    /// Admission probes denied within the injected readings.
    pub denied: u32,
    /// Time of the most recent grant, zero before the first.
    pub grant_us: u64,
    /// Time of the last verified ACK in the parent.
    pub ack_us: Option<u64>,
    /// Maximum measured grant-to-ACK interval over confirmed events.
    pub max_us: u64,
    /// Time of the first stop request, never an estimate of completion.
    pub stop_us: Option<u64>,
    /// Time at which the parent observed process termination.
    pub exit_us: Option<u64>,
    /// Whether the parent had to terminate the isolated worker.
    pub killed: bool,
    /// First reason for stopping.
    pub reason: Option<Reason>,
    /// First protocol error, retained even after reaping the worker.
    pub error: Option<Error>,
}

impl Report {
    pub(super) fn initial(case: Case) -> Self {
        Self {
            case,
            sent: 0,
            confirmed: 0,
            root: 0,
            revision: 0,
            denied: 0,
            grant_us: 0,
            ack_us: None,
            max_us: 0,
            stop_us: None,
            exit_us: None,
            killed: false,
            reason: None,
            error: None,
        }
    }

    fn matches(&self) -> bool {
        let expected = match self.case {
            Case::Control => (64, 64, 2, 3, 0, false, None),
            Case::Vram => (46, 46, 1, 2, 1, false, Some(Reason::Vram)),
            Case::Frozen => (47, 46, 1, 2, 0, true, Some(Reason::Frozen)),
            Case::Ram => (47, 47, 1, 2, 4, false, Some(Reason::Ram)),
        };
        let actual = (
            self.sent,
            self.confirmed,
            self.root,
            self.revision,
            self.denied,
            self.killed,
            self.reason,
        );
        actual == expected
    }

    fn cutoff(&self) -> Result<u64, Error> {
        let exit = self.exit_us.ok_or(Error::Evidence)?;
        match (self.case, self.stop_us) {
            (Case::Control, None) => Ok(exit),
            (Case::Control, Some(_)) | (_, None) => Err(Error::Evidence),
            (_, Some(stop)) => {
                bounded(exit, stop, STOP_US)?;
                Ok(stop)
            }
        }
    }

    /// Check the expected cut, the recovered publication, and the actual
    /// completion and exit observations. A normal control has no stop timer.
    ///
    /// # Errors
    ///
    /// Reject an incomplete attempt, unrequested termination, incorrect
    /// recovery point, reversed clock or exceeded deadline.
    pub fn verify(&self) -> Result<(), Error> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if !self.matches() {
            return Err(Error::Evidence);
        }
        let ack = self.ack_us.ok_or(Error::Evidence)?;
        let cutoff = self.cutoff()?;
        if self.max_us > EVENT_US || self.max_us > ack {
            return Err(Error::Deadline);
        }
        if self.case == Case::Frozen {
            // The marker is evidence of a stall, never an ACK for event 47.
            if ack > self.grant_us {
                return Err(Error::Clock);
            }
            bounded(cutoff, self.grant_us, EVENT_US)
        } else {
            if ack > cutoff {
                return Err(Error::Clock);
            }
            bounded(ack, self.grant_us, self.max_us)
        }
    }
}

fn bounded(later: u64, earlier: u64, limit: u64) -> Result<(), Error> {
    if later.checked_sub(earlier).ok_or(Error::Clock)? > limit {
        return Err(Error::Deadline);
    }
    Ok(())
}

struct Time(Option<u64>);

impl Display for Time {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(value) => value.fmt(out),
            None => out.write_str("-"),
        }
    }
}

impl Display for Report {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        write!(out, "case={} reason=", self.case as u32)?;
        match self.reason {
            Some(value) => write!(out, "{value:?}")?,
            None => out.write_str("-")?,
        }
        write!(
            out,
            " sent={} confirmed={} pending={} root={} revision={} denied={} grant_us={} ack_us={} max_us={} stop_us={} exit_us={} killed={}",
            self.sent,
            self.confirmed,
            self.sent.saturating_sub(self.confirmed),
            self.root,
            self.revision,
            self.denied,
            self.grant_us,
            Time(self.ack_us),
            self.max_us,
            Time(self.stop_us),
            Time(self.exit_us),
            self.killed
        )?;
        match self.reason {
            Some(Reason::Vram) => write!(out, " injected_vram_bytes={LOW_DEVICE}")?,
            Some(Reason::Ram) => {
                let [a, b, c, d] = RAM_READINGS;
                write!(out, " injected_ram_bytes=[{a},{b},{c},{d}]")?;
            }
            _ => (),
        }
        if let Some(error) = self.error {
            write!(out, " error={error}")?;
        }
        Ok(())
    }
}
