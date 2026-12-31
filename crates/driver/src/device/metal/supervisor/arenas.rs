//! Sample every arena authorization, keeping only extrema for repeated steps.
use super::{
    Error,
    runtime::monitor::{Reading, TIMEOUT},
};
use crate::device::probe::memory::arena::CYCLES;
use std::io::Write;
use std::time::Duration;

// Open the device, three pages, upload, Index, index sample and warmup.
// After the last warmed step, sample the last three phases and permit exit.
const START: [u32; 8] = [1, 2, 3, 4, 90, 6, 91, 7];
const END: [u32; 4] = [92, 93, 94, 5];
const TOTAL: usize = START.len() + CYCLES as usize + END.len();
pub(super) static STAGES: [u32; TOTAL] = {
    let mut stages = [8; TOTAL];
    stages.split_at_mut(START.len()).0.copy_from_slice(&START);
    stages
        .split_at_mut(TOTAL - END.len())
        .1
        .copy_from_slice(&END);
    stages
};

// The second set of grants starts at 106 to keep the seven copy events
// separate from the arena loop's repeated grant 8.
pub(super) fn grants(transfers: bool) -> &'static [u32] {
    static WITH_COPIES: [u32; TOTAL + 8] = {
        let mut all = [0; TOTAL + 8];
        let (steps, tail) = all.split_at_mut(TOTAL - 1);
        steps.copy_from_slice(STAGES.split_at(TOTAL - 1).0);
        tail.copy_from_slice(&[106, 107, 108, 109, 110, 111, 112, 113, 5]);
        all
    };
    if transfers { &WITH_COPIES } else { &STAGES }
}

#[derive(Default)]
pub(super) struct Summary {
    count: u32,
    peak: u64,
    minimum: u64,
    first: Duration,
}

impl Summary {
    // Stage 92 follows completion of the last step. Its own reading belongs
    // to the step boundary, outside the 10,000 pre-submission samples.
    pub(super) fn observe(
        &mut self,
        stage: u32,
        reading: Reading,
        elapsed: Duration,
    ) -> Result<(), Error> {
        if stage == 8 {
            return self.push(reading.bytes(), elapsed);
        }
        let mut log = std::io::stderr().lock();
        if stage == 92 {
            self.finish(elapsed, &mut log)?;
        }
        reading.grant(stage, elapsed, log)
    }

    fn push(&mut self, (rss, available): (u64, u64), elapsed: Duration) -> Result<(), Error> {
        if elapsed >= TIMEOUT {
            return Err(Error::Timeout);
        }
        if self.count == CYCLES {
            return Err(Error::Verification);
        }
        if self.count == 0 {
            self.first = elapsed;
            self.minimum = available;
        }
        self.count += 1;
        self.peak = self.peak.max(rss);
        self.minimum = self.minimum.min(available);
        Ok(())
    }

    fn finish(&self, elapsed: Duration, mut log: impl Write) -> Result<(), Error> {
        if elapsed >= TIMEOUT {
            return Err(Error::Timeout);
        }
        if self.count != CYCLES {
            return Err(Error::Verification);
        }
        writeln!(
            log,
            "Metal supervisor grant=8 count={} rss={} available={} first_us={} elapsed_us={}",
            self.count,
            self.peak,
            self.minimum,
            self.first.as_micros(),
            elapsed.as_micros()
        )
        .map_err(|_| Error::Dispatch)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::expect, Error, STAGES, Summary};
    use std::time::Duration;

    fn batch() -> Summary {
        let mut summary = Summary::default();
        summary.push((200, 800), Duration::from_micros(1)).unwrap();
        for at in 2..10_000 {
            summary.push((500, 750), Duration::from_micros(at)).unwrap();
        }
        summary
            .push((300, 600), Duration::from_micros(10_000))
            .unwrap();
        summary
    }

    #[test]
    fn given_an_early_phase_or_extra_step_when_authorizing_then_drop_the_request() {
        let step = [8u32, 42].map(u32::to_le_bytes);
        let phase = [92u32, 42].map(u32::to_le_bytes);
        assert_eq!(
            expect(&mut phase.as_flattened(), STAGES[10_007], 42),
            Err(Error::Verification)
        );
        assert_eq!(
            expect(&mut step.as_flattened(), STAGES[10_008], 42),
            Err(Error::Verification)
        );
    }

    #[test]
    fn given_a_foreign_or_partial_step_when_authorizing_then_require_the_full_child_identity() {
        let step = [8u32, 42].map(u32::to_le_bytes);
        assert_eq!(
            expect(&mut step.as_flattened(), STAGES[8], 43),
            Err(Error::Verification)
        );
        assert_eq!(
            expect(&mut &step.as_flattened()[..7], STAGES[8], 42),
            Err(Error::Verification)
        );
    }

    #[test]
    fn given_ten_thousand_grants_when_reporting_then_keep_peak_rss_and_lowest_available() {
        let mut log = Vec::new();
        batch()
            .finish(Duration::from_micros(11_000), &mut log)
            .unwrap();
        assert_eq!(log, b"Metal supervisor grant=8 count=10000 rss=500 available=600 first_us=1 elapsed_us=11000\n");
    }

    #[test]
    fn given_a_missing_grant_when_reporting_then_withhold_the_summary() {
        let mut log = Vec::new();
        let mut summary = Summary::default();
        summary.push((10, 20), Duration::ZERO).unwrap();
        assert_eq!(
            summary.finish(Duration::from_micros(1), &mut log),
            Err(Error::Verification)
        );
        assert!(log.is_empty());
    }

    #[test]
    fn given_an_additional_cycle_when_granting_then_reject_it() {
        assert_eq!(
            batch().push((10, 20), Duration::from_secs(1)),
            Err(Error::Verification)
        );
    }

    #[test]
    fn given_an_expired_grant_when_accumulating_then_stop_immediately() {
        assert_eq!(
            Summary::default().push((10, 20), Duration::from_secs(10)),
            Err(Error::Timeout)
        );
    }

    #[test]
    fn given_a_late_completion_when_reporting_then_never_publish_the_summary() {
        let mut log = Vec::new();
        assert_eq!(
            batch().finish(Duration::from_secs(10), &mut log),
            Err(Error::Timeout)
        );
        assert!(log.is_empty());
    }
}

#[test]
fn given_optional_arena_transfers_when_routing_then_only_the_extension_precedes_exit() {
    assert_eq!(grants(false), &STAGES);
    let (before, after) = grants(true).split_at(TOTAL - 1);
    assert_eq!(before, &STAGES[..TOTAL - 1]);
    assert_eq!(after, &[106, 107, 108, 109, 110, 111, 112, 113, 5]);
}
