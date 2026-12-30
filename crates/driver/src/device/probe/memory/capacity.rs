//! The COUNT checkpoint always includes the untouched output region.
//! Successful requests append EMIT from the very same allocation.
use super::{Difference, Invalid, Probe, Scenario, Trace};
use hermeneutic_memory::capacity::verify;

pub(crate) const FRAME: usize = size_of::<[u32; 128]>();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Request {
    pub items: u32,
    pub limit: u32,
    pub injection: u32,
}

impl Request {
    pub(crate) fn tag(self) -> u32 {
        self.items | (self.limit << 8) | (self.injection << 16)
    }

    pub(crate) fn checkpoint(
        self,
        width: u32,
        step: usize,
        frame: &[u8; FRAME],
    ) -> Result<[u32; 128], usize> {
        let words = decode(frame);
        verify(width, self.items, self.limit, step as u32 + 1, &words)
            .map_err(|word| Trace::BYTES + step * FRAME + 4 * word)?;
        Ok(words)
    }

    pub(super) fn verify(self, width: u32, trace: Trace, bytes: &[u8]) -> Result<(), Difference> {
        if self.injection != 0 {
            return Err(Difference::Completion);
        }
        if trace.resident[..3].contains(&0)
            || trace.resident[3..].iter().any(|&n| n != 0)
            || trace.phases[2..].iter().any(|&n| n != 0)
            || trace.phases[..2].iter().any(|&n| n > trace.before)
            || trace.after == 0
        {
            return Err(Difference::Baseline);
        }
        for (step, frame) in bytes.as_chunks::<FRAME>().0.iter().enumerate() {
            self.checkpoint(width, step, frame)
                .map_err(Difference::Field)?;
        }
        Ok(())
    }
}

fn decode(frame: &[u8; FRAME]) -> [u32; 128] {
    let raw = frame.as_chunks::<4>().0;
    std::array::from_fn(|i| u32::from_le_bytes(raw[i]))
}

impl Probe {
    /// Request one of the reviewed capacity trials. Controls 1–6 are
    /// independent failures of the full 64-item, 64-position request.
    ///
    /// # Errors
    /// Reject unsupported geometry, counts, limits or injection points.
    pub fn capacity(block: u32, items: u32, limit: u32, injection: u32) -> Result<Self, Invalid> {
        if !matches!(
            (items, limit, injection),
            (63..=65, 64, 0) | (65, 65, 0) | (64, 64, 1..=6)
        ) {
            return Err(Invalid::Count);
        }
        let request = Request {
            items,
            limit,
            injection,
        };
        Self::checked(1, block, Scenario::Capacity(request))
    }

    pub(crate) fn capacity_job(self) -> Option<Request> {
        match self.scenario {
            Scenario::Capacity(request) => Some(request),
            _ => None,
        }
    }

    /// Describe the last device checkpoint before the independent verdict.
    /// Never interpret the trailing guard words as output items.
    #[must_use]
    pub fn capacity_report(self, reply: &[u8]) -> Option<String> {
        let request = self.capacity_job()?;
        if request.injection != 0 || reply.len() != self.size() {
            return None;
        }
        let words = decode(reply[Trace::BYTES..].as_chunks::<FRAME>().0.last()?);
        let output = words[32..97].get(..words[15] as usize)?;
        Some(format!(
            "capacity items={} limit={} requested={} available={} status={} producer={} prefixes={:?} emitted={} output={output:?}",
            request.items,
            request.limit,
            words[13],
            words[5],
            words[12],
            words[14],
            &words[24..28],
            words[15]
        ))
    }
}
