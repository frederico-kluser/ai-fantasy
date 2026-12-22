//! Layout and identity controls for the sampler, without the NVML library.

use super::*;
use crate::capacity::MIB;

fn id(n: u8) -> LocalId {
    LocalId::new([n; 16]).unwrap()
}

fn snapshot() -> Memory {
    Memory {
        version: VERSION,
        padding: 0,
        total: 8188 * MIB,
        reserved: 100 * MIB,
        free: 2560 * MIB + 3,
        used: 5528 * MIB - 3,
    }
}

#[test]
fn given_the_nvml_v2_abi_when_measuring_then_field_offsets_and_version_match() {
    use std::mem::{align_of, offset_of, size_of};

    assert_eq!(size_of::<Memory>(), 40);
    assert_eq!(align_of::<Memory>(), 8);
    assert_eq!(VERSION, 0x02000028);
    assert_eq!(offset_of!(Memory, total), 8);
    assert_eq!(offset_of!(Memory, reserved), 16);
    assert_eq!(offset_of!(Memory, free), 24);
    assert_eq!(offset_of!(Memory, used), 32);
}

#[test]
fn given_a_byte_reading_when_charging_then_reserved_bytes_are_counted_exactly() {
    assert_eq!(snapshot().charge(), Ok((2560 * MIB + 3, 5628 * MIB - 3)));
}

#[test]
fn given_an_incompatible_memory_reply_when_reading_then_the_sampler_fails_closed() {
    let memory = Memory {
        version: 0,
        ..snapshot()
    };
    assert_eq!(memory.charge(), Err(Error::Inventory));
}

#[test]
fn given_an_overstated_vram_reading_when_sampling_then_the_reply_is_invalid() {
    let memory = Memory {
        free: u64::MAX,
        ..snapshot()
    };
    assert_eq!(memory.charge(), Err(Error::Inventory));
}

#[test]
fn given_impossible_reservations_when_measuring_then_the_sample_is_invalid() {
    let memory = Memory {
        reserved: 6000 * MIB,
        ..snapshot()
    };
    assert_eq!(memory.charge(), Err(Error::Inventory));
}

fn locate(entries: &[(LocalId, u64)]) -> Result<u64, Error> {
    find(id(2), entries.len() as u32, |i| Ok(entries[i as usize]))
}

#[test]
fn given_reordered_vram_readings_when_measuring_then_only_the_chosen_capacity_is_accounted() {
    let a = (id(1), 8056 * MIB);
    let b = (id(2), 2560 * MIB);

    assert_eq!(locate(&[a, b]), Ok(2560 * MIB));
    assert_eq!(locate(&[b, a]), Ok(2560 * MIB));
}

#[test]
fn given_an_absent_selected_device_when_sampling_then_another_row_does_not_authorize() {
    assert_eq!(locate(&[(id(1), 8188 * MIB)]), Err(Error::UnknownSelector));
}

#[test]
fn given_duplicate_measurements_when_sampling_then_the_ambiguous_reply_is_refused() {
    assert_eq!(
        locate(&[(id(2), 6250 * MIB), (id(2), 1250 * MIB)]),
        Err(Error::Duplicate)
    );
}

#[test]
fn given_a_truncated_measurement_when_sampling_then_the_reader_fails_closed() {
    assert_eq!(
        find(id(1), 1, |_| Err::<(LocalId, u64), _>(Error::Inventory)),
        Err(Error::Inventory)
    );
}

#[test]
fn given_a_malicious_device_count_when_measuring_then_no_iteration_is_attempted() {
    assert_eq!(
        find::<u64>(id(1), u32::MAX, |_| unreachable!()),
        Err(Error::Inventory)
    );
}

#[test]
fn given_no_visible_adapter_when_rechecking_then_the_sampler_stops() {
    assert_eq!(locate(&[]), Err(Error::NoDevice));
}

#[test]
fn given_standard_nvml_statuses_when_checking_then_permission_and_absence_are_distinct() {
    assert_eq!(check(0), Ok(()));
    assert_eq!(check(4), Err(Error::Permission));
    assert_eq!(check(9), Err(Error::Unavailable));
    assert_eq!(check(15), Err(Error::NoDevice));
    assert_eq!(check(999), Err(Error::Inventory));
}

fn inert(shutdown: extern "C" fn() -> i32) -> Meter {
    extern "C" fn init() -> i32 {
        0
    }
    extern "C" fn count(_: *mut u32) -> i32 {
        0
    }
    extern "C" fn device(_: u32, _: *mut Device) -> i32 {
        0
    }
    extern "C" fn uuid(_: Device, _: *mut c_char, _: u32) -> i32 {
        4
    }
    extern "C" fn memory(_: Device, _: *mut Memory) -> i32 {
        4
    }
    Meter {
        active: true,
        table: Nvml {
            init,
            shutdown,
            count,
            device,
            uuid,
            memory,
            _library: Library::open(c"libc.so.6").unwrap(),
        },
    }
}

extern "C" fn healthy() -> i32 {
    0
}

#[test]
fn given_a_null_nvml_handle_when_status_is_success_then_the_read_fails_closed() {
    assert_eq!(inert(healthy).device(0), Err(Error::Inventory));
}

#[test]
fn given_no_nvml_count_when_sampling_then_no_fake_reading_is_accepted() {
    assert_eq!(inert(healthy).read(id(2)), Err(Error::NoDevice));
}

#[test]
fn given_a_failed_shutdown_when_closing_then_the_status_is_returned_without_a_retry() {
    extern "C" fn failure() -> i32 {
        4
    }
    assert_eq!(inert(failure).close(), Err(Error::Permission));
}

#[test]
fn given_a_closed_meter_when_dropping_then_the_shutdown_is_not_repeated() {
    let mut meter = inert(healthy);
    assert_eq!(meter.release(), Ok(()));
    assert!(!meter.active);
    assert_eq!(meter.release(), Ok(()));
}

#[test]
fn given_a_zero_memory_counter_when_measuring_then_the_meter_rejects_it() {
    let empty = Memory {
        version: VERSION,
        ..Memory::default()
    };
    assert_eq!(empty.charge(), Err(Error::Inventory));
}

#[test]
fn given_an_impossible_used_value_when_measuring_then_the_meter_rejects_it() {
    let memory = Memory {
        used: u64::MAX,
        ..snapshot()
    };
    assert_eq!(memory.charge(), Err(Error::Inventory));
}
