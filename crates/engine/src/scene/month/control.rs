//! Relay only device-produced commands. Batches with no encounter do not
//! open another context. A transport failure withholds the whole result.
use super::*;
use crate::Outcome;

/// An uncommitted request. A saved day-15 record is checked on the GPU
/// before the continuation is accepted.
#[derive(Clone)]
pub struct Trial {
    pub(super) plan: Plan,
    pub(super) stage: u32,
    pub(super) prior: Words,
    pub(super) expected: Option<Words>,
}
impl Trial {
    /// Simulate both halves of the historical month.
    #[must_use]
    pub fn full(plan: Plan) -> Self {
        Self {
            plan,
            stage: 1,
            prior: Words::default(),
            expected: None,
        }
    }
    /// Stop after resolving all operations at the contractual deadline.
    #[must_use]
    pub fn deadline(plan: Plan) -> Self {
        Self {
            stage: 0,
            ..Self::full(plan)
        }
    }
    /// Replay a confirmed prefix, choosing whether to deliver a correction.
    /// The prior month and its other branch remain immutable.
    #[must_use]
    pub fn branch(previous: &Month, correction: bool) -> Self {
        let plan = Plan {
            correction,
            ..previous.plan
        };
        Self {
            plan,
            stage: 3,
            prior: previous.prefix().into(),
            expected: None,
        }
    }
    pub(super) fn call(&self) -> Check<Call> {
        let mut request = vec![1];
        request.extend(self.plan.words());
        request.push(self.stage);
        packet(&mut request, &self.prior);
        Ok(Call::new(Rule::Month, &request)?)
    }
}

/// One private outcome per requested month, in caller order.
pub struct Batch {
    /// Independent receipts. A refusal contains no partial calendar.
    pub months: Vec<Check<Month>>,
    /// Timings for the calendar and for each subsequent group of scenes.
    pub timings: Vec<Timing>,
}

fn values(out: Outcome<'_>, rule: Rule) -> Check<Words> {
    if out.rule != rule {
        return Err(Failure::Format);
    }
    match out.refusal {
        Some(reason) => Err(Failure::Refused(reason)),
        None => Ok(out.values().collect()),
    }
}

impl Month {
    pub(super) fn join(t: &Trial, calendar: Calendar, speech: Vec<Encounter>) -> Check<Self> {
        calendar.contract(t.plan)?;
        if (t.stage == 0) != (calendar.current.days == 15) {
            return Err(Failure::Format);
        }
        if t.stage == 3 && t.prior.as_ref() != calendar.prefix() {
            return Err(Failure::Diverged { step: 15 });
        }
        if speech.len() != calendar.requests.len() {
            return Err(Failure::Format);
        }
        if let [actual, other] = speech.as_slice() {
            actual.verify(t.plan.correction, false)?;
            other.verify(false, true)?;
        }
        let result = Self {
            plan: t.plan,
            calendar,
            speech,
        };
        if let Some(saved) = &t.expected
            && result.body().as_slice() != saved.as_ref()
        {
            return Err(Failure::Diverged {
                step: result.current().days as usize,
            });
        }
        Ok(result)
    }
}

pub(super) fn resolve(
    t: &Trial,
    row: Check<Calendar>,
    dialogue: &mut impl Iterator<Item = Check<Encounter>>,
) -> Check<Month> {
    let calendar = row?;
    let n = calendar.requests.len();
    // Consume both assigned replies even when the first one refused.
    let replies: Vec<_> = dialogue.take(n).collect();
    Month::join(t, calendar, replies.into_iter().collect::<Check<_>>()?)
}

impl Gpu {
    /// Simulate up to eight two-household experiments. Receipts from
    /// `Month` contain complete `Confer` requests which are forwarded
    /// unchanged in groups of up to eight. No state update runs on the host.
    ///
    /// # Errors
    /// Rejects empty or oversized batches, bad replies and interrupted
    /// workers. Per-row failures are isolated in [Batch::months].
    pub fn months(&self, requests: &[Trial], block: u32) -> Check<Batch> {
        bound(requests.len(), Mode::Month.limit() as usize)?;
        let calls = requests
            .iter()
            .map(Trial::call)
            .collect::<Check<Vec<_>>>()?;
        let out = self.evaluate(&calls, block)?;
        let mut timings = vec![out.timing];
        let mut pending = Vec::new();
        let mut rows = Vec::with_capacity(calls.len());
        for i in 0..calls.len() {
            let row = values(out.outcome(i).ok_or(Failure::Format)?, Rule::Month)
                .and_then(Calendar::read);
            if let Ok(valid) = &row {
                pending.extend_from_slice(&valid.requests);
            }
            rows.push(row);
        }
        drop(out);
        let mut replies = self.exchanges(&pending, block, &mut timings)?.into_iter();
        let months = requests
            .iter()
            .zip(rows)
            .map(|(trial, row)| resolve(trial, row, &mut replies))
            .collect();
        if replies.next().is_some() {
            return Err(Failure::Format);
        }
        Ok(Batch { months, timings })
    }
    fn exchanges(
        &self,
        calls: &[Call],
        block: u32,
        timings: &mut Vec<Timing>,
    ) -> Check<Vec<Check<Encounter>>> {
        let mut list = Vec::with_capacity(calls.len());
        for group in calls.chunks(Mode::Play.limit() as usize) {
            let result = self.evaluate(group, block)?;
            timings.push(result.timing);
            for i in 0..group.len() {
                let out = result.outcome(i).ok_or(Failure::Format)?;
                list.push(values(out, Rule::Confer).and_then(Encounter::read))
            }
        }
        Ok(list)
    }
}
