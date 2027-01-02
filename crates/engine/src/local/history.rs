//! Shared rule results from the two native transports.
use super::{LocalGpu, geometry, metal};
use crate::{Call, Error, Outcome, Refusal, Rule};

#[cfg(test)]
mod replay;
#[cfg(any(test, target_os = "macos"))]
mod split;
#[cfg(test)]
mod tests;

/// One device decision in input order. A refusal publishes no values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// Operation requested by the caller.
    pub rule: Rule,
    /// Typed rejection of this individual call, if any.
    pub refusal: Option<Refusal>,
    /// Device output words in wire order, excluding framing and padding.
    pub values: Vec<u32>,
}

impl Decision {
    fn checked(call: &Call, outcome: Option<Outcome<'_>>) -> Result<Self, Error> {
        let result = outcome.ok_or(Error::Reply)?;
        if result.rule != call.rule() {
            return Err(Error::Reply);
        }
        let values = result.values().collect::<Vec<_>>();
        if result.refusal.is_none() && !valid_layout(call, &values) {
            return Err(Error::Reply);
        }
        Ok(Self {
            rule: result.rule,
            refusal: result.refusal,
            values,
        })
    }
}

// Check only the published wire shape. The device alone evaluates the rule.
fn valid_layout(call: &Call, values: &[u32]) -> bool {
    match call.rule() {
        Rule::Timeline => crate::clock::valid_reply(call, values),
        Rule::Geography => crate::world_map::valid_reply(call, values),
        Rule::Resident => crate::resident::wire::valid_reply(call, values),
        Rule::Planning => crate::planning::valid_reply(call, values),
        Rule::Production => crate::production::valid_reply(call, values),
        Rule::Encounter => crate::encounter::valid_reply(call, values),
        Rule::Trade => crate::trade::valid_reply(call, values),
        Rule::Counter | Rule::Reflection => values.len() == 4,
        Rule::Draw => values.len() == 11,
        Rule::Branch => values.len() == 6,
        Rule::Join => matches!(values, [0] | [1, _, _]),
        Rule::Reconstruct => matches!(
            (values.first(), values.len()),
            (Some(0), 11) | (Some(1), 2) | (Some(2), 1)
        ),
        _ => false,
    }
}

impl LocalGpu {
    /// Evaluate supported History calls in order, preserving typed refusals.
    /// Metal submits one supervised command per nonempty library group,
    /// in History, Geography, Resident, Planning, Production, Encounter, Trade order.
    /// Results are returned only after all groups succeed.
    ///
    /// # Errors
    /// Accepts 1 to 1,025 calls and blocks of 64, 128 or 256 threads. Unsupported
    /// rules fail before submission. A transport or reply error discards the batch.
    pub fn evaluate(&self, calls: &[Call], block: u32) -> Result<Vec<Decision>, Error> {
        let replies = self.submit_history(calls, block)?;
        self.ledger.history(calls, &replies)?;
        Ok(replies)
    }

    fn submit_history(&self, calls: &[Call], block: u32) -> Result<Vec<Decision>, Error> {
        geometry(calls.len(), block)?;
        if calls.iter().any(|call| !metal::supports(call.rule())) {
            return Err(Error::Shape);
        }
        #[cfg(test)]
        if let Some(replies) = replay::lookup(calls) {
            return Ok(replies);
        }
        #[cfg(target_os = "linux")]
        {
            let output = self.gpu.evaluate(calls, block)?;
            calls
                .iter()
                .enumerate()
                .map(|(i, call)| Decision::checked(call, output.outcome(i)))
                .collect()
        }
        #[cfg(target_os = "macos")]
        {
            split::dispatch(calls, |group| {
                let input = crate::runner::history_input(group, block)?;
                metal::history(&self.worker, group.len() as u32, block, &input)
                    .map_err(super::metal_error)
            })
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(Error::Worker)
    }
}

#[cfg(any(test, target_os = "macos"))]
fn decisions(calls: &[Call], frame: &[u8]) -> Result<Vec<Decision>, Error> {
    let mode = crate::Mode::History;
    let stride = mode.stride() * 4;
    if frame.len() != calls.len() * stride {
        return Err(Error::Reply);
    }
    calls
        .iter()
        .zip(frame.chunks_exact(stride))
        .map(|(call, row)| Decision::checked(call, Outcome::decode(mode, crate::Record(row))))
        .collect()
}
