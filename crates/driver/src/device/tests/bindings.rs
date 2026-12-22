//! Exercise the ABI wrappers without loading CUDA or dereferencing pointers.
//! Empty successful replies leave every initialized output at its default.

use super::*;

extern "C" fn init(_: u32) -> i32 {
    0
}
extern "C" fn scalar(_: *mut i32) -> i32 {
    0
}
extern "C" fn device(_: *mut i32, _: i32) -> i32 {
    0
}
extern "C" fn name(_: *mut c_char, len: i32, _: i32) -> i32 {
    if len == 128 { 0 } else { 1 }
}
extern "C" fn uuid(_: *mut Uuid, _: i32) -> i32 {
    0
}
extern "C" fn attribute(_: *mut i32, key: i32, _: i32) -> i32 {
    match key {
        1..=8 | 10 | 16 | 75 | 76 => 0,
        _ => 1,
    }
}
extern "C" fn bytes(_: *mut usize, _: i32) -> i32 {
    0
}
extern "C" fn current(_: *mut *mut c_void) -> i32 {
    0
}
extern "C" fn primary(_: i32, _: *mut u32, _: *mut i32) -> i32 {
    0
}

pub(super) fn empty() -> Driver {
    Driver {
        init,
        version: scalar,
        count: scalar,
        device,
        name,
        uuid,
        attribute,
        bytes,
        current,
        primary,
        _library: Library::open(c"libc.so.6").unwrap(),
    }
}

#[test]
fn given_an_empty_version_when_calling_the_wrapper_then_no_driver_is_assumed() {
    assert_eq!(empty().version(), Err(Error::Unavailable));
}

#[test]
fn given_a_zero_count_when_querying_then_the_library_never_invents_a_device() {
    assert_eq!(empty().count(), Ok(0));
}

#[test]
fn given_an_unwritten_identity_when_checking_then_zero_initialized_storage_fails_closed() {
    assert!(matches!(empty().adapter(0), Err(Error::InvalidSelector)));
}

#[test]
fn given_an_out_of_range_ordinal_when_querying_then_the_conversion_fails() {
    assert!(matches!(empty().adapter(usize::MAX), Err(Error::Inventory)));
}

#[test]
fn given_an_empty_device_query_when_checking_then_unverified_limits_are_never_accepted() {
    let stats = empty().stats(0).unwrap();
    assert_eq!(stats.bytes, 0);
    assert_eq!(stats.compute, ComputeCapability { major: 0, minor: 0 });
    assert_eq!(stats.limits.block, [0; 3]);
    assert_eq!(stats.limits.grid, [0; 3]);
}

#[test]
fn given_a_primary_permission_error_when_the_current_context_is_null_then_inspection_is_refused() {
    extern "C" fn denied(_: i32, _: *mut u32, _: *mut i32) -> i32 {
        800
    }
    let mut driver = empty();
    driver.primary = denied;

    assert_eq!(driver.idle(0), Err(Error::Permission));
}

#[test]
fn given_a_null_current_and_an_inactive_primary_when_queried_then_no_context_is_active() {
    assert_eq!(empty().idle(0), Ok(()));
}
