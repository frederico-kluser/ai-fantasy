//! Synthetic driver. It exposes no context creation or simulation function.

use super::*;
use crate::capacity::MIB;
use hermeneutic_schema::SM_89;

struct Driver {
    list: Vec<Adapter>,
    result: Stats,
    active: bool,
}

impl Default for Driver {
    fn default() -> Self {
        Self {
            list: vec![cuda(1), cuda(2)],
            result: Stats {
                compute: SM_89,
                bytes: 8188 * MIB,
                limits: Limits {
                    threads: 1024,
                    block: [1024, 1024, 64],
                    grid: [2_147_483_647, 65535, 65535],
                    shared: 49152,
                    warp: 32,
                    processors: 36,
                },
            },
            active: false,
        }
    }
}

impl Api for Driver {
    fn version(&self) -> Result<u32, Error> {
        Ok(13000)
    }
    fn count(&self) -> Result<usize, Error> {
        Ok(self.list.len())
    }
    fn adapter(&self, n: usize) -> Result<Adapter, Error> {
        self.list.get(n).copied().ok_or(Error::Inventory)
    }
    fn compute(&self, _device: i32) -> Result<hermeneutic_schema::ComputeCapability, Error> {
        Ok(self.result.compute)
    }
    fn stats(&self, _device: i32) -> Result<Stats, Error> {
        Ok(self.result)
    }
    fn idle(&self, _device: i32) -> Result<(), Error> {
        if self.active {
            Err(Error::Context)
        } else {
            Ok(())
        }
    }
}

#[test]
fn given_two_nvidia_cards_and_an_igpu_when_inspected_then_the_profile_is_anonymous_and_complete() {
    let profile = verify(&Driver::default(), id(2), 1).unwrap();
    let text = profile.to_string();

    assert!(text.contains("cc=8.9"));
    assert!(text.contains("nvidia=2 intel=1"));
    assert!(text.contains("context=none"));
    assert!(text.contains("max_threads=1024"));
    assert!(text.contains("model=RTX4070Laptop"));
    assert!(!text.contains("GPU-"));
    assert!(!text.contains("LocalId"));
    assert!(!text.contains('/'));
}

#[test]
fn given_a_new_enumeration_order_when_repeating_the_query_then_the_report_is_identical() {
    let mut driver = Driver::default();
    let original = verify(&driver, id(2), 1).unwrap();
    driver.list.reverse();

    assert_eq!(verify(&driver, id(2), 1), Ok(original));
}

#[test]
fn given_an_incompatible_architecture_when_selecting_then_launch_is_blocked() {
    let mut driver = Driver::default();
    driver.result.compute.minor = 6;

    assert_eq!(verify(&driver, id(2), 1), Err(Error::Capability));
}

#[test]
fn given_a_small_shared_budget_when_inspecting_then_no_context_is_created() {
    let mut driver = Driver::default();
    driver.result.bytes = 2576 * MIB - 1;

    assert_eq!(verify(&driver, id(1), 1), Err(Error::Memory));
}

#[test]
fn given_the_exact_probe_and_system_floor_when_inspecting_then_the_capacity_test_passes() {
    let mut driver = Driver::default();
    driver.result.bytes = 2576 * MIB;

    assert!(verify(&driver, id(1), 1).is_ok());
}

#[test]
fn given_a_grid_with_an_empty_dimension_when_checking_limits_then_the_device_is_rejected() {
    let mut driver = Driver::default();
    driver.result.limits.grid[1] = 0;

    assert_eq!(verify(&driver, id(1), 1), Err(Error::Limits));
}

#[test]
fn given_a_short_block_when_checking_limits_then_the_probe_is_unsupported() {
    let mut driver = Driver::default();
    driver.result.limits.block[0] = 255;

    assert_eq!(verify(&driver, id(1), 1), Err(Error::Limits));
}

#[test]
fn given_insufficient_threads_when_querying_then_the_device_is_unsupported() {
    let mut driver = Driver::default();
    driver.result.limits.threads = 128;

    assert_eq!(verify(&driver, id(1), 1), Err(Error::Limits));
}

#[test]
fn given_a_missing_selected_card_when_the_snapshot_changes_then_reselection_is_forbidden() {
    assert_eq!(
        verify(&Driver::default(), id(8), 1),
        Err(Error::UnknownSelector)
    );
}

#[test]
fn given_an_active_context_when_qualifying_then_the_before_creation_proof_is_invalid() {
    let driver = Driver {
        active: true,
        ..Driver::default()
    };

    assert_eq!(verify(&driver, id(1), 1), Err(Error::Context));
}

#[test]
fn given_no_cuda_devices_when_the_igpu_remains_then_the_query_fails() {
    let driver = Driver {
        list: vec![],
        ..Driver::default()
    };

    assert_eq!(verify(&driver, id(1), 1), Err(Error::NoDevice));
}

#[test]
fn given_no_integrated_device_when_verifying_then_only_nvidia_is_reported() {
    let profile = verify(&Driver::default(), id(1), 0).unwrap();

    assert!(profile.to_string().contains("nvidia=2 intel=0"));
}

#[test]
fn given_an_oversized_inventory_when_verifying_then_allocation_is_bounded() {
    assert_eq!(
        verify(&Driver::default(), id(2), 10000),
        Err(Error::Inventory)
    );
}

fn frame() -> Vec<u8> {
    let mut bytes = Vec::new();
    Profile::send(verify(&Driver::default(), id(2), 1), &mut bytes).unwrap();
    bytes
}

#[test]
fn given_a_profile_when_roundtripping_then_the_frame_is_bounded_and_verified() {
    let bytes = frame();
    assert_eq!(bytes.len(), 136);
    assert_eq!(
        Profile::receive(bytes.as_slice()),
        verify(&Driver::default(), id(2), 1)
    );
}

#[test]
fn given_a_partial_reply_when_reading_then_it_cannot_authorize() {
    assert_eq!(Profile::receive(&frame()[..135]), Err(Error::Protocol));
}

#[test]
fn given_an_invalid_capacity_in_the_frame_when_receiving_then_it_is_rejected() {
    let mut bytes = frame();
    bytes[48..56].fill(0);
    assert_eq!(Profile::receive(bytes.as_slice()), Err(Error::Memory));
}

#[test]
fn given_an_invalid_error_tag_when_receiving_then_the_protocol_fails_closed() {
    assert_eq!(
        Profile::receive([255_u8; 136].as_slice()),
        Err(Error::Protocol)
    );
}

#[test]
fn given_a_denial_when_reporting_then_only_the_typed_error_crosses_the_pipe() {
    let mut bytes = Vec::new();
    Profile::send(Err(Error::Permission), &mut bytes).unwrap();
    assert_eq!(Profile::receive(bytes.as_slice()), Err(Error::Permission));
}

#[test]
fn given_an_opaque_driver_status_when_reporting_then_the_number_is_retained() {
    let mut bytes = Vec::new();
    Profile::send(Err(Error::Driver(999)), &mut bytes).unwrap();
    assert_eq!(Profile::receive(bytes.as_slice()), Err(Error::Driver(999)));
}

#[test]
fn given_less_driver_memory_when_accounting_then_charges_come_out_of_the_smaller_total() {
    let p = verify(&Driver::default(), id(2), 1).unwrap();
    assert_eq!(p.available(7700 * MIB, 600 * MIB), 7588 * MIB);
    assert_eq!(p.available(7000 * MIB, 600 * MIB), 7000 * MIB);
    assert_eq!(p.available(7000 * MIB, u64::MAX), 0);
}

#[test]
fn given_a_zero_driver_version_when_decoding_then_no_profile_is_accepted() {
    let mut data = frame();
    data[8..16].fill(0);
    assert_eq!(Profile::receive(data.as_slice()), Err(Error::Protocol));
}

#[test]
fn given_no_gpu_when_decoding_then_no_profile_is_accepted() {
    let mut data = frame();
    data[16..24].fill(0);
    assert_eq!(Profile::receive(data.as_slice()), Err(Error::Protocol));
}

#[test]
fn given_too_many_devices_when_decoding_then_no_profile_is_accepted() {
    let mut data = frame();
    data[24..32].fill(255);
    assert_eq!(Profile::receive(data.as_slice()), Err(Error::Protocol));
}

#[test]
fn given_a_nonstandard_warp_when_verifying_then_limits_reject_it() {
    let mut driver = Driver::default();
    driver.result.limits.warp = 16;

    assert_eq!(verify(&driver, id(1), 0), Err(Error::Limits));
}

mod local;
