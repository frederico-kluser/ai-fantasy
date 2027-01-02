//! A command-scoped recorder for the installed game. Every entry includes
//! the exact input AND output. There is no recorded-response backend.
use super::{Decision, Error, LocalGpu, Program, Row};
use crate::Call;
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct Ledger(Option<Mutex<Vec<u8>>>);

impl std::fmt::Debug for Ledger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ledger").finish_non_exhaustive()
    }
}

impl Ledger {
    pub(super) fn active() -> Self {
        Self(Some(Mutex::default()))
    }

    pub(super) fn append(
        &self,
        job: u32,
        operation: u32,
        input: &[u32],
        output: &[u32],
    ) -> Result<(), Error> {
        let Some(data) = &self.0 else { return Ok(()) };
        if input.len() > 1517 || output.len() > 3072 {
            return Err(Error::Shape);
        }
        let mut bytes = data.lock().map_err(|_| Error::Archive)?;
        let header = [job, operation, input.len() as u32, output.len() as u32];
        let len = header.len() + input.len() + output.len();
        if bytes.len() + len * 4 > crate::world::LIMIT {
            return Err(Error::Archive);
        }
        let words = header.iter().chain(input).chain(output);
        bytes.extend(words.copied().flat_map(u32::to_le_bytes));
        Ok(())
    }

    pub(super) fn complete(self) -> Vec<u8> {
        self.0
            .map_or_else(Vec::new, |data| data.into_inner().unwrap_or_default())
    }

    pub(super) fn history(&self, calls: &[Call], replies: &[Decision]) -> Result<(), Error> {
        if self.0.is_none() {
            return Ok(());
        }
        let ([input], [output]) = (calls, replies) else {
            return Err(Error::Shape);
        };
        if output.refusal.is_some() || input.rule() != output.rule {
            return Err(Error::Reply);
        }
        self.append(4, output.rule as u32, &input.fields, &output.values)
    }

    pub(super) fn society(
        &self,
        program: Program,
        input: &[Vec<u32>],
        replies: &[Row],
    ) -> Result<(), Error> {
        if self.0.is_none() {
            return Ok(());
        }
        let ([request], [Ok(reply)]) = (input, replies) else {
            return Err(Error::Reply);
        };
        self.append(14, program as u32, request, reply)
    }
}

impl LocalGpu {
    // The exclusive borrow keeps this trace bound to exactly one transaction.
    pub(crate) fn capture<T>(&mut self, task: impl FnOnce(&Self) -> T) -> (T, Vec<u8>) {
        self.ledger = Ledger::active();
        let result = task(self);
        (result, std::mem::take(&mut self.ledger).complete())
    }
}
