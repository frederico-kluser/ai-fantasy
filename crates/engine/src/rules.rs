//! Independent simulation commands. One batch can mix different programs
//! in the same family. No client-supplied device code is accepted.
use crate::{Error, Gpu, Mode, Output, Record, Refusal, Rule};
use hermeneutic_schema::batch::FENCE;
use std::sync::Arc;

/// One rule and its complete immutable input. Signed fields are transported
/// in two's complement. Refer to the native migration guide for the layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    rule: Rule,
    pub(crate) fields: Arc<[u32]>,
}
impl Call {
    /// Encode a bounded row without evaluating any domain condition on the CPU.
    ///
    /// # Errors
    /// Rejects a payload exceeding the input size of its kernel.
    pub fn new(rule: Rule, payload: &[u32]) -> Result<Self, Error> {
        if payload.len() > rule.mode().inputs() - 2 {
            return Err(Error::Shape);
        }
        let header = [rule as u32, payload.len() as u32];
        let fields = header.into_iter().chain(payload.iter().copied()).collect();
        Ok(Self { rule, fields })
    }
    /// The requested operation.
    #[must_use]
    pub fn rule(&self) -> Rule {
        self.rule
    }
}

impl Gpu {
    /// Run up to the module limit in one supervised batch. A scene program
    /// may span multiple launches in the same allocation. Each command
    /// retains its own accepted state or a typed refusal without partial writes.
    ///
    /// # Errors
    /// Rejects empty, oversized or cross-module requests and transport failure.
    pub fn evaluate(&self, calls: &[Call], block: u32) -> Result<Output, Error> {
        let mode = calls.first().ok_or(Error::Shape)?.rule.mode();
        if calls.len() > mode.limit() as usize || calls.iter().any(|c| c.rule.mode() != mode) {
            return Err(Error::Shape);
        }
        let out = self.submit_calls(mode, calls, block)?;
        for i in 0..calls.len() {
            out.outcome(i).ok_or(Error::Reply)?;
        }
        Ok(out)
    }
}

/// A device decision. Only accepted records can expose new state.
#[derive(Debug, Clone, Copy)]
pub struct Outcome<'a> {
    /// Original operation.
    pub rule: Rule,
    /// Failure of this independent command, when rejected.
    pub refusal: Option<Refusal>,
    data: Record<'a>,
    count: usize,
}
impl Outcome<'_> {
    /// Iterate the result fields without copying the transport frame.
    pub fn values(self) -> impl ExactSizeIterator<Item = u32> {
        (0..self.count).map(move |i| self.data.word(self.rule.mode().status() + 2 + i))
    }
}

impl Output {
    /// Inspect one independent result. Out-of-range indexes, other layouts
    /// and invalid protocol data have no valid outcome.
    #[must_use]
    pub fn outcome(&self, i: usize) -> Option<Outcome<'_>> {
        Outcome::decode(self.mode, self.record(i)?)
    }
}

impl<'a> Outcome<'a> {
    pub(crate) fn decode(mode: Mode, data: Record<'a>) -> Option<Self> {
        if matches!(mode, Mode::Village | Mode::Advance) || data.0.len() != mode.stride() * 4 {
            return None;
        }
        let rule = Rule::decode(data.word(FENCE))?;
        let code = data.word(mode.status());
        let count = data.word(mode.status() + 1) as usize;
        if rule.mode() != mode || count > mode.values() || code != 0 && count != 0 {
            return None;
        }
        let refusal = if code == 0 {
            None
        } else {
            Some(Refusal::decode(code)?)
        };
        Some(Outcome {
            rule,
            refusal,
            data,
            count,
        })
    }
}
