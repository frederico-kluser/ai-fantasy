//! Separate a transport failure affecting the whole batch from a
//! refused command affecting only one independent row.
use super::{
    session::Log,
    wire::{Reader, packet},
    *,
};

/// One scene request ready to share a launch with other scenes.
/// A continuation borrows the last confirmed revision.
pub struct Run<'a> {
    pub(super) call: Call,
    prior: Option<&'a Session>,
    recipe: Words,
    inputs: Vec<Words>,
}

pub(super) fn commands(steps: &[Input]) -> Check<Vec<Words>> {
    bound(steps.len(), STEPS as usize)?;
    Ok(steps.iter().map(|s| s.encode().into()).collect())
}
pub(super) fn payload(source: u32, commands: &[Words], state: &[u32]) -> Check<Vec<u32>> {
    let mut w = vec![source, bound(commands.len(), STEPS as usize)?];
    for input in commands {
        bound(input.len(), 12)?;
        packet(&mut w, input)
    }
    bound(w.len() + state.len(), Mode::Play.inputs() - 2)?;
    w.extend_from_slice(state);
    Ok(w)
}

impl Run<'static> {
    /// Prepare generation and an optional first script without leaving the GPU between them.
    ///
    /// # Errors
    /// Rejects oversized casts, scripts, or commands.
    pub fn start(setup: &Setup, steps: &[Input]) -> Check<Self> {
        Self::prepare(setup.encode()?.into(), None, commands(steps)?)
    }
}

impl<'a> Run<'a> {
    /// Continue a verified session. An unsuccessful call leaves the prior revision usable.
    ///
    /// # Errors
    /// Rejects empty continuations, oversized scripts, or an exhausted journal.
    pub fn resume(prior: &'a Session, steps: &[Input]) -> Check<Self> {
        Self::prepare(prior.log.recipe.clone(), Some(prior), commands(steps)?)
    }
    pub(super) fn prepare(
        recipe: Words,
        prior: Option<&'a Session>,
        inputs: Vec<Words>,
    ) -> Check<Self> {
        let (rule, source) = if let Some(old) = prior {
            if inputs.is_empty() {
                return Err(Failure::Format);
            }
            bound(old.len() + inputs.len(), MAX_STEPS)?;
            (Rule::Journal, old.state().words())
        } else {
            campaign::source(&recipe)?
        };
        let data = payload(u32::from(prior.is_some()), &inputs, source)?;
        let call = Call::new(rule, &data)?;
        Ok(Self {
            recipe,
            inputs,
            prior,
            call,
        })
    }
    pub(super) fn confirmed(&self, data: &[u32]) -> Check<Session> {
        let mut r = Reader(data);
        let log = match self.prior {
            None => Log::open(self.recipe.clone(), &mut r)?,
            Some(previous) => previous.log.clone(),
        };
        if r.count()? != self.inputs.len() {
            return Err(Failure::Format);
        }
        let mut new = Vec::with_capacity(self.inputs.len());
        for input in &self.inputs {
            new.push(Step::read(input.clone(), r.block()?)?)
        }
        Session::confirmed(log.append(new)?, State::read(r.0)?)
    }
    fn accept(&self, result: crate::Outcome<'_>) -> Check<Session> {
        if result.rule != self.call.rule() {
            return Err(Failure::Format);
        }
        if let Some(reason) = result.refusal {
            return Err(Failure::Refused(reason));
        }
        self.confirmed(&result.values().collect::<Vec<_>>())
    }
}

/// A single confirmed hardware batch. Row order always matches the request.
pub struct Batch {
    /// Execution timings, excluded from replay.
    pub timing: Timing,
    /// A confirmed revision or a typed refusal for each independent script.
    pub sessions: Vec<Result<Session, Failure>>,
}

impl Gpu {
    /// Open and continue up to eight independent recordings together.
    /// All steps within one script use the same device allocation.
    ///
    /// # Errors
    /// Rejects invalid geometry, transport failure or a malformed response.
    /// A rule refusal belongs to its row and preserves all other scenes.
    pub fn record(&self, runs: &[Run<'_>], block: u32) -> Check<Batch> {
        bound(runs.len(), Mode::Play.limit() as usize)?;
        let calls = runs.iter().map(|s| s.call.clone()).collect::<Vec<_>>();
        let output = self.evaluate(&calls, block)?;
        let mut sessions = Vec::with_capacity(runs.len());
        for (i, run) in runs.iter().enumerate() {
            let result = run.accept(output.outcome(i).ok_or(Failure::Format)?);
            if let Err(e) = result
                && !matches!(e, Failure::Refused(_))
            {
                return Err(e);
            }
            sessions.push(result)
        }
        Ok(Batch {
            timing: output.timing,
            sessions,
        })
    }
    /// Execute one recording request.
    ///
    /// # Errors
    /// Returns both transport failures and device refusals as errors.
    pub fn scene(&self, run: Run<'_>, block: u32) -> Check<Session> {
        self.record(&[run], block)?
            .sessions
            .pop()
            .ok_or(Failure::Format)?
    }
}
