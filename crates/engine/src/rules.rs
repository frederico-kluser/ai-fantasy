//! Independent simulation commands. One batch can mix different programs
//! in the same family. No client-supplied device code is accepted.
use crate::{Error, Gpu, Output, Record, Refusal, Rule};
use hermeneutic_schema::rule::{MAX_INPUT, MAX_OUTPUT, RESULT, WORDS};

/// One rule and its complete immutable input. Signed fields are transported
/// in two's complement. Refer to the native migration guide for the layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    rule: Rule,
    fields: [u32; WORDS],
}
impl Call {
    /// Encode a bounded row without evaluating any domain condition on the CPU.
    ///
    /// # Errors
    /// Rejects payloads longer than 254 words.
    pub fn new(rule: Rule, payload: &[u32]) -> Result<Self, Error> {
        if payload.len() > MAX_INPUT {
            return Err(Error::Shape);
        }
        let mut fields = [0; WORDS];
        fields[0] = rule as u32;
        fields[1] = payload.len() as u32;
        fields[2..2 + payload.len()].copy_from_slice(payload);
        Ok(Self { rule, fields })
    }
    /// The requested operation.
    #[must_use]
    pub fn rule(&self) -> Rule {
        self.rule
    }
}

impl Gpu {
    /// Run up to the module limit (8,192 flat commands or 128 household budgets). Each command
    /// retains its own accepted state or a typed refusal without partial writes.
    ///
    /// # Errors
    /// Rejects empty, oversized or cross-module requests and transport failure.
    pub fn evaluate(&self, calls: &[Call], block: u32) -> Result<Output, Error> {
        let mode = calls.first().ok_or(Error::Shape)?.rule.mode();
        if calls.len() > mode.limit() as usize || calls.iter().any(|c| c.rule.mode() != mode) {
            return Err(Error::Shape);
        }
        let rows: Vec<_> = calls.iter().map(|c| c.fields).collect();
        let out = self.run(mode, &rows, block)?;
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
        (0..self.count).map(move |i| self.data.word(RESULT + 2 + i))
    }
}

impl Output {
    /// Inspect one independent result. Out-of-range indexes, other layouts
    /// and invalid protocol data have no valid outcome.
    #[must_use]
    pub fn outcome(&self, i: usize) -> Option<Outcome<'_>> {
        if matches!(self.mode, crate::Mode::Village | crate::Mode::Advance) {
            return None;
        }
        let data = self.record(i)?;
        let rule = Rule::decode(data.word(16))?;
        let code = data.word(RESULT);
        let count = data.word(RESULT + 1) as usize;
        if rule.mode() != self.mode || count > MAX_OUTPUT || code != 0 && count != 0 {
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
