//! Local selection never starts an unrequested or unsupported CPU backend.
use hermeneutic_core::{Backend, Error, LocalGpu};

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
