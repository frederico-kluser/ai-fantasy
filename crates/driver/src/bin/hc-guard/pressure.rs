//! Dedicated entry for the complete HCPR control and the three pressure
//! trials. Preflight, device selection and sensor admission stay mandatory.
use crate::{
    challenge::Challenge,
    exercise::{Failure, Lab},
    inspect,
    linux::Linux,
    policy::Policy,
};
use hermeneutic_driver::device::{Error, LocalId, Profile, image::Image, link::Receipt, pressure};
use hermeneutic_memory::pressure::{Case, Report};
use std::io::{self, Read, Write};
use std::process::ExitCode;

pub(super) const CHILD: &str = "--publication-child";

pub(super) fn child() -> ExitCode {
    match work(io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn work(mut input: impl Read, mut output: impl Write) -> Result<(), Error> {
    let Some(ready) = inspect::prepare(Policy::Reference, &mut input, &mut output)? else {
        return Ok(());
    };
    let mut first = [0];
    // The parent can still close the idle process before granting a context.
    match input.read(&mut first) {
        Ok(0) => Ok(()),
        Ok(1) => pressure::serve(ready?, first.as_slice().chain(input), output),
        _ => Err(Error::Protocol),
    }
}

struct Outcome {
    profile: Profile,
    report: Report,
    receipt: Option<Receipt>,
}

fn supervise(host: &mut Linux, lab: &mut Lab, id: LocalId, case: Case) -> Result<Outcome, Failure> {
    let (_, profile) = lab.admitted(host, id)?;
    let (report, receipt) = host.watch(case, |sample| lab.monitor(sample, &profile))?;
    writeln!(io::stdout().lock(), "{report}").map_err(|_| Failure::Unexpected)?;
    // watch observed exit. This single-attempt Lab ends with the last
    // combined reading. Parent-only PSI is a different counter domain.
    Ok(Outcome {
        profile,
        report,
        receipt,
    })
}

pub(super) fn run(
    mut host: Linux,
    mut lab: Lab,
    id: LocalId,
    (image, challenge): (Image, Challenge),
    case: Case,
) -> ExitCode {
    let result = host
        .arm_pressure(image, challenge.job)
        .and_then(|()| supervise(&mut host, &mut lab, id, case));
    let closed = host.finish();
    let outcome = match result.and_then(|ok| closed.map(|()| ok)) {
        Ok(outcome) => outcome,
        Err(error) => return inspect::report(&lab, Err(error)),
    };
    if inspect::report(&lab, Ok(outcome.profile)) != ExitCode::SUCCESS {
        return ExitCode::FAILURE;
    }
    match (outcome.report.case, outcome.receipt) {
        (Case::Control, Some(receipt)) => challenge.report(image, receipt),
        (Case::Vram | Case::Frozen | Case::Ram, None) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
