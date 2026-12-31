//! Optional HCPR diagnostics. No allocation or I/O while the child is live.
use super::{Case, Error, Report, Result, publication, transport};
use std::{ffi::OsStr, io::Write, time::Duration};

#[derive(Default)]
pub(super) struct Trace {
    samples: u64,
    peak: u64,
    minimum: u64,
    first: Duration,
    last: Duration,
    gap: Duration,
}

impl Trace {
    pub(super) fn select(flag: Option<&OsStr>) -> Option<Self> {
        (flag == Some(OsStr::new("1"))).then(Self::default)
    }

    pub(super) fn observe(&mut self, (rss, available): (u64, u64), elapsed: Duration) {
        if self.samples == 0 {
            self.first = elapsed;
            self.minimum = available;
        }
        self.samples += 1;
        self.peak = self.peak.max(rss);
        self.minimum = self.minimum.min(available);
        // Include the initial interval from channel creation to first reading.
        self.gap = self.gap.max(elapsed.saturating_sub(self.last));
        self.last = elapsed;
    }

    pub(super) fn write(
        &self,
        width: u32,
        report: Report,
        frames: &[u8],
        mut log: impl Write,
    ) -> Result<()> {
        if self.samples == 0 || frames.len() != publication::BYTES {
            return Err(Error::Verification);
        }
        let exit = report.exit_us.ok_or(Error::Verification)?;
        writeln!(
            log,
            "Metal hcpr supervisor width={width} case={} held={} samples={} rss_peak={} available_min={} first_us={} last_us={} max_gap_us={} exit_us={exit}",
            report.case as u32,
            report.case == Case::Frozen,
            self.samples,
            self.peak,
            self.minimum,
            self.first.as_micros(),
            self.last.as_micros(),
            self.gap.as_micros(),
        ).map_err(transport)?;
        if report.case == Case::Control {
            write_frames(width, frames, log)?;
        }
        Ok(())
    }
}

fn write_frames(width: u32, frames: &[u8], mut log: impl Write) -> Result<()> {
    let mut line = Vec::with_capacity(2 * publication::BYTES + 64);
    write!(line, "Metal publication frames width={width} hex=").map_err(transport)?;
    for byte in frames {
        write!(line, "{byte:02x}").map_err(transport)?;
    }
    line.push(b'\n');
    log.write_all(&line).map_err(transport)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermeneutic_memory::pressure::Supervisor;

    fn example() -> Trace {
        let mut trace = Trace::select(Some(OsStr::new("1"))).unwrap();
        trace.observe((200, 700), Duration::from_micros(5));
        trace.observe((500, 800), Duration::from_micros(16));
        trace.observe((300, 600), Duration::from_micros(19));
        trace
    }

    fn completed(case: Case) -> Report {
        let mut report = Supervisor::new(case).report();
        report.exit_us = Some(25);
        report
    }

    #[test]
    fn given_no_explicit_opt_in_when_starting_then_collect_nothing() {
        assert!(Trace::select(None).is_none());
        assert!(Trace::select(Some(OsStr::new("0"))).is_none());
        assert!(Trace::select(Some(OsStr::new("01"))).is_none());
    }

    #[test]
    fn given_a_held_worker_when_stopped_then_keep_only_the_sample_extrema() {
        let mut log = Vec::new();
        example()
            .write(
                128,
                completed(Case::Frozen),
                &[0xab; publication::BYTES],
                &mut log,
            )
            .unwrap();
        assert_eq!(log, b"Metal hcpr supervisor width=128 case=2 held=true samples=3 rss_peak=500 available_min=600 first_us=5 last_us=19 max_gap_us=11 exit_us=25\n");
    }

    #[test]
    fn given_a_complete_control_when_recording_then_preserve_all_bytes_in_order() {
        let mut frames = [0; publication::BYTES];
        frames[..2].copy_from_slice(&[0xfe, 0x02]);
        frames[255..257].copy_from_slice(&[0x1a, 0xb0]);
        frames[16_383] = 0x09;
        let mut log = Vec::new();
        example()
            .write(64, completed(Case::Control), &frames, &mut log)
            .unwrap();
        let header = "Metal hcpr supervisor width=64 case=0 held=false samples=3 rss_peak=500 available_min=600 first_us=5 last_us=19 max_gap_us=11 exit_us=25\n";
        let before = "00".repeat(253);
        let after = "00".repeat(16_126);
        let expected =
            format!("{header}Metal publication frames width=64 hex=fe02{before}1ab0{after}09\n");
        assert_eq!(log, expected.as_bytes());
    }
}
