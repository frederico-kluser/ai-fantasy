//! Food production at one workstation. The GPU closes a granted work interval,
//! consumes its inputs and transfers wages in a single transition.
//!
//! Keep the returned workshop **and** worker account for the next shift.
//! For a ready [occupation](crate::world_map::Occupation), the starting stock
//! at its supply place is the unallocated remainder. The portions already
//! assigned to households belong to them.

use crate::{Call, Error, LocalGpu, Refusal, Rule, clock::Resolution, world_map::FoodSupply};

#[cfg(test)]
mod tests;

/// Clock phase reserved for shifts. Use the station's food place as the resource.
pub const WORK_PHASE: u32 = 1;

const INPUT: usize = 23;
const OUTPUT: usize = 15;

/// Shared inputs, food and employer account for one serial workstation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Workshop {
    /// Current version after the last posted shift, practice or repair.
    pub revision: u32,
    /// End of the last occupied interval in whole world seconds.
    pub closed_at: u64,
    /// Unallocated food held at the station's place.
    pub food: FoodSupply,
    /// Available whole units of one material.
    pub inputs: u32,
    /// Employer's available money in whole accounting units.
    pub cash: u32,
}

/// Personal account receiving the wage of a resolved shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Worker {
    /// Resident ID. Must match the actor of the work event.
    pub id: u32,
    /// Available money in the same units as [Workshop::cash].
    pub cash: u32,
}

/// Terms and attendance of one shift. Only complete production cycles settle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    /// Station revision against which this work was booked.
    pub revision: u32,
    /// Worker account before payment.
    pub worker: Worker,
    /// Resolution of the work event, including its start, due time and grant.
    /// Must carry [WORK_PHASE] and the station's food place as its resource.
    pub work: Resolution,
    /// Positive number of whole work seconds per portion.
    pub seconds_per_portion: u32,
    /// Positive material cost of one portion.
    pub inputs_per_portion: u32,
    /// Positive wage per second of completed work, independent of yield.
    pub wage_per_second: u32,
}

/// A complete settlement. All amounts refer to a single granted shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Production {
    /// Next station state after consumption, production and payment.
    pub workshop: Workshop,
    /// Worker account after payment.
    pub worker: Worker,
    /// Stable ID of the closed work event.
    pub event: u64,
    /// Whole seconds of work paid.
    pub seconds: u32,
    /// New portions added to the station's stock.
    pub produced: u32,
    /// Material units deducted from the station.
    pub consumed: u32,
    /// Money transferred from the employer to the worker.
    pub paid: u32,
}

/// Failure of a shift. The caller retains both original accounts and stocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductionError {
    /// Unsupported dispatch, supervisor fault or inconsistent receipt.
    Transport(Error),
    /// The device rejected this shift and published no settlement.
    Refused(Refusal),
}

impl From<Error> for ProductionError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

impl Shift {
    fn encode(self, station: Workshop, now: u64) -> Result<Call, Error> {
        let event = self.work.event;
        if event.phase != WORK_PHASE || event.resource != station.food.place {
            return Err(Error::Shape);
        }
        let words = [
            station.revision,
            station.closed_at as u32,
            (station.closed_at >> 32) as u32,
            station.food.place,
            station.food.portions,
            station.inputs,
            station.cash,
            self.worker.id,
            self.worker.cash,
            self.revision,
            event.id as u32,
            (event.id >> 32) as u32,
            event.actor,
            u32::from(self.work.granted),
            event.start as u32,
            (event.start >> 32) as u32,
            event.due as u32,
            (event.due >> 32) as u32,
            now as u32,
            (now >> 32) as u32,
            self.seconds_per_portion,
            self.inputs_per_portion,
            self.wage_per_second,
        ];
        Call::new(Rule::Production, &words)
    }
}

fn join(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

impl Production {
    fn decode(values: &[u32]) -> Result<Self, Error> {
        let row: &[u32; OUTPUT] = values.try_into().map_err(|_| Error::Reply)?;
        Ok(Self {
            workshop: Workshop {
                revision: row[0],
                closed_at: join(row[1], row[2]),
                food: FoodSupply {
                    place: row[3],
                    portions: row[4],
                },
                inputs: row[5],
                cash: row[6],
            },
            worker: Worker {
                id: row[7],
                cash: row[8],
            },
            event: join(row[9], row[10]),
            seconds: row[11],
            produced: row[12],
            consumed: row[13],
            paid: row[14],
        })
    }
}

// Only check identities and conservation equations on an already published row.
// A malformed success cannot be turned into a local decision or partial payment.
fn identities(input: &[u32; INPUT], out: &[u32; OUTPUT]) -> bool {
    input[0] == input[9]
        && input[0].checked_add(1) == Some(out[0])
        && input[3] == out[3]
        && input[7] == input[12]
        && input[7] == out[7]
        && input[13] == 1
        && input[10..12] == out[9..11]
        && input[16..18] == out[1..3]
}

fn interval(input: &[u32; INPUT], out: &[u32; OUTPUT]) -> bool {
    let start = join(input[14], input[15]);
    let end = join(out[1], out[2]);
    start >= join(input[1], input[2])
        && end <= join(input[18], input[19])
        && start.checked_add(u64::from(out[11])) == Some(end)
        && out[11..].iter().all(|&amount| amount > 0)
        && out[12].checked_mul(input[20]) == Some(out[11])
}

fn conserved(input: &[u32; INPUT], out: &[u32; OUTPUT]) -> bool {
    input[4].checked_add(out[12]) == Some(out[4])
        && out[5].checked_add(out[13]) == Some(input[5])
        && out[6].checked_add(out[14]) == Some(input[6])
        && input[8].checked_add(out[14]) == Some(out[8])
        && out[12].checked_mul(input[21]) == Some(out[13])
        && out[11].checked_mul(input[22]) == Some(out[14])
}

pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    let Ok(input) = <&[u32; INPUT]>::try_from(&call.fields[2..]) else {
        return false;
    };
    let Ok(out) = <&[u32; OUTPUT]>::try_from(values) else {
        return false;
    };
    identities(input, out) && interval(input, out) && conserved(input, out)
}

impl LocalGpu {
    /// Close one shift at an observed world time in whole seconds.
    ///
    /// The game supplies an actual work [Resolution] for this workstation.
    /// Use the returned state for the next operation, serializing all updates
    /// to this station and worker. Two independent calls on old copies of the
    /// same state are independent simulations.
    ///
    /// # Errors
    /// A mismatched phase or station resource is a transport [Error::Shape].
    /// The device refuses stale revisions, a different actor, work without a grant,
    /// overlapping or unfinished shifts and fractional production cycles.
    /// Missing inputs, insufficient cash, zero rates and arithmetic overflow
    /// also refuse the entire shift. The elapsed time and amounts must fit
    /// in 32 bits. A transport failure yields no settlement.
    pub fn produce(
        &self,
        workshop: Workshop,
        shift: Shift,
        now: u64,
        block: u32,
    ) -> Result<Production, ProductionError> {
        let call = shift.encode(workshop, now)?;
        let replies = self.evaluate(&[call], block)?;
        let [reply] = replies.as_slice() else {
            return Err(Error::Reply.into());
        };
        if let Some(reason) = reply.refusal {
            return Err(ProductionError::Refused(reason));
        }
        Ok(Production::decode(&reply.values)?)
    }
}
