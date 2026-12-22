//! Contract of the host library build.
use hermeneutic_core::{ComputeCapability, build_info};

#[test]
fn given_a_host_build_when_inspected_then_it_names_the_compiled_gpu_target() {
    let info = build_info();

    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(info.driver, "CUDA Driver API");
    assert_eq!(info.compute, ComputeCapability { major: 8, minor: 9 });
    assert_eq!(size_of::<ComputeCapability>(), 4);
}
