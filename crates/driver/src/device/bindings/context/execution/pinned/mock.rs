//! Test-only CUDA callbacks. Distinct page storage stays alive on this
//! test's thread even for a deliberately failed context drain.

use super::*;
use std::cell::{RefCell, UnsafeCell};

pub(super) const BASE: u64 = 1 << 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Call {
    Allocate,
    Release,
    Stream,
    Close,
    Create,
    Destroy,
    Upload,
    Download,
    Record,
    Wait,
    Finish,
    Drain,
}

#[derive(Default)]
struct Log {
    device: [Block; LANES],
    history: Vec<(Call, usize)>,
    fail: Option<(Call, usize)>,
}

thread_local! {
    static LOG: RefCell<Log> = RefCell::default();
    static HOST: [UnsafeCell<[u8; PAGE]>; LANES] = const {
        [const { UnsafeCell::new([0; PAGE]) }; LANES]
    };
}

pub(super) fn table() -> Copies {
    LOG.set(Log::default());
    Copies {
        allocate,
        release,
        upload,
        download,
        stream,
        close,
        create,
        destroy,
        record,
        wait,
        finish,
        drain,
        _library: Library::system().unwrap(),
    }
}

pub(super) fn calls(call: Call) -> Vec<usize> {
    LOG.with_borrow(|log| {
        log.history
            .iter()
            .filter_map(|&(kind, id)| (call == kind).then_some(id))
            .collect()
    })
}

pub(super) fn fail(call: Call, slot: usize) {
    LOG.with_borrow_mut(|log| log.fail = Some((call, slot)));
}

pub(super) fn drained_before_release() -> bool {
    LOG.with_borrow(|log| {
        let first = log.history.iter().find(|(kind, _)| {
            matches!(
                kind,
                Call::Drain | Call::Release | Call::Destroy | Call::Close
            )
        });
        first == Some(&(Call::Drain, 0))
    })
}

fn note(call: Call, id: usize) -> i32 {
    LOG.with_borrow_mut(|log| {
        log.history.push((call, id));
        if log.fail == Some((call, id)) { 73 } else { 0 }
    })
}

fn page(id: usize) -> Raw {
    HOST.with(|pages| pages[id].get().cast())
}

unsafe extern "C" fn allocate(out: *mut Raw, bytes: usize) -> i32 {
    let id = calls(Call::Allocate).len();
    if id >= LANES || bytes != PAGE {
        return -1;
    }
    // SAFETY: each live lane receives a distinct test-thread page. The
    // wrapper supplies one initialized, exclusive output for the pointer.
    unsafe { out.write(page(id)) };
    note(Call::Allocate, id)
}

extern "C" fn release(host: Raw) -> i32 {
    let Some(id) = (0..LANES).find(|&i| page(i) == host) else {
        return -1;
    };
    note(Call::Release, id)
}

fn device_region(address: u64, bytes: usize) -> Option<usize> {
    let offset = usize::try_from(address.checked_sub(BASE)?).ok()?;
    let id = offset.checked_div(bytes)?;
    (bytes == 16 && offset.is_multiple_of(bytes) && id < LANES).then_some(id)
}

unsafe extern "C" fn upload(dst: u64, src: *const c_void, bytes: usize, stream: Raw) -> i32 {
    let Some(id) = device_region(dst, bytes) else {
        return -1;
    };
    if page(id).cast_const() != src || stream.addr() != id + 1 {
        return -1;
    }
    // SAFETY: the wrapper supplied this lane's initialized 16-byte prefix.
    let block = unsafe { src.cast::<Block>().read() };
    LOG.with_borrow_mut(|log| log.device[id] = block);
    note(Call::Upload, id)
}

unsafe extern "C" fn download(dst: Raw, src: u64, bytes: usize, stream: Raw) -> i32 {
    let Some(id) = device_region(src, bytes) else {
        return -1;
    };
    let Some(slot) = (0..LANES).find(|&i| page(i) == dst) else {
        return -1;
    };
    if stream.addr() != slot + 1 {
        return -1;
    }
    let block = LOG.with_borrow(|log| log.device[id]);
    // SAFETY: the test's private destination has room for all 16 bytes.
    unsafe { dst.cast::<Block>().write(block) };
    note(Call::Download, slot)
}

unsafe extern "C" fn stream(out: *mut Raw, flags: u32) -> i32 {
    let id = calls(Call::Stream).len();
    if flags != 1 {
        return -1;
    }
    // SAFETY: one exclusive initialized output, token never dereferenced.
    unsafe { out.write(ptr::without_provenance_mut(id + 1)) };
    note(Call::Stream, id)
}

unsafe extern "C" fn create(out: *mut Raw, flags: u32) -> i32 {
    let id = calls(Call::Create).len();
    if flags != 1 {
        return -1;
    }
    // SAFETY: one exclusive initialized output, token never dereferenced.
    unsafe { out.write(ptr::without_provenance_mut(id + 11)) };
    note(Call::Create, id)
}

extern "C" fn record(event: Raw, stream: Raw) -> i32 {
    if stream.addr().checked_add(10) != Some(event.addr()) {
        return -1;
    }
    note(Call::Record, event.addr().wrapping_sub(11))
}

extern "C" fn wait(event: Raw) -> i32 {
    note(Call::Wait, event.addr().wrapping_sub(11))
}

extern "C" fn finish(stream: Raw) -> i32 {
    note(Call::Finish, stream.addr().wrapping_sub(1))
}

extern "C" fn destroy(event: Raw) -> i32 {
    note(Call::Destroy, event.addr().wrapping_sub(11))
}

extern "C" fn close(stream: Raw) -> i32 {
    note(Call::Close, stream.addr().wrapping_sub(1))
}

extern "C" fn drain() -> i32 {
    note(Call::Drain, 0)
}
