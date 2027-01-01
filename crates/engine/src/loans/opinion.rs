//! One private proposition stream. Give this module only the observations
//! authorized by the hearing or belief system at the current second.
use super::*;

/// Directed assessment of a locally identified proposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Address {
    /// Person receiving the evidence.
    pub observer: u32,
    /// Person being evaluated.
    pub evaluated: u32,
    /// Stable perceived proposition, independent of the delivery ID.
    pub proposition: u64,
}

/// Meaning received by this person, independent of objective settlement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Change {
    /// Verified performance by the deadline.
    Kept = 1,
    /// The observer learned of a missed deadline.
    Missed,
    /// The observer learned an explanation for the delay.
    Explained,
    /// The harmed party perceived a completed repair.
    Repaired,
    /// The harmed party personally chose to forgive.
    Forgiven,
    /// The earlier claim was withdrawn.
    Withdrawn,
}

/// A single private receipt, including any later correction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Notice {
    /// Consecutive local delivery number, starting at one.
    pub id: u32,
    /// World second of receipt, independent of the mentioned occurrence.
    pub at: u32,
    /// This exact private stream.
    pub address: Address,
    /// Perceived meaning.
    pub change: Change,
}

/// One credit profile's assessment of a fresh request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Evaluation {
    /// Active contribution of this proposition.
    pub contribution: i32,
    /// Stable trust plus this contribution, before clipping.
    pub total: i32,
    /// Bipolar points displayed in the range −10,000 through 10,000.
    pub shown: i32,
    /// Private willingness to offer credit. Actual approval still needs terms.
    pub answer: Act,
}

/// Detached personal view. There is no access to ledger balances or
/// information received by other people.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Judgment {
    /// Last private delivery, zero before the first.
    pub at: u32,
    /// Stable directed trust, unaffected by provisional news.
    pub stable: i32,
    /// Revisable personal evaluation.
    pub revised: Evaluation,
    /// Independent baseline from the original village credit profile.
    pub legacy: Evaluation,
    /// A past offense was perceived by the affected creditor.
    pub hurt: bool,
    /// The perceived harm still calls for repair.
    pub moral_debt: bool,
    /// Independent personal choice to forgive.
    pub forgiven: bool,
}

/// Applied change, including the zero effect of a redelivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Update {
    /// Difference between active contributions, before clipping.
    pub delta: i32,
    /// Resulting personal state.
    pub judgment: Judgment,
}

/// A single observer's revisable history of one proposition.
#[derive(Clone, Eq, PartialEq)]
pub struct Opinion {
    pub(super) words: Vec<u32>,
    pub(super) state: Judgment,
}

impl Opinion {
    /// Create the initial private evaluation from stable trust.
    ///
    /// # Errors
    /// Rejects self-evaluation, out-of-range trust or device failures.
    pub fn open(
        gpu: &LocalGpu,
        address: Address,
        creditor: u32,
        stable: i32,
        block: u32,
    ) -> Result<Self> {
        let mut words = vec![0; HEAD];
        words[0] = 1;
        words[2..6].copy_from_slice(&wire::address(address));
        words[6] = stable as u32;
        words[7] = creditor;
        Self::resolve(gpu, words, block).map(|p| p.0)
    }

    /// Incorporate one authorized observation. An exact replay returns zero.
    ///
    /// # Errors
    /// Rejects forged identity, out-of-order time, replaced content and failures.
    pub fn receive(&mut self, gpu: &LocalGpu, notice: Notice, block: u32) -> Result<Update> {
        let mut row = [0; ROW];
        row[..2].copy_from_slice(&[notice.id, notice.at]);
        row[2..6].copy_from_slice(&wire::address(notice.address));
        row[6] = notice.change as u32;
        let words = wire::append(&self.words, row);
        let (next, delta) = Self::resolve(gpu, words, block)?;
        *self = next;
        Ok(Update {
            delta,
            judgment: self.state,
        })
    }

    fn resolve(gpu: &LocalGpu, words: Vec<u32>, block: u32) -> Result<(Self, i32)> {
        let out = gpu.resolve(Program::Loans, &words, block)?;
        reply::opinion(words, &out)
    }

    /// Current personal judgment.
    #[must_use]
    pub fn state(&self) -> Judgment {
        self.state
    }

    /// Identity of the observation stream.
    #[must_use]
    pub fn address(&self) -> Address {
        Address {
            observer: self.words[2],
            evaluated: self.words[3],
            proposition: wire::wide(&self.words, 4),
        }
    }

    /// Save this person's input history separately from the financial journal.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        wire::pack(&self.words)
    }

    /// Replay a private history on the device.
    ///
    /// # Errors
    /// Rejects bad framing, financial journals, invalid deliveries or device failures.
    pub fn reopen(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        Self::resolve(gpu, wire::parse(bytes, 1)?, block).map(|p| p.0)
    }
}
