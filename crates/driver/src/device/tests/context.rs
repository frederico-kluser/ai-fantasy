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
unsafe extern "C" fn load_ex(
    _: *mut Raw,
    code: *const c_void,
    count: u32,
    option: *mut u32,
    value: *mut Raw,
) -> i32 {
    if count != 1 || code.is_null() || option.is_null() || value.is_null() {
        return 1;
    }
    // SAFETY: the wrapper provides one live tag and one live value slot.
    // The scalar carried in the slot is never dereferenced.
    match unsafe { (*option, (*value).addr()) } {
        (7, 1) => 218,
        _ => 1,
    }
}
extern "C" fn find(_: *mut Raw, _: Raw, _: *const c_char) -> i32 {
    500
}
extern "C" fn attribute(_: *mut i32, key: i32, _: Raw) -> i32 {
    if key == 6 { 0 } else { 1 }
}

pub(super) fn inert(driver: &Driver) -> Session<'_> {
    Session {
        members: Vec::new(),
        driver,
        job: Job::Load,
        other: ptr::null_mut(),
        device: 0,
        table: Cuda {
            create,
            destroy: release,
            free: memory,
            load,
            load_ex,
            unload: release,
            find,
            attribute,
            _library: Library::system().unwrap(),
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

    s.other = ptr::dangling_mut();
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

unsafe extern "C" fn both(out: *mut Raw, _: Raw, entry: *const c_char) -> i32 {
    // SAFETY: the lookup contract supplies a static, NUL-terminated name
    // and an exclusive writable output. Opaque tags are never dereferenced.
    unsafe {
        let name = std::ffi::CStr::from_ptr(entry);
        let tag = match name.to_bytes() {
            b"hc_abi_v1" => 1,
            b"hc_dispatch_v1" => 2,
            _ => return 500,
        };
        out.write(ptr::without_provenance_mut(tag));
    }
    0
}

extern "C" fn version(out: *mut i32, _: i32, handle: Raw) -> i32 {
    if handle.addr() == 1 {
        return 703;
    }
    attribute(out, 6, handle)
}

#[test]
fn given_both_exports_when_selecting_dispatch_then_the_other_binary_is_still_checked() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();
    s.table.find = both;
    s.job = Job::Dispatch(crate::device::probe::Vector::new(1, 64).unwrap());
    s.find().unwrap();
    assert_eq!((s.function.addr(), s.other.addr()), (2, 1));
    s.table.attribute = version;
    assert_eq!(s.binary(), Err(703));
    assert_eq!(s.unload(), 0);
    assert!(s.function.is_null() && s.other.is_null());
}

#[test]
fn given_the_abi_export_when_selecting_load_then_dispatch_is_never_the_selected_kernel() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();
    s.table.find = both;
    s.find().unwrap();
    assert_eq!((s.function.addr(), s.other.addr()), (1, 2));
}

unsafe extern "C" fn aliased(out: *mut Raw, _: Raw, _: *const c_char) -> i32 {
    // SAFETY: the callback receives an exclusive writable output slot.
    unsafe { out.write(ptr::dangling_mut()) };
    0
}

#[test]
fn given_aliased_kernel_handles_when_resolving_then_neither_entry_can_be_used() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();
    s.table.find = aliased;
    assert_eq!(s.find(), Err(-1));
    assert!(s.function.is_null() && s.other.is_null());
}

unsafe extern "C" fn mixed_version(out: *mut i32, _: i32, handle: Raw) -> i32 {
    // SAFETY: the callback receives an exclusive writable attribute slot.
    unsafe { out.write(if handle.addr() == 1 { 89 } else { 80 }) };
    0
}

#[test]
fn given_an_unselected_kernel_of_another_architecture_when_loading_then_the_pair_is_invalid() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();
    s.table.find = both;
    s.table.attribute = mixed_version;
    s.find().unwrap();
    assert_eq!(s.binary(), Err(-1));
}

#[test]
fn given_a_failed_auxiliary_lookup_when_rolling_back_then_both_modules_remain_owned() {
    let driver = empty();
    let mut s = inert(&driver);
    s.module = ptr::dangling_mut();
    let keep = s.park(Job::Load);
    assert!(s.module.is_null());
    s.module = ptr::dangling_mut();
    assert_eq!(s.find(), Err(500));
    s.restore(keep);
    assert_eq!(s.members.len(), 1);
    assert!(!s.module.is_null());
    assert_eq!(s.unload(), 0);
    assert!(s.members.is_empty() && s.module.is_null());
}

#[test]
fn given_history_when_loading_cold_then_use_level_one_and_propagate_the_jit_fault() {
    use crate::device::probe::Batch;
    use hermeneutic_schema::batch::Mode;

    let driver = empty();
    let mut session = inert(&driver);
    session.context = ptr::dangling_mut();
    session.job = Job::Batch(Batch::new(Mode::History, 1, 64).unwrap());
    let image = Image::embedded_for(session.job.image()).unwrap();

    // The options-aware stub only reports CUDA_ERROR_INVALID_PTX for level one.
    assert_eq!(session.load(image), Err(218));
    assert!(session.module.is_null());
}
