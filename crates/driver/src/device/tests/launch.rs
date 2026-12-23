//! Validate the invariants at the ABI boundary without loading a driver.

use super::*;

#[test]
fn given_the_two_ptx_parameters_when_checked_then_the_first_is_a_device_pointer_and_the_second_a_word()
 {
    assert_eq!(parameter(0, 0, 8), Ok(()));
    assert_eq!(parameter(1, 8, 4), Ok(()));
    assert!(parameter(1, 4, 4).is_err());
    assert!(parameter(2, 12, 4).is_err());
    assert!(parameter(0, 0, 4).is_err());
}

#[test]
fn given_partial_or_unaligned_allocations_when_checked_then_the_transfer_is_refused() {
    let allocation = |address, len| Buffer { address, len };
    assert_eq!(allocation(256, 2368).check(2368), Ok(()));
    assert!(allocation(257, 2368).check(2368).is_err());
    assert!(allocation(0, 2368).check(2368).is_err());
    assert!(allocation(256, 2367).check(2368).is_err());
    assert!(allocation(u64::MAX - 7, 2368).check(2368).is_err());
    assert_eq!(allocation(256, 16528).check(16528), Ok(()));
    assert!(allocation(256, 16527).check(16528).is_err());
    assert!(allocation(256, 0).check(0).is_err());
}

#[test]
fn given_nonfinite_or_negative_timing_when_converting_then_the_measurement_cannot_pass() {
    assert_eq!(elapsed_ns(0.25), Ok(250000));
    assert_eq!(elapsed_ns(1.0 / 1024.0), Ok(977));
    assert!(elapsed_ns(f32::NAN).is_err());
    assert!(elapsed_ns(f32::INFINITY).is_err());
    assert!(elapsed_ns(-0.1).is_err());
}

use super::super::super::tests::empty;
use super::super::tests::inert;
use crate::device::probe::{Pattern, Plan, Vector};
use std::cell::Cell;

// These callbacks exercise parameter packing, lengths, event flags and
// release paths only. They never execute a host version of the kernel.
struct Spy(Cell<(u64, u32, u32)>);
impl Invoke for Spy {
    unsafe fn invoke(&self, _: Raw, job: Job, stream: Raw, args: &mut [Raw; 2]) -> i32 {
        assert!(!stream.is_null());
        assert_eq!(job.grid(), if job.count() == 1025 { 17 } else { 1 });
        // SAFETY: Invoke requires the two live aligned values in this order.
        let (address, count) = unsafe { (*args[0].cast::<u64>(), *args[1].cast::<u32>()) };
        self.0.set((address, count, job.block()));
        0
    }
}

extern "C" fn valid(handle: Raw) -> i32 {
    i32::from(handle.is_null())
}
unsafe extern "C" fn count(_: Raw, n: *mut usize) -> i32 {
    // SAFETY: the table caller supplies one mutable count slot.
    unsafe { n.write(2) };
    0
}
unsafe extern "C" fn param(_: Raw, i: usize, offset: *mut usize, size: *mut usize) -> i32 {
    // SAFETY: two exclusive output slots as in cuFuncGetParamInfo.
    unsafe {
        offset.write(i * 8);
        size.write(if i == 0 { 8 } else { 4 });
    }
    0
}
unsafe extern "C" fn allocate(address: *mut u64, bytes: usize) -> i32 {
    // SAFETY: unique device-address slot. The returned tag is never dereferenced.
    unsafe { address.write(0x1_0000_0100) };
    i32::from(!matches!(bytes, 2368 | 16528))
}
extern "C" fn release(address: u64) -> i32 {
    i32::from(address != 0x1_0000_0100)
}
extern "C" fn upload(address: u64, host: *const c_void, bytes: usize) -> i32 {
    i32::from(host.is_null() || !matches!(bytes, 2368 | 16528) || release(address) != 0)
}
extern "C" fn download(host: Raw, address: u64, bytes: usize) -> i32 {
    upload(address, host, bytes)
}
unsafe extern "C" fn create(out: *mut Raw, flags: u32) -> i32 {
    // SAFETY: writable event slot. The sentinel is compared only.
    unsafe { out.write(ptr::dangling_mut()) };
    i32::from(flags != 1)
}
extern "C" fn record(event: Raw, stream: Raw) -> i32 {
    i32::from(stream.is_null() || event.is_null())
}
unsafe extern "C" fn elapsed(ms: *mut f32, _: Raw, _: Raw) -> i32 {
    // SAFETY: the event wrapper supplies an aligned writable float.
    unsafe { ms.write(0.125) };
    0
}
extern "C" fn drain() -> i32 {
    0
}
unsafe extern "C" fn memory(free: *mut usize, total: *mut usize) -> i32 {
    // SAFETY: disjoint live size_t outputs in the context wrapper.
    unsafe {
        free.write(5 << 30);
        total.write(7 << 30);
    }
    0
}

fn calls() -> Operations {
    Operations {
        prepare: valid,
        count,
        param,
        allocate,
        release,
        upload,
        download,
        stream_create: create,
        stream_destroy: valid,
        finish: valid,
        create,
        destroy: valid,
        record,
        wait: valid,
        elapsed,
        drain,
        _library: Library::open(c"libc.so.6").unwrap(),
    }
}

fn with_kernel<T>(verify: impl FnOnce(&mut Kernel<'_, '_>, &Spy) -> T) -> T {
    let driver = empty();
    let mut session = inert(&driver);
    session.job = task();
    session.function = ptr::dangling_mut();
    session.context = ptr::dangling_mut();
    session.table.free = memory;
    let spy = Spy(Cell::default());
    let mut k = Kernel {
        session: &mut session,
        launcher: &spy,
        calls: calls(),
        data: Buffer::default(),
        stream: ptr::null_mut(),
        events: [ptr::null_mut(); 2],
        clock: Instant::now(),
    };
    verify(&mut k, &spy)
}

fn task() -> Job {
    Job::Abi(Plan::new(33, 128, Pattern::Max).unwrap())
}

#[test]
fn given_abi_callbacks_when_the_wrapper_submits_then_64_bit_device_address_and_scalar_count_survive()
 {
    with_kernel(|k, spy| {
        k.parameters().unwrap();
        assert_eq!(k.available(), Ok(5 << 30));
        k.allocate(2368).unwrap();
        k.upload(&task().input()).unwrap();
        k.uploaded().unwrap();
        k.stream().unwrap();
        k.event(Event::Start).unwrap();
        k.event(Event::End).unwrap();
        k.record(Event::Start).unwrap();
        k.submit(task()).unwrap();
        assert_eq!(spy.0.get(), (0x1_0000_0100, 33, 128));
        k.record(Event::End).unwrap();
        k.wait().unwrap();
        k.finish().unwrap();
        assert_eq!(k.elapsed(), Ok(125000));
        k.download(&mut task().input()).unwrap();
        assert_eq!(k.close(Event::End), 0);
        assert_eq!(k.close(Event::Start), 0);
        assert_eq!(k.close_stream(), 0);
        assert_eq!(k.release(), 0);
    });
}

#[test]
fn given_no_bound_memory_when_the_wrapper_is_called_then_no_argument_is_forwarded() {
    with_kernel(|k, spy| {
        assert!(k.allocate(2369).is_err());
        assert!(k.submit(task()).is_err());
        assert!(k.upload(&[1; 16]).is_err());
        assert!(k.download(&mut [1; 16]).is_err());
        assert_eq!(spy.0.get(), (0, 0, 0));
        assert_eq!(k.release(), -1);
    });
}

#[test]
fn given_live_handles_when_creation_or_destruction_is_repeated_then_the_second_attempt_fails() {
    with_kernel(|k, _| {
        k.allocate(2368).unwrap();
        assert!(k.allocate(2368).is_err());
        assert!(k.submit(Job::Load).is_err());
        assert_eq!(k.release(), 0);
        assert_eq!(k.release(), -1);
    });
}

#[test]
fn given_one_live_event_when_its_handle_is_consumed_then_no_operation_can_reuse_it() {
    with_kernel(|k, _| {
        k.event(Event::End).unwrap();
        assert!(k.event(Event::End).is_err());
        assert_eq!(k.drain(), 0);
        assert_eq!(k.close(Event::End), 0);
        assert_eq!(k.close(Event::End), -1);
        assert!(k.wait().is_err());
        assert!(k.record(Event::End).is_err());
        assert!(k.elapsed().is_err());
    });
}

#[test]
fn given_an_explicit_queue_when_consumed_then_double_release_and_implicit_launch_are_refused() {
    with_kernel(|k, spy| {
        k.allocate(task().size()).unwrap();
        assert_eq!(k.submit(task()), Err(-1));
        k.stream().unwrap();
        assert_eq!(k.stream(), Err(-1));
        assert_eq!(k.finish(), Ok(()));
        assert_eq!(k.close_stream(), 0);
        assert_eq!(k.close_stream(), -1);
        assert_eq!(k.finish(), Err(-1));
        assert!(k.submit(task()).is_err());
        assert_eq!(k.release(), 0);
        assert_eq!(spy.0.get(), (0, 0, 0));
    });
}

#[test]
fn given_equal_argument_types_when_the_frame_belongs_to_another_entry_then_no_launch_can_escape() {
    with_kernel(|k, spy| {
        let job = Job::Dispatch(Vector::new(140, 64).unwrap());
        assert_eq!(job.size(), task().size());
        k.allocate(job.size()).unwrap();
        k.stream().unwrap();
        assert!(k.submit(job).is_err());
        assert_eq!(spy.0.get(), (0, 0, 0));
        assert_eq!(k.close_stream(), 0);
        assert_eq!(k.release(), 0);
    });
}

#[test]
fn given_a_large_dispatch_when_packed_then_the_driver_sees_the_complete_count_and_geometry() {
    with_kernel(|k, spy| {
        let job = Job::Dispatch(Vector::new(1025, 64).unwrap());
        k.session.job = job;
        let out = dispatch::run(k, job, || true).unwrap();
        assert_eq!(out.bytes.len(), 16528);
        assert_eq!(out.progress.live(), 0);
        assert_eq!(spy.0.get(), (0x1_0000_0100, 1025, 64));
        assert!(k.stream.is_null());
        assert!(k.events.iter().all(|evt| evt.is_null()));
        assert_eq!(k.data.address, 0);
    });
}
