//! Local selection never starts an unrequested or unsupported CPU backend.
use hermeneutic_core::{Backend, Call, Decision, Error, LocalGpu, Rule};

const REVIEWED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");

#[test]
fn given_a_native_build_when_opening_then_select_the_local_backend() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    assert_eq!(
        gpu.backend(),
        if cfg!(target_os = "macos") {
            Backend::Metal
        } else {
            Backend::Cuda
        }
    );
}

#[test]
fn given_an_invalid_shape_when_submitting_then_refuse_before_starting_a_worker() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    assert_eq!(gpu.counters(&[], 64), Err(Error::Shape));
    assert_eq!(gpu.counters(&[[0; 6]], 32), Err(Error::Shape));
    assert_eq!(gpu.counters(&[[0; 6]; 1026], 128), Err(Error::Shape));
}

#[test]
fn given_a_missing_worker_when_drawing_then_no_host_result_is_returned() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    assert_eq!(gpu.counters(&[[0; 6]], 128), Err(Error::Worker));
}

#[cfg(target_os = "macos")]
#[test]
fn given_only_metal_when_opening_then_no_cuda_artifact_is_needed() {
    assert_eq!(
        LocalGpu::open("unused", "no-ptx").unwrap().backend(),
        Backend::Metal
    );
}

fn command(rule: Rule) -> Call {
    Call::new(rule, &[]).unwrap()
}

#[test]
fn given_invalid_history_geometry_when_evaluating_then_the_worker_is_never_started() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    assert_eq!(gpu.evaluate(&[], 64), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&[command(Rule::Join)], 96), Err(Error::Shape));
    assert_eq!(
        gpu.evaluate(&vec![command(Rule::Counter); 1026], 256),
        Err(Error::Shape)
    );
}

#[test]
fn given_an_unsupported_history_rule_when_mixed_with_counter_then_the_whole_batch_is_refused() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    let calls = [command(Rule::Counter), command(Rule::Calendar)];
    assert_eq!(gpu.evaluate(&calls, 64), Err(Error::Shape));
}

#[test]
fn given_another_module_when_evaluating_locally_then_no_cross_module_dispatch_is_possible() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    assert_eq!(
        gpu.evaluate(&[command(Rule::Project)], 128),
        Err(Error::Shape)
    );
}

#[test]
fn given_portable_rules_without_a_worker_when_evaluating_then_no_host_decisions_are_returned() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    let calls = [
        command(Rule::Counter),
        command(Rule::Join),
        command(Rule::Draw),
        command(Rule::Branch),
        command(Rule::Reconstruct),
        command(Rule::Reflection),
    ];
    let response: Result<Vec<Decision>, Error> = gpu.evaluate(&calls, 128);
    assert_eq!(response, Err(Error::Worker));
}

#[test]
fn given_the_last_legal_row_when_evaluating_locally_then_it_reaches_the_worker_boundary() {
    let gpu = LocalGpu::open("missing-worker", REVIEWED).unwrap();
    let calls = vec![Call::new(Rule::Counter, &[0; 6]).unwrap(); 1025];
    assert_eq!(gpu.evaluate(&calls, 256), Err(Error::Worker));
}
