//! Optional HCQ6 accounting. Each attempt owns zero or one shared frame.
use super::super::super::pricing;
use super::{Error, FRAME, ffi};
use std::ffi::OsStr;

const PAGE: u64 = 16 * 1024;

// Case 5 refuses the root before calling the Metal buffer factory.
fn expected_allocations(case: u32) -> u64 {
    u64::from(case != 5)
}

fn price(case: u32) -> u64 {
    expected_allocations(case) * PAGE
}

fn sample_cost(
    case: u32,
    live: u64,
    allocations: u64,
    base: u64,
    current: u64,
) -> Result<u64, Error> {
    if allocations != expected_allocations(case) {
        return Err(Error::Verification);
    }
    if live < allocations * FRAME as u64 {
        return Err(Error::Budget);
    }
    pricing::measure(base, current, live, price(case))
}

fn released(case: u32, before: u64, after: u64, allocations: u64) -> Result<(), Error> {
    if before != after || allocations != expected_allocations(case) {
        return Err(Error::Verification);
    }
    Ok(())
}

pub(super) struct Trace {
    width: u32,
    case: u32,
    baseline: u64,
    pool: ffi::Pool,
}

pub(super) fn pipeline(
    device: &ffi::Device,
    library: &[u8],
    width: u32,
    case: u32,
) -> Result<(ffi::Pipeline, Option<Trace>), Error> {
    let enabled = std::env::var_os("HC_METAL_CAPACITY_TRACE").as_deref() == Some(OsStr::new("1"));
    let context = enabled.then(|| device.usage()).transpose()?;
    let pipeline = device.pipeline(library, c"hc_memory_v1", width)?;
    let Some([context, _, _]) = context else {
        return Ok((pipeline, None));
    };
    let baseline = pricing::context_cost(device, context)?;
    device.check(price(case))?;
    let trace = Trace {
        width,
        case,
        baseline,
        pool: ffi::Pool::open()?,
    };
    Ok((pipeline, Some(trace)))
}

impl Trace {
    pub(super) fn sample(
        &self,
        device: &ffi::Device,
        phase: &str,
        buffer: Option<&ffi::Buffer>,
    ) -> Result<(), Error> {
        let [current, recommended, _] = device.usage()?;
        let margin = recommended.checked_sub(current).ok_or(Error::Budget)?;
        let live = buffer.map(ffi::Buffer::allocated).transpose()?.unwrap_or(0);
        let allocations = device.allocations();
        let delta = sample_cost(self.case, live, allocations, self.baseline, current)?;
        eprintln!(
            "Metal hcq6 phase={phase} width={} case={} live={live} current={current} delta={delta} margin={margin} allocations={allocations} price={}",
            self.width,
            self.case,
            price(self.case)
        );
        Ok(())
    }

    pub(super) fn finish(self, device: &ffi::Device) -> Result<(), Error> {
        drop(self.pool);
        let [after, recommended, _] = device.usage()?;
        let margin = recommended.checked_sub(after).ok_or(Error::Budget)?;
        let allocations = device.allocations();
        eprintln!(
            "Metal hcq6 after={after} width={} case={} margin={margin} allocations={allocations}",
            self.width, self.case
        );
        released(self.case, self.baseline, after, allocations)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Trial;
    use super::*;

    #[test]
    fn given_a_frame_when_measuring_then_charge_both_live_bytes_and_device_delta() {
        assert_eq!(sample_cost(2, 512, 1, 400, 400), Ok(0));
        assert_eq!(sample_cost(2, 16_384, 1, 400, 16_784), Ok(16_384));
        assert_eq!(sample_cost(2, 511, 1, 400, 400), Err(Error::Budget));
        assert_eq!(sample_cost(2, 16_385, 1, 400, 400), Err(Error::Budget));
        assert_eq!(sample_cost(2, 512, 1, 400, 16_785), Err(Error::Budget));
    }

    #[test]
    fn given_a_refusal_when_usage_dips_below_baseline_then_reject_the_reading() {
        assert_eq!(sample_cost(10, 512, 1, 400, 399), Err(Error::Verification));
    }

    #[test]
    fn given_a_missing_root_when_sampling_then_allow_no_charge_or_allocation() {
        assert_eq!(sample_cost(5, 0, 0, 400, 400), Ok(0));
        assert_eq!(sample_cost(5, 512, 0, 400, 400), Err(Error::Budget));
        assert_eq!(sample_cost(5, 0, 0, 400, 401), Err(Error::Budget));
        assert_eq!(sample_cost(5, 0, 1, 400, 400), Err(Error::Verification));
    }

    #[test]
    fn given_an_injected_refusal_after_reservation_when_sampling_then_require_one_root() {
        assert_eq!(sample_cost(6, 512, 1, 400, 400), Ok(0));
        assert_eq!(sample_cost(7, 512, 0, 400, 400), Err(Error::Verification));
        assert_eq!(sample_cost(8, 512, 2, 400, 400), Err(Error::Verification));
    }

    #[test]
    fn given_a_completed_attempt_when_releasing_then_require_baseline_and_allocation_count() {
        assert_eq!(released(5, 400, 400, 0), Ok(()));
        assert_eq!(released(5, 400, 400, 1), Err(Error::Verification));
        assert_eq!(released(3, 400, 400, 1), Ok(()));
        assert_eq!(released(3, 400, 400, 0), Err(Error::Verification));
        assert_eq!(released(9, 400, 401, 1), Err(Error::Verification));
        assert_eq!(released(2, 400, 399, 1), Err(Error::Verification));
    }

    #[test]
    fn given_a_real_allocation_failure_when_injecting_a_later_fault_then_propagate_it() {
        let trial = Trial::new(6, 64).unwrap();
        assert_eq!(
            trial.allocate::<()>(|| Err(Error::Allocation)),
            Err(Error::Allocation)
        );
    }

    #[test]
    fn given_the_root_injection_when_reserving_then_never_invoke_the_device() {
        let trial = Trial::new(5, 64).unwrap();
        assert_eq!(
            trial.allocate::<()>(|| panic!("unexpected allocation")),
            Ok(None)
        );
    }
}
