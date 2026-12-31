//! Process-wide counters for the isolated Metal qualification binary.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Meter;

#[global_allocator]
static HEAP: Meter = Meter;
static COUNTS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];

// SAFETY: the system allocator receives the original pointer and layout.
// Static atomics never allocate. Snapshots are taken outside concurrent work.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: same contract as the caller.
        let address = unsafe { System.alloc(layout) };
        if !address.is_null() {
            COUNTS[0].fetch_add(1, Relaxed);
            COUNTS[1].fetch_add(layout.size(), Relaxed);
        }
        address
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        // SAFETY: the caller returns the original allocation and layout.
        unsafe { System.dealloc(address, layout) }
        COUNTS[2].fetch_add(1, Relaxed);
        COUNTS[3].fetch_add(layout.size(), Relaxed);
    }
}

#[derive(Clone, Copy, Debug)]
struct Totals([usize; 4]);

impl Totals {
    fn read() -> Self {
        Self(std::array::from_fn(|i| COUNTS[i].load(Relaxed)))
    }

    fn since(self, before: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i].wrapping_sub(before.0[i])))
    }

    fn balanced(self) -> bool {
        let [blocks, bytes, frees, released] = self.0;
        blocks == frees && bytes == released
    }
}

unsafe extern "C" {
    fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, out: *mut std::ffi::c_void, size: i32) -> i32;
    fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
}

fn files() -> Option<Vec<[i32; 2]>> {
    // macOS PROC_PIDLISTFDS. Each proc_fdinfo is an i32 and a u32.
    let mut records = [[0_i32; 2]; 512];
    let size = size_of_val(&records) as i32;
    // SAFETY: query this process only. Reject a possibly truncated response.
    let used = unsafe {
        proc_pidinfo(
            std::process::id() as i32,
            1,
            0,
            records.as_mut_ptr().cast(),
            size,
        )
    };
    if used <= 0 || used >= size || used % 8 != 0 {
        return None;
    }
    let mut result = records[..used as usize / 8].to_vec();
    result.sort_unstable();
    Some(result)
}

fn reaped() -> bool {
    // SAFETY: WNOHANG on the laboratory parent's own children, after join.
    let status = unsafe { waitpid(-1, &mut 0, 1) };
    status == -1 && std::io::Error::last_os_error().raw_os_error() == Some(10) // ECHILD
}

use std::path::PathBuf;

fn cache_dir() -> Option<PathBuf> {
    let temp = std::env::temp_dir().canonicalize().ok()?;
    Some(temp.parent()?.join("C/com.apple.metal"))
}

fn pair(paths: &[PathBuf; 2]) -> bool {
    let Some(dir) = paths[0].parent() else {
        return false;
    };
    if dir.parent().is_none() || dir.parent() != cache_dir().as_deref() {
        return false;
    }
    ["functions.data", "functions.list"]
        .iter()
        .all(|name| paths.contains(&dir.join(name)))
}

#[cfg(not(test))]
fn cache_file(record: [i32; 2]) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    unsafe extern "C" {
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    }
    let [fd, kind] = record;
    let mut bytes = [0u8; 1024];
    // SAFETY: F_GETPATH (50) takes a writable MAXPATHLEN-byte buffer.
    if kind != 1 || unsafe { fcntl(fd, 50, bytes.as_mut_ptr()) } != 0 {
        return None;
    }
    let path = std::ffi::CStr::from_bytes_until_nul(&bytes).ok()?;
    Some(std::ffi::OsStr::from_bytes(path.to_bytes()).into())
}

#[cfg(not(test))]
fn descriptors(worker: bool, initial: Option<Vec<[i32; 2]>>) -> Option<usize> {
    let before = initial?;
    let mut after = files()?;
    if before == after {
        return Some(0);
    }
    if !worker || !before.iter().all(|record| after.contains(record)) {
        return None;
    }
    after.retain(|record| !before.contains(record));
    let [a, b] = after.as_slice() else {
        return None;
    };
    pair(&[cache_file(*a)?, cache_file(*b)?]).then_some(2)
}

fn warm() {
    drop(std::io::stdin().lock());
    drop(std::io::stdout().lock());
    drop(std::io::stderr().lock());
    let _ = std::thread::current();
    let _ = std::env::current_exe();
    let _ = std::time::Instant::now();
}

#[cfg(not(test))]
/// Check the process balance outside all scoped work in the laboratory.
pub fn measure(run: fn() -> std::process::ExitCode) -> std::process::ExitCode {
    use std::process::ExitCode;
    let worker = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--metal-worker");
    warm();
    drop(super::idle().expect("fresh process"));
    let initial = files();
    let start = Totals::read();
    let status = run();
    let totals = Totals::read().since(start);
    let [allocated, bytes, freed, released] = totals.0;
    let role = if worker { "worker" } else { "parent" };
    let system = descriptors(worker, initial);
    let closed = system.is_some();
    let cache = system.unwrap_or(usize::MAX);
    let joined = reaped();
    eprintln!(
        "Metal heap role={role} blocks={allocated} bytes={bytes} frees={freed} released={released} cache={cache} closed={closed} reaped={joined}"
    );
    if totals.balanced() && allocated > 0 && closed && joined {
        status
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_retained_allocation_when_checking_the_exit_then_reject_it() {
        let before = Totals::read();
        let hold = std::hint::black_box(vec![0u8; 257]);
        let held = Totals::read();
        drop(hold);
        assert!(!held.since(before).balanced());
        assert!(Totals::read().since(before).balanced());
    }

    #[test]
    fn given_matching_bytes_when_the_block_counts_differ_then_reject() {
        assert!(!Totals([1, 32, 2, 32]).balanced());
    }

    #[test]
    fn given_matching_counts_when_the_byte_totals_differ_then_reject() {
        assert!(!Totals([2, 33, 2, 32]).balanced());
    }

    #[test]
    fn given_a_scoped_transfer_when_another_thread_frees_it_then_balance() {
        warm();
        let before = Totals::read();
        let block = vec![0u8; 257];
        std::thread::scope(|s| s.spawn(move || drop(block)).join().unwrap());
        let delta = Totals::read().since(before);
        assert!(delta.0[1] >= 257);
        assert!(delta.balanced(), "{delta:?}");
    }

    #[test]
    fn given_an_extra_descriptor_when_checking_the_parent_then_detect_the_leak() {
        let before = files().unwrap();
        let file = std::fs::File::open("/dev/null").unwrap();
        assert_ne!(before, files().unwrap());
        drop(file);
        assert_eq!(before, files().unwrap());
    }

    #[test]
    fn given_a_child_without_wait_when_checking_the_parent_then_reject_it() {
        let mut child = std::process::Command::new("/bin/cat")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        assert!(!reaped());
        drop(child.stdin.take());
        assert!(child.wait().unwrap().success());
        assert!(reaped());
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    #[test]
    fn given_a_single_cache_file_when_classifying_the_pair_then_refuse() {
        let cache = cache_dir().unwrap();
        let path = cache.join("16777235_322/functions.data");
        assert!(!pair(&[path.clone(), path]));
    }

    #[test]
    fn given_two_distinct_directories_when_classifying_the_pair_then_refuse() {
        let cache = cache_dir().unwrap();
        assert!(!pair(&[
            cache.join("1/functions.data"),
            cache.join("2/functions.list")
        ]));
    }

    #[test]
    fn given_both_known_cache_files_when_classifying_then_confirm_their_origin() {
        let cache = cache_dir().unwrap();
        assert!(pair(&[
            cache.join("1/functions.list"),
            cache.join("1/functions.data")
        ]));
    }

    #[test]
    fn given_other_files_with_the_same_names_when_classifying_then_refuse() {
        assert!(!pair(&[
            "/tmp/1/functions.list".into(),
            "/tmp/1/functions.data".into()
        ]));
    }
}
