//! Inert ABI callbacks. The sentinels below are never read or dereferenced.
use super::super::tests::empty;
use super::*;

extern "C" fn create(_: *mut Raw, _: u32, _: i32) -> i32 {
    0
}
extern "C" fn release(handle: Raw) -> i32 {
    if handle.is_null() { 1 } else { 0 }
}
extern "C" fn memory(_: *mut usize, _: *mut usize) -> i32 {
    0
}
extern "C" fn load(_: *mut Raw, _: *const c_void) -> i32 {
    0
}
extern "C" fn find(_: *mut Raw, _: Raw, _: *const c_char) -> i32 {
    500
}
extern "C" fn attribute(_: *mut i32, key: i32, _: Raw) -> i32 {
    if key == 6 { 0 } else { 1 }
}

pub(super) fn inert(driver: &Driver) -> Session<'_> {
    Session {
        driver,
        device: 0,
        table: Cuda {
            create,
            destroy: release,
            free: memory,
            load,
            unload: release,
            find,
            attribute,
            _library: Library::open(c"libc.so.6").unwrap(),
        },
        context: ptr::null_mut(),
        module: ptr::null_mut(),
        function: ptr::null_mut(),
    }
}

#[test]
fn given_an_unwritten_context_when_the_driver_returns_success_then_an_empty_handle_is_rejected() {
    assert_eq!(inert(&empty()).create(), Err(-1));
}

#[test]
fn given_an_unwritten_memory_total_when_reading_then_no_free_bytes_are_invented() {
    let driver = empty();
    let mut s = inert(&driver);
    s.context = ptr::dangling_mut();

    assert_eq!(s.free(), Err(-1));
}

#[test]
fn given_a_missing_context_when_reading_then_the_wrapper_never_calls_memory() {
    assert_eq!(inert(&empty()).free(), Err(-1));
}

#[test]
fn given_a_null_module_when_the_driver_returns_success_then_linking_is_rejected() {
    let driver = empty();
    let mut s = inert(&driver);
    s.context = ptr::dangling_mut();

    assert_eq!(s.load(Image::embedded().unwrap()), Err(-1));
}

#[test]
fn given_a_failed_lookup_when_both_names_are_probed_then_status_reaches_the_caller() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();

    assert_eq!(s.find(), Err(500));
    assert_eq!(s.absent(), 500);
}

#[test]
fn given_a_function_when_reading_binary_version_then_the_correct_attribute_is_requested() {
    let driver = empty();
    let mut s = inert(&driver);
    s.function = ptr::dangling_mut();

    assert_eq!(s.binary(), Ok(0));
}

#[test]
fn given_an_unloaded_module_when_the_function_is_queried_then_no_stale_handle_escapes() {
    let driver = empty();
    let mut s = inert(&driver);
    s.function = ptr::dangling_mut();
    s.module = ptr::dangling_mut();

    assert_eq!(s.unload(), 0);
    assert_eq!(s.binary(), Err(-1));
    assert!(s.module.is_null());
}

#[test]
fn given_a_destroyed_context_when_the_final_state_is_checked_then_the_handle_is_invalid() {
    let driver = empty();
    let mut s = inert(&driver);
    s.context = ptr::dangling_mut();

    assert_eq!(s.destroy(), 0);
    assert!(s.context.is_null());
    assert_eq!(s.inactive(), 0);
}
