//! Optional accounting for the two-generation HCVM exercise. Keep the
//! default diagnostic stream identical to the shader-validation corpus.
use super::{Error, ffi, pricing};
use std::ffi::{CStr, OsStr};

const PAGE: u64 = 16 * 1024;
const BUFFERS: usize = 7;

fn selected(job: u32, requested: bool) -> bool {
    job == 2 && requested
}

pub(in crate::device::metal) fn enabled(job: u32) -> bool {
    let flag = std::env::var_os("HC_METAL_LEASE_TRACE");
    selected(job, flag.as_deref() == Some(OsStr::new("1")))
}

fn live(sizes: &[u64]) -> Result<u64, Error> {
    if !matches!(sizes.len(), 1 | BUFFERS) || sizes.iter().any(|n| !(1..=PAGE).contains(n)) {
        return Err(Error::Budget);
    }
    Ok(sizes.iter().sum())
}

fn released(before: u64, after: u64, allocations: u64) -> Result<(), Error> {
    if before != after || allocations != BUFFERS as u64 {
        return Err(Error::Verification);
    }
    Ok(())
}

pub(super) fn pipeline(
    device: &ffi::Device,
    library: &[u8],
    entry: &CStr,
    block: u32,
) -> Result<(ffi::Pipeline, Option<Trace>), Error> {
    let trace = entry == c"hc_memory_v1" && enabled(2);
    let context = trace.then(|| device.usage()).transpose()?;
    let pipeline = device.pipeline(library, entry, block)?;
    let trace = context
        .map(|values| Trace::start(device, values[0]))
        .transpose()?;
    Ok((pipeline, trace))
}

pub(super) struct Trace {
    baseline: u64,
    pool: ffi::Pool,
}

impl Trace {
    fn start(device: &ffi::Device, context: u64) -> Result<Self, Error> {
        let baseline = pricing::context_cost(device, context)?;
        device.check(BUFFERS as u64 * PAGE)?;
        Ok(Self {
            baseline,
            pool: ffi::Pool::open()?,
        })
    }

    pub(super) fn finish(self, device: &ffi::Device) -> Result<(), Error> {
        drop(self.pool);
        let after = device.usage()?[0];
        let allocations = device.allocations();
        eprintln!("Metal leases after={after} allocations={allocations}");
        released(self.baseline, after, allocations)
    }
}

pub(super) fn sample(
    device: &ffi::Device,
    phase: &str,
    main: &ffi::Buffer,
    extra: &[&ffi::Buffer],
) -> Result<(), Error> {
    if !enabled(2) {
        return Ok(());
    }
    let mut sizes = [0; BUFFERS];
    sizes[0] = main.allocated()?;
    for (i, buffer) in extra.iter().enumerate() {
        *sizes.get_mut(i + 1).ok_or(Error::Budget)? = buffer.allocated()?;
    }
    let count = 1 + extra.len();
    let bytes = live(&sizes[..count])?;
    let current = device.usage()?[0];
    if device.allocations() != count as u64 {
        return Err(Error::Verification);
    }
    eprintln!("Metal leases phase={phase} buffers={count} live={bytes} current={current}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_trace_request_when_running_jobs_then_only_the_two_step_probe_is_measured() {
        assert!(selected(2, true));
        assert!(!selected(2, false));
        assert!(!selected(10, true));
        assert!(!selected(4, true));
    }

    #[test]
    fn given_seven_buffers_when_pricing_then_charge_every_rounded_page_once() {
        let sizes = [16_384, 4096, 4096, 4096, 4096, 4096, 4096];
        assert_eq!(live(&sizes), Ok(40_960));
        assert_eq!(live(&[16_384; 7]), Ok(114_688));
        assert_eq!(live(&[16_384; 8]), Err(Error::Budget));
        assert_eq!(live(&[16_385]), Err(Error::Budget));
        assert_eq!(live(&[0]), Err(Error::Budget));
        assert_eq!(live(&[]), Err(Error::Budget));
    }

    #[test]
    fn given_a_residual_or_missing_charge_when_releasing_then_reject_the_sample() {
        assert_eq!(released(300, 300, 7), Ok(()));
        assert_eq!(released(300, 301, 7), Err(Error::Verification));
        assert_eq!(released(300, 300, 6), Err(Error::Verification));
        assert_eq!(released(300, 300, 8), Err(Error::Verification));
    }
}
