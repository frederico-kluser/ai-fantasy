//! A private reading of one promise. No money moves during this query.
use super::*;
use crate::{
    encounter::{Encounter, Outcome},
    resident::{Perception, Signal},
    scene::{Act, dialogue::Hearing},
};

/// The evidence available to a particular reader at the counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Promise {
    /// No access to this transaction, including fragmentary hearing.
    Unknown,
    /// Payment promised, deadline still inclusive.
    Open,
    /// Paid no later than the deadline.
    Kept,
    /// Deadline missed and principal still owed.
    Broken,
    /// Paid after the deadline.
    Late,
}

/// Private answer to a new request for credit from the same buyer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreditReview {
    /// What this reader knows of the earlier sale.
    pub promise: Promise,
    /// Trust towards this buyer, independent of the reader's permanent traits.
    pub trust: i32,
    /// Acceptance or refusal. Acceptance alone does not transfer a portion.
    pub answer: Act,
    /// Receipt for [LocalGpu::advance_residents] at the reader's cut, if heard.
    pub memory: Option<Perception>,
}

fn hearing(turn: &Encounter, id: u32) -> u32 {
    match turn.witness(id).map(|view| view.hearing) {
        Some(Hearing::Direct { .. }) => 1,
        Some(Hearing::Fragment { .. }) => 2,
        _ => 0,
    }
}

impl Sale {
    pub(super) fn review(&self, turn: &Encounter, plan: &MealPlan) -> Result<Call, Error> {
        let Outcome::Spoken { speech, event } = turn.outcome() else {
            return Err(Error::Shape);
        };
        if self.bought_at != turn.at() || self.event == event {
            return Err(Error::Shape);
        }
        let speaker = turn.person(speech.author).ok_or(Error::Shape)?;
        let pair = |n: u64| [n as u32, (n >> 32) as u32];
        let mut words = vec![4];
        words.extend(pair(self.event));
        words.extend([self.owner, self.place]);
        words.extend(pair(self.bought_at));
        words.extend(pair(self.due.unwrap_or(0)));
        words.extend(pair(self.paid_at.unwrap_or(0)));
        words.extend(pair(self.last));
        words.extend([speaker, turn.place, hearing(turn, plan.actor())]);
        words.extend([plan.actor(), plan.place()]);
        words.extend(pair(plan.at()));
        words.extend([plan.initial_trust() as u32, (speech.act == Act::Ask) as u32]);
        Call::new(Rule::Trade, &words)
    }
}

fn identities(x: &[u32; 22], y: &[u32; 9]) -> bool {
    x[..3] == y[..3]
        && (x[3], x[4]) == (x[13], x[14])
        && x[3] != x[16]
        && (x[16], x[3]) == (y[3], y[4])
        && x[21] == 1
}

fn dates(x: &[u32; 22]) -> bool {
    let time = |i: usize| (x[i + 1], x[i]);
    let (sold, due, paid, last, now) = (time(5), time(7), time(9), time(11), time(18));
    sold < due && sold <= last && last <= now && (paid == (0, 0) || (sold < paid && paid <= last))
}

// A status disclosed by the GPU must agree with the monetary receipt.
fn supported(x: &[u32; 22], y: &[u32; 9]) -> bool {
    let due = (x[8], x[7]);
    let paid = (x[10], x[9]);
    let now = (x[19], x[18]);
    match (y[5], y[8]) {
        (1, 11) => paid == (0, 0) && now <= due,
        (2, 10) => paid != (0, 0) && paid <= due,
        (3, 1) => paid == (0, 0) && due < now,
        (4, 1) => paid > due,
        _ => false,
    }
}

// Reject a contradictory pair, including a changed answer on a withheld row.
// Never repair the answer or derive a decision when the device failed.
fn coherent(y: &[u32; 9]) -> bool {
    matches!(
        (y[6] as i32, y[7]),
        (-10000..=-3000, 12) | (-2999..=10000, 11)
    )
}

pub(super) fn valid(input: &[u32], values: &[u32]) -> bool {
    let (Ok(x), Ok(y)) = (input.try_into(), values.try_into()) else {
        return false;
    };
    if !identities(x, y) || !dates(x) || x[15] > 2 {
        return false;
    }
    if (x[20] as i32).unsigned_abs() > 10000 || !coherent(y) {
        return false;
    }
    if x[15] != 1 || x[4] != x[17] {
        return (y[5], y[6], y[8]) == (0, x[20], 0);
    }
    supported(x, y)
}

impl CreditReview {
    pub(super) fn read(row: &[u32], place: u32, at: u64) -> Result<Self, Error> {
        let y: &[u32; 9] = row.try_into().map_err(|_| Error::Reply)?;
        let promise = match y[5] {
            0 => Promise::Unknown,
            1 => Promise::Open,
            2 => Promise::Kept,
            3 => Promise::Broken,
            4 => Promise::Late,
            _ => return Err(Error::Reply),
        };
        let signal = match y[8] {
            0 => None,
            1 => Some(Signal::Threat),
            10 => Some(Signal::Gain),
            11 => Some(Signal::Surprise),
            _ => return Err(Error::Reply),
        };
        Ok(Self {
            promise,
            trust: y[6] as i32,
            answer: Act::from_id(y[7]).ok_or(Error::Reply)?,
            memory: signal.map(|signal| Perception {
                id: u64::from(y[1]) | u64::from(y[2]) << 32,
                recipient: y[3],
                source: Some(y[4]),
                subject: place,
                signal,
                importance: 3000,
                fidelity: 10000,
                at,
            }),
        })
    }
}

impl LocalGpu {
    /// Resolve the reader's reply to a fresh request about a single prior debt.
    /// Supply the latest receipt, the buyer's public question at the sale and
    /// the reader's current plan, all from the same branch. The coordinator
    /// binds the specific question to the sale. Apply a returned
    /// perception once per event and cut. Repeating the query has no effects.
    ///
    /// # Errors
    /// Rejects wrong speakers, places or cuts, cash sales, self-review and
    /// transport failures. Missing access gives [Promise::Unknown].
    pub fn review_credit(
        &self,
        sale: &Sale,
        turn: &Encounter,
        reader: &MealPlan,
        block: u32,
    ) -> Result<CreditReview, TradeError> {
        let call = sale.review(turn, reader)?;
        let row = result(self.evaluate(&[call], block)?)?;
        Ok(CreditReview::read(&row, sale.place, reader.at())?)
    }
}
