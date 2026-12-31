//! Physical row receipts bind their indices. Reorder only decoded decisions,
//! after the supervisor has checked each complete frame in its original order.
use super::{Call, Decision, Error, Rule, decisions};

fn resident(call: &Call) -> bool {
    call.rule() == Rule::Resident
}

pub(super) fn dispatch(
    calls: &[Call],
    mut send: impl FnMut(&[Call]) -> Result<Vec<u8>, Error>,
) -> Result<Vec<Decision>, Error> {
    let mut submit = |group: &[Call]| decisions(group, &send(group)?);
    let count = calls.iter().filter(|call| resident(call)).count();
    if count == 0 || count == calls.len() {
        return submit(calls);
    }

    // Call clones share their immutable input words. Stable partition keeps
    // repeated rule tags and per-row refusals in the original relative order.
    let (people, other): (Vec<_>, Vec<_>) = calls.iter().cloned().partition(resident);
    let mut history = submit(&other)?.into_iter();
    let mut residents = submit(&people)?.into_iter();
    calls
        .iter()
        .map(|call| {
            let stream = if resident(call) {
                &mut residents
            } else {
                &mut history
            };
            stream.next().ok_or(Error::Reply)
        })
        .collect()
}
