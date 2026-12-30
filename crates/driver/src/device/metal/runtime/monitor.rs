//! macOS resident memory and group admission for the Metal supervisor.
use super::Error;
use std::ffi::{CStr, c_char, c_void};
use std::io::Write;
use std::ptr;
use std::time::Duration;

pub(in crate::device::metal) const TIMEOUT: Duration = Duration::from_secs(10);
const GIB: u64 = 1 << 30;
// A conservative admission margin for bounded probes.
const RESERVE: u64 = GIB / 4;

// Darwin sys/proc_info.h, struct proc_taskallinfo (64-bit). Read the BSD
// identity and the corresponding task's resident bytes in one kernel call.
#[repr(C)]
#[derive(Default)]
struct Task {
    flags: u32,
    status: u32,
    exit: u32,
    pid: u32,
    ppid: u32,
    remaining_bsd: [u32; 29],
    virtual_size: u64,
    resident: u64,
    remaining_task: [u64; 10],
}
const SIZE: i32 = size_of::<Task>() as i32;
const _: () = assert!(SIZE == 232 && std::mem::offset_of!(Task, resident) == 144);

// SAFETY: Darwin libproc.h, sys/sysctl.h and unistd.h declarations.
unsafe extern "C" {
    fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, data: *mut c_void, len: i32) -> i32;
    fn sysctlbyname(
        key: *const c_char,
        data: *mut c_void,
        size: *mut usize,
        new: *mut c_void,
        n: usize,
    ) -> i32;
    fn getppid() -> i32;
}

impl Task {
    fn checked(&self, bytes: i32, pid: u32) -> Result<(), Error> {
        const PROC_FLAG_INEXIT: u32 = 4;
        // SRUN or SSLEEP only (sys/proc.h). Reject zombies, stopped or
        // exiting processes even if libproc still reports resident pages.
        if bytes != SIZE
            || pid != self.pid
            || self.resident == 0
            || self.flags & PROC_FLAG_INEXIT != 0
            || !matches!(self.status, 2 | 3)
        {
            return Err(Error::Pressure);
        }
        Ok(())
    }
}

fn task(pid: u32) -> Result<Task, Error> {
    const PROC_PIDTASKALLINFO: i32 = 2;
    let id = i32::try_from(pid).map_err(|_| Error::Pressure)?;
    if id <= 1 {
        return Err(Error::Pressure);
    }
    let mut info = Task::default();
    // SAFETY: aligned, exclusive output with exactly the flavor's size.
    // All bit patterns are valid and libproc retains no pointers.
    let bytes = unsafe {
        proc_pidinfo(
            id,
            PROC_PIDTASKALLINFO,
            0,
            ptr::from_mut(&mut info).cast(),
            SIZE,
        )
    };
    info.checked(bytes, pid)?;
    Ok(info)
}

fn read<const N: usize>(key: &CStr) -> Result<[u8; N], Error> {
    let mut data = [0; N];
    let mut size = N;
    // SAFETY: NUL-terminated key, exclusive byte buffer with a matching
    // length. No write to the system property or retained pointer.
    let result = unsafe {
        sysctlbyname(
            key.as_ptr(),
            data.as_mut_ptr().cast(),
            &mut size,
            ptr::null_mut(),
            0,
        )
    };
    if result != 0 || size != N {
        return Err(Error::Pressure);
    }
    Ok(data)
}

// Darwin reports the system-wide free percentage shown by memory_pressure
// -Q. This is an estimate. Discard a percentage point before projecting.
fn available(total: u64, percentage: u32) -> Result<u64, Error> {
    if !(1..=100).contains(&percentage) {
        return Err(Error::Pressure);
    }
    let free = total
        .checked_mul(u64::from(percentage - 1))
        .ok_or(Error::Pressure)?
        / 100;
    if free <= 10 * GIB + RESERVE {
        return Err(Error::Pressure);
    }
    Ok(free - RESERVE)
}

fn combined(owner: u32, rss: u64, worker: &Task) -> Result<u64, Error> {
    if worker.ppid != owner {
        return Err(Error::Pressure);
    }
    // Shared pages may be counted in both processes. Keep that upper bound.
    let total = rss.checked_add(worker.resident).ok_or(Error::Budget)?;
    if total > 4 * GIB {
        return Err(Error::Budget);
    }
    Ok(total)
}

pub(in crate::device::metal) fn parent() -> Result<u32, Error> {
    // SAFETY: scalar query for the calling process, without pointer arguments.
    let pid = unsafe { getppid() };
    if pid <= 1 {
        return Err(Error::Pressure);
    }
    Ok(pid as u32)
}

pub(in crate::device::metal) struct Reading {
    rss: u64,
    available: u64,
}

impl Reading {
    pub(in crate::device::metal) fn bytes(self) -> (u64, u64) {
        (self.rss, self.available)
    }

    pub(in crate::device::metal) fn grant(
        self,
        stage: u32,
        elapsed: Duration,
        mut log: impl Write,
    ) -> Result<(), Error> {
        if elapsed >= TIMEOUT {
            return Err(Error::Timeout);
        }
        let elapsed_us = elapsed.as_micros();
        writeln!(
            log,
            "Metal supervisor grant={stage} rss={} available={} elapsed_us={elapsed_us}",
            self.rss, self.available
        )
        .map_err(|_| Error::Dispatch)
    }
}

pub(in crate::device::metal) fn sample(child: u32) -> Result<Reading, Error> {
    super::pressure()?;
    let total = u64::from_ne_bytes(read(c"hw.memsize")?);
    let level = u32::from_ne_bytes(read(c"kern.memorystatus_level")?);
    let available = available(total, level)?;
    let owner = task(std::process::id())?;
    let rss = combined(owner.pid, owner.resident, &task(child)?)?;
    Ok(Reading { rss, available })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    fn child() -> Task {
        Task {
            status: 2,
            pid: 321,
            ppid: 123,
            resident: 4096,
            ..Task::default()
        }
    }

    #[test]
    fn given_a_grant_when_recording_then_report_bytes_and_elapsed_microseconds() {
        let sample = Reading {
            available: available(16 * GIB, 76).unwrap(),
            rss: combined(123, 4096, &child()).unwrap(),
        };
        let mut log = Vec::new();
        sample
            .grant(10, Duration::from_micros(9_999_999), &mut log)
            .unwrap();
        assert_eq!(
            log,
            b"Metal supervisor grant=10 rss=8192 available=12616466432 elapsed_us=9999999\n"
        );
    }

    #[test]
    fn given_ten_seconds_when_authorizing_then_no_grant_is_recorded() {
        let sample = Reading {
            available: 11 * GIB,
            rss: 8192,
        };
        let mut log = Vec::new();
        assert_eq!(
            sample.grant(94, Duration::from_secs(10), &mut log),
            Err(Error::Timeout)
        );
        assert!(log.is_empty());
    }

    #[test]
    fn given_a_partial_or_stale_sample_when_read_then_no_rss_is_charged_as_zero() {
        assert_eq!(child().checked(SIZE - 1, 321), Err(Error::Pressure));
        assert_eq!(child().checked(SIZE, 322), Err(Error::Pressure));
        assert_eq!(
            Task {
                resident: 0,
                ..child()
            }
            .checked(SIZE, 321),
            Err(Error::Pressure)
        );
    }

    #[test]
    fn given_an_exiting_or_stopped_task_when_checked_then_no_permit_is_issued() {
        assert_eq!(
            Task {
                flags: 4,
                ..child()
            }
            .checked(SIZE, 321),
            Err(Error::Pressure)
        );
        assert_eq!(
            Task {
                status: 4,
                ..child()
            }
            .checked(SIZE, 321),
            Err(Error::Pressure)
        );
        assert_eq!(
            Task {
                status: 5,
                ..child()
            }
            .checked(SIZE, 321),
            Err(Error::Pressure)
        );
    }

    #[test]
    fn given_a_child_when_charged_then_only_the_supervisors_direct_child_counts() {
        assert_eq!(combined(123, 4096, &child()), Ok(8192));
        assert_eq!(combined(124, 4096, &child()), Err(Error::Pressure));
    }

    #[test]
    fn given_two_live_processes_when_charged_then_the_four_gib_limit_is_inclusive() {
        assert_eq!(combined(123, 4 * GIB - 4096, &child()), Ok(4 * GIB));
        assert_eq!(combined(123, 4 * GIB - 4095, &child()), Err(Error::Budget));
        assert_eq!(combined(123, u64::MAX, &child()), Err(Error::Budget));
    }

    #[test]
    fn given_free_percent_when_projected_then_rounding_and_headroom_are_reserved() {
        assert_eq!(available(16 * GIB, 66), Ok(16 * GIB * 65 / 100 - RESERVE));
        assert_eq!(available(16 * GIB, 65), Err(Error::Pressure));
        assert_eq!(
            available(2 * (10 * GIB + RESERVE), 51),
            Err(Error::Pressure)
        );
    }

    #[test]
    fn given_unknown_system_capacity_when_admitting_then_no_permit_is_issued() {
        assert_eq!(available(16 * GIB, 0), Err(Error::Pressure));
        assert_eq!(available(16 * GIB, 101), Err(Error::Pressure));
        assert_eq!(available(0, 75), Err(Error::Pressure));
        assert_eq!(available(u64::MAX, 90), Err(Error::Pressure));
    }

    #[test]
    fn given_a_child_waiting_on_a_pipe_when_sampled_then_darwin_reports_both_processes() {
        let mut worker = Command::new("/bin/cat")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let result = task(worker.id());
        worker.wait().unwrap();
        let owner = task(std::process::id()).unwrap();
        assert_eq!(result.unwrap().ppid, owner.pid);
        assert_eq!(owner.ppid, parent().unwrap());
    }
}
