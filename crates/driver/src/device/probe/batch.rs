//! Framing and validation. All domain decisions take place on the device.
use super::{Difference, Invalid};
use hermeneutic_schema::batch::{CANARY, DONE, FENCE, Mode};

/// A nonempty batch of independent simulations in one device allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub(super) mode: Mode,
    pub(super) count: u32,
    pub(super) block: u32,
}

impl Batch {
    /// Validate the count before computing a byte length or touching a device.
    ///
    /// # Errors
    ///
    /// Reject an unreviewed geometry or an allocation outside the initial budget.
    pub fn new(mode: Mode, count: u32, block: u32) -> Result<Self, Invalid> {
        if !matches!(block, 64 | 128 | 256) {
            return Err(Invalid::Block);
        }
        if !(1..=mode.limit()).contains(&count) {
            return Err(Invalid::Count);
        }
        Ok(Self { mode, count, block })
    }
    /// Layout of the request and the result.
    #[must_use]
    pub fn mode(self) -> Mode {
        self.mode
    }
    /// Expected size of the packed inputs in bytes.
    #[must_use]
    pub fn input_bytes(self) -> usize {
        self.count as usize * self.mode.inputs() * 4
    }
    /// Expected frame size in bytes.
    #[must_use]
    pub fn size(self) -> usize {
        self.count as usize * self.mode.stride() * 4
    }
    pub(super) fn grid(self) -> u32 {
        if self.mode.cooperative() {
            self.count
        } else {
            self.count.div_ceil(self.block)
        }
    }
    pub(crate) fn frame(self, input: &[u8]) -> Result<Vec<u8>, Invalid> {
        if input.len() != self.input_bytes() {
            return Err(Invalid::Command);
        }
        let mut bytes = vec![0; self.size()];
        let step = self.mode.inputs() * 4;
        let rows = bytes.chunks_exact_mut(self.mode.stride() * 4);
        for (row, request) in rows.zip(input.chunks_exact(step)) {
            let tail = row.len() - FENCE * 4;
            row[..FENCE * 4].fill(CANARY);
            row[FENCE * 4..FENCE * 4 + step].copy_from_slice(request);
            row[tail..].fill(CANARY);
        }
        Ok(bytes)
    }

    /// Confirm the exact input bytes, the two guards, geometry and completed status of every row.
    ///
    /// # Errors
    ///
    /// Any incomplete or altered row invalidates the whole transfer.
    pub fn validate(self, frame: &[u8], input: &[u8]) -> Result<(), Difference> {
        self.receipts(frame, input, None).map(drop)
    }

    // A backend may also carry an explicit refusal. It must leave a complete
    // ownership receipt and an intact frame. Never release a partially accepted batch.
    pub(in crate::device) fn receipts(
        self,
        frame: &[u8],
        input: &[u8],
        refusal: Option<u32>,
    ) -> Result<bool, Difference> {
        if frame.len() != self.size() || input.len() != self.input_bytes() {
            return Err(Difference::Size);
        }
        let rows = frame.chunks_exact(self.mode.stride() * 4);
        let requests = input.chunks_exact(self.mode.inputs() * 4);
        let mut accepted = true;
        for (i, (row, request)) in rows.zip(requests).enumerate() {
            // No short circuit on refusal. Corruption in a later row takes precedence.
            accepted &= self.check(row, request, i, refusal)?;
        }
        Ok(accepted)
    }

    fn check(
        self,
        row: &[u8],
        input: &[u8],
        i: usize,
        refusal: Option<u32>,
    ) -> Result<bool, Difference> {
        let h = self.mode.header() * 4;
        if row[..4 * FENCE] != [CANARY; 4 * FENCE] {
            return Err(Difference::Prefix(i));
        }
        if &row[4 * FENCE..h] != input {
            return Err(Difference::Input(i));
        }
        let marker = &row[h..h + 4];
        let accepted = marker == DONE.to_le_bytes();
        if !accepted && !refusal.is_some_and(|word| marker == word.to_le_bytes()) {
            return Err(Difference::Completion);
        }
        let owner = ((i as u32) << 16) | self.block;
        if row[h + 4..h + 8] != owner.to_le_bytes() {
            return Err(Difference::Owner(i));
        }
        if row[row.len() - 4 * FENCE..] != [CANARY; 4 * FENCE] {
            return Err(Difference::Suffix(i));
        }
        Ok(accepted)
    }
}
