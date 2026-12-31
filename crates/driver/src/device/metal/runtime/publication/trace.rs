//! Optional HCPR cost and release checks. The historical diagnostic omits them.
use super::super::pricing;
use super::{Error, FRAME, ffi};
use std::ffi::OsStr;

const PAGE: u64 = 16 * 1024;

fn live(bytes: u64, allocations: u64, base: u64, current: u64) -> Result<(), Error> {
    pricing::measure(base, current, bytes, PAGE)?;
    if bytes < FRAME as u64 {
        return Err(Error::Budget);
    }
    if allocations != 1 {
        return Err(Error::Verification);
    }
    Ok(())
}

fn released(before: u64, after: u64, allocations: u64) -> Result<(), Error> {
    if before != after || allocations != 1 {
        return Err(Error::Verification);
    }
    Ok(())
}

// An actual submission failure may leave work in flight. Never poll the
// device again in that case. A planned stop is acknowledged only after cleanup.
pub(super) fn complete(
    result: Result<(), Error>,
    release: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Error> {
    if matches!(result, Ok(()) | Err(Error::Stopped)) {
        release()?;
    }
    result
}

pub(super) struct Trace {
    width: u32,
    baseline: u64,
    pool: ffi::Pool,
}

pub(super) fn pipeline(
    device: &ffi::Device,
    library: &[u8],
    width: u32,
) -> Result<(ffi::Pipeline, Option<Trace>), Error> {
    let enabled =
        std::env::var_os("HC_METAL_PUBLICATION_TRACE").as_deref() == Some(OsStr::new("1"));
    let context = enabled.then(|| device.usage()).transpose()?;
    let pipeline = device.pipeline(library, c"hc_memory_v1", width)?;
    let Some([context, _, _]) = context else {
        return Ok((pipeline, None));
    };
    let baseline = pricing::context_cost(device, context)?;
    device.check(PAGE)?;
    let trace = Trace {
        width,
        baseline,
        pool: ffi::Pool::open()?,
    };
    Ok((pipeline, Some(trace)))
}

impl Trace {
    pub(super) fn sample(
        &self,
        device: &ffi::Device,
        buffer: &ffi::Buffer,
        event: usize,
    ) -> Result<(), Error> {
        let [current, recommended, _] = device.usage()?;
        let margin = recommended.checked_sub(current).ok_or(Error::Budget)?;
        let bytes = buffer.allocated()?;
        let allocations = device.allocations();
        eprintln!(
            "Metal hcpr sample={event} width={} live={bytes} current={current} margin={margin} allocations={allocations}",
            self.width
        );
        live(bytes, allocations, self.baseline, current)
    }

    pub(super) fn finish(self, device: &ffi::Device) -> Result<(), Error> {
        drop(self.pool);
        let [after, recommended, _] = device.usage()?;
        let margin = recommended.checked_sub(after).ok_or(Error::Budget)?;
        let allocations = device.allocations();
        eprintln!(
            "Metal hcpr after={after} width={} margin={margin} allocations={allocations}",
            self.width
        );
        released(self.baseline, after, allocations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_small_frame_when_usage_exceeds_the_reservation_then_stop() {
        assert_eq!(live(256, 1, 400, 400 + PAGE + 1), Err(Error::Budget));
    }

    #[test]
    fn given_a_small_frame_when_usage_drops_below_baseline_then_reject_the_reading() {
        assert_eq!(live(256, 1, 400, 399), Err(Error::Verification));
    }

    #[test]
    fn given_a_single_frame_when_pricing_then_charge_at_most_one_page() {
        assert_eq!(live(256, 1, 400, 400), Ok(()));
        assert_eq!(live(16_384, 1, 400, 400), Ok(()));
        assert_eq!(live(255, 1, 400, 400), Err(Error::Budget));
        assert_eq!(live(16_385, 1, 400, 400), Err(Error::Budget));
    }

    #[test]
    fn given_an_unexpected_allocation_count_when_sampling_then_fail_verification() {
        assert_eq!(live(256, 0, 400, 400), Err(Error::Verification));
        assert_eq!(live(256, 2, 400, 400), Err(Error::Verification));
    }

    #[test]
    fn given_a_released_frame_when_the_device_differs_from_baseline_then_reject() {
        assert_eq!(released(400, 400, 1), Ok(()));
        assert_eq!(released(400, 401, 1), Err(Error::Verification));
        assert_eq!(released(400, 399, 1), Err(Error::Verification));
        assert_eq!(released(400, 400, 0), Err(Error::Verification));
        assert_eq!(released(400, 400, 2), Err(Error::Verification));
    }

    #[test]
    fn given_a_clean_stop_when_release_fails_then_do_not_issue_a_stop_receipt() {
        let stopped = Err(Error::Stopped);
        assert_eq!(complete(stopped, || Ok(())), stopped);
        let failed = Err(Error::Verification);
        assert_eq!(complete(stopped, || failed), failed);
        assert_eq!(complete(Ok(()), || failed), failed);
    }

    #[test]
    fn given_a_failed_submission_when_exiting_then_never_probe_the_device_again() {
        let failed = Err(Error::Timeout);
        assert_eq!(complete(failed, || panic!("unconfirmed command")), failed);
    }
}
