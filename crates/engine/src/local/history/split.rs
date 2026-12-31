//! Physical row receipts bind their indices. Reorder only decoded decisions,
//! after the supervisor has checked each complete frame in its original order.
use super::{Call, Decision, Error, Rule, decisions};

// Each group uses one reviewed image. A worker independently validates
// every tag before selecting the library for a physical frame.
fn group(call: &Call) -> usize {
    match call.rule() {
        Rule::Geography => 1,
        Rule::Resident => 2,
        Rule::Planning => 3,
        Rule::Production => 4,
        Rule::Encounter => 5,
        Rule::Trade => 6,
        _ => 0,
    }
}

pub(super) fn dispatch(
    calls: &[Call],
    mut send: impl FnMut(&[Call]) -> Result<Vec<u8>, Error>,
) -> Result<Vec<Decision>, Error> {
    let mut submit = |batch: &[Call]| decisions(batch, &send(batch)?);
    let first = group(calls.first().ok_or(Error::Shape)?);
    if calls.iter().all(|call| group(call) == first) {
        return submit(calls);
    }

    // Call clones share their immutable input. Keep relative order within
    // each group even for repeated tags and individual device refusals.
    let mut groups = [const { Vec::new() }; 7];
    for call in calls {
        groups[group(call)].push(call.clone());
    }
    let mut replies = [const { Vec::new() }; 7];
    for (batch, answer) in groups.into_iter().zip(&mut replies) {
        if !batch.is_empty() {
            *answer = submit(&batch)?;
        }
    }
    let mut streams = replies.map(Vec::into_iter);
    calls
        .iter()
        .map(|call| streams[group(call)].next().ok_or(Error::Reply))
        .collect()
}
