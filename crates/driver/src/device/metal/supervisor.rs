//! The parent never loads a Metal library. It can stop only its own worker.
mod arenas;
mod capacity_trace;
mod pressure;
use super::{Error, counter::Frame, memory, pages, request, rules, runtime, village};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub(super) fn gate() -> Result<File, Error> {
    let path = std::env::temp_dir().join("hc-metal-v1.lock");
    // O_NONBLOCK | O_NOFOLLOW. Never truncate, unlink or follow an existing lock.
    let gate = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(0x0104)
        .open(path)
        .map_err(|_| Error::Budget)?;
    let info = gate.metadata().map_err(|_| Error::Budget)?;
    if !info.is_file() || info.nlink() != 1 || info.mode() & 0o077 != 0 {
        return Err(Error::Budget);
    }
    gate.try_lock().map_err(|_| Error::Budget)?;
    Ok(gate)
}

struct Watch {
    pid: u32,
    done: Mutex<bool>,
}

impl Watch {
    // Serialize the last live RSS sample with the grant that permits exit.
    fn sample(&self, final_grant: bool) -> Result<Option<runtime::monitor::Reading>, Error> {
        let mut done = self.done.lock().map_err(|_| Error::Dispatch)?;
        if *done {
            return runtime::pressure().map(|()| None);
        }
        let reading = runtime::monitor::sample(self.pid)?;
        *done = final_grant;
        Ok(Some(reading))
    }
}

fn monitor(child: &mut Child, watch: &Watch) -> Result<(), Error> {
    let start = Instant::now();
    let mut previous = start;
    loop {
        let status = child.try_wait().map_err(|_| Error::Dispatch)?;
        if previous.elapsed() > Duration::from_millis(250)
            || start.elapsed() >= runtime::monitor::TIMEOUT
        {
            return Err(Error::Timeout);
        }
        previous = Instant::now();
        if let Some(status) = status {
            runtime::pressure()?;
            return status.success().then_some(()).ok_or(Error::Dispatch);
        }
        watch.sample(false)?;
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn expect(pipe: &mut impl Read, tag: u32, pid: u32) -> Result<(), Error> {
    let mut pair = [[0; 4]; 2];
    pipe.read_exact(pair.as_flattened_mut())
        .map_err(|_| Error::Verification)?;
    if pair.map(u32::from_le_bytes) != [tag, pid] {
        return Err(Error::Verification);
    }
    Ok(())
}

fn priced_stages(bytes: &[u8]) -> Option<&'static [u32]> {
    // Grants 90..94 sample each phase before its live buffers are released.
    match u32::from_le_bytes(*bytes.first_chunk()?) {
        8 => Some(&[1, 2, 3, 90, 4, 6, 91, 7, 8, 10, 92, 93, 94, 5]),
        9 => Some(&[1, 2, 3, 90, 4, 6, 91, 7, 8, 9, 10, 92, 11, 93, 94, 5]),
        _ => None,
    }
}

pub(super) fn stages(bytes: &[u8]) -> &'static [u32] {
    if bytes.starts_with(&pages::JOB.to_le_bytes()) {
        &[1, 2, 3, pages::READBACK, 5]
    } else if bytes.starts_with(&village::FOUND.to_le_bytes())
        || bytes.starts_with(&village::ADVANCE.to_le_bytes())
    {
        &[1, 2, 3, village::READBACK, 5]
    } else if bytes.starts_with(&10u32.to_le_bytes()) {
        arenas::grants(runtime::arenas::with_transfers())
    } else if let Some(grants) = priced_stages(bytes) {
        grants
    } else if bytes.starts_with(&6u32.to_le_bytes()) {
        let words = bytes.as_chunks::<4>().0;
        let case = words
            .get(1)
            .copied()
            .map(u32::from_le_bytes)
            .unwrap_or_default();
        runtime::capacity::grants(case)
    } else if bytes.starts_with(&5u32.to_le_bytes()) {
        &runtime::publication::STAGES
    } else if bytes.starts_with(&2u32.to_le_bytes()) {
        // Grant 14 prepares the reverse index. Grants 3 and 4 run Step.
        // Grants 6..13 cover ring setup and seven individual copies.
        &[1, 2, 14, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 5]
    } else {
        &[1, 2, 3, 5]
    }
}

fn trace_village() -> bool {
    std::env::var_os("HC_METAL_VILLAGE_TRACE").as_deref() == Some(std::ffi::OsStr::new("1"))
}

fn measured(bytes: &[u8], trace_village: bool, trace_capacity: bool) -> bool {
    priced_stages(bytes).is_some()
        || (trace_village && stages(bytes).contains(&village::READBACK))
        || (trace_capacity && bytes.starts_with(&6u32.to_le_bytes()))
        || bytes
            .first_chunk()
            .is_some_and(|job| runtime::leases::enabled(u32::from_le_bytes(*job)))
}

fn transmit(
    mut tx: impl Write,
    mut rx: impl Read,
    watch: &Watch,
    bytes: &[u8],
    limit: usize,
) -> Result<Vec<u8>, Error> {
    let start = Instant::now();
    tx.write_all(bytes).map_err(|_| Error::Dispatch)?;
    let measured = measured(bytes, trace_village(), capacity_trace::enabled());
    let mut arena = bytes
        .starts_with(&10u32.to_le_bytes())
        .then(arenas::Summary::default);
    let mut early = None;
    for &stage in stages(bytes) {
        expect(&mut rx, stage, watch.pid)?;
        let reading = watch.sample(stage == 5)?.ok_or(Error::Dispatch)?;
        if let Some(summary) = &mut arena {
            summary.observe(stage, reading, start.elapsed())?;
        } else if measured {
            reading.grant(stage, start.elapsed(), std::io::stderr().lock())?;
        }
        let permit = [stage, std::process::id()].map(u32::to_le_bytes);
        tx.write_all(permit.as_flattened())
            .map_err(|_| Error::Dispatch)?;
        // Keep both processes sampled during transfers of up to 16 MiB.
        // Even a refusal completes the exit handshake before returning.
        match stage {
            village::READBACK => early = Some(village::receive(&mut rx, limit)),
            pages::READBACK => early = Some(receive(&mut rx, limit)),
            _ => {}
        }
    }
    drop(tx);
    finish(rx, early, limit)
}

fn receive(rx: &mut impl Read, limit: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = vec![0; limit];
    rx.read_exact(&mut bytes).map_err(|_| Error::Verification)?;
    Ok(bytes)
}

fn finish(
    mut rx: impl Read,
    early: Option<Result<Vec<u8>, Error>>,
    limit: usize,
) -> Result<Vec<u8>, Error> {
    let output = early.unwrap_or_else(|| receive(&mut rx, limit));
    if rx.read(&mut [0]).map_err(|_| Error::Dispatch)? != 0 {
        return Err(Error::Verification);
    }
    output
}

fn reconcile(status: Result<(), Error>, reply: Result<Vec<u8>, Error>) -> Result<Vec<u8>, Error> {
    // Denying a grant closes the pipe. The waiting worker then exits with
    // Dispatch, which must not hide the parent's failed memory check.
    match (status, reply) {
        (Err(Error::Dispatch), Err(Error::Pressure)) => Err(Error::Pressure),
        (status, reply) => status.and(reply),
    }
}

fn exchange(child: &mut Child, bytes: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    let tx = child.stdin.take().ok_or(Error::Dispatch)?;
    let rx = child.stdout.take().ok_or(Error::Dispatch)?;
    let watch = Watch {
        pid: child.id(),
        done: Mutex::new(false),
    };
    std::thread::scope(|scope| {
        let io = scope.spawn(|| transmit(tx, rx, &watch, bytes, limit));
        let status = monitor(child, &watch);
        if status.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let reply = io.join().unwrap_or(Err(Error::Dispatch));
        reconcile(status, reply)
    })
}

fn launch(worker: &Path, cmd: [u32; 3], data: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    if request(cmd)? != data.len() {
        return Err(Error::Input);
    }
    let _gate = gate()?;
    runtime::pressure()?;
    let mut bytes = cmd.map(u32::to_le_bytes).as_flattened().to_vec();
    bytes.extend_from_slice(data);
    let mut child = Command::new(worker)
        .arg("--metal-worker")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| Error::Unavailable)?;
    exchange(&mut child, &bytes, limit)
}

fn capacity(worker: &Path, width: u32) -> Result<(), Error> {
    let trace = capacity_trace::enabled();
    for case in runtime::capacity::CASES {
        let trial = runtime::capacity::Trial::new(case, width)?;
        let cmd = [6, case, width];
        let bytes = launch(worker, cmd, &[], trial.size())?;
        capacity_trace::report(trial, cmd, &bytes, trace, std::io::stderr())?;
    }
    Ok(())
}

/// Measure the five memory phases in a supervised local hc-guard process.
///
/// # Errors
/// Rejects invalid geometry or price before spawning, and any missing
/// authorization, incomplete worker check or unexpected output after launch.
pub fn measure(worker: &Path, rows: u32, width: u32, reader: bool) -> Result<(), Error> {
    let job = if reader { 9 } else { 8 };
    launch(worker, [job, rows, width], &[], 0).map(|_| ())
}

/// Measure three fixed pages and every warmed step in a trusted local hc-guard.
///
/// # Errors
/// Rejects invalid geometry, a missed authorization, unsafe pressure,
/// an incomplete run or any unexpected worker payload.
pub fn measure_arenas(worker: &Path, width: u32) -> Result<(), Error> {
    launch(worker, [10, 1, width], &[], 0).map(|_| ())
}

/// Verify dispatch, memory, publication, capacity and the zero counter vector.
///
/// # Errors
/// Rejects any failure, corrupt word or missing completion marker.
pub fn check(worker: &Path, block: u32) -> Result<(), Error> {
    launch(worker, [1, 1025, block], &[], 0)?;
    launch(worker, [2, memory::ROWS, block], &[], 0)?;
    pressure::check(worker, block)?;
    capacity(worker, block)?;
    let words = counters(worker, &[[0; 6]; 1025], block)?;
    let expected = [1713891541, 3781805453, 3159862348, 2600524760];
    if words.iter().any(|row| *row != expected) {
        return Err(Error::Verification);
    }
    Ok(())
}

/// Submit key and counter words to a trusted local hc-guard binary.
///
/// # Errors
/// Requires valid geometry and a complete reply with untouched guard and input bytes.
pub fn counters(worker: &Path, input: &[[u32; 6]], block: u32) -> Result<Vec<[u32; 4]>, Error> {
    let frame = Frame::new(input, block)?;
    let mut data = Vec::with_capacity(input.len() * 24);
    for word in input.as_flattened() {
        data.extend_from_slice(&word.to_le_bytes());
    }
    let result = launch(
        worker,
        [3, input.len() as u32, block],
        &data,
        frame.bytes.len(),
    )?;
    frame.read(&result)
}

/// Submit packed History rows to a trusted local hc-guard and return the
/// complete guarded frame in the shared device layout.
///
/// # Errors
/// Rejects any unsupported rule, invalid shape, worker failure or damaged row.
/// Each physical command uses a single library selected from the input
/// rules. Split before packing to preserve row ownership.
pub fn history(worker: &Path, count: u32, block: u32, input: &[u8]) -> Result<Vec<u8>, Error> {
    let batch = rules::check(count, block, input)?;
    let frame = launch(worker, [4, count, block], input, batch.size())?;
    rules::verify(batch, frame, input)
}

/// Submit one to 1,025 independent HCS1 pages through a trusted local hc-guard.
///
/// Program 1 selects the agenda. Each page holds up to 1,517 input words.
/// Successful rows and typed refusals retain input order. The worker and
/// parent check every page before releasing any result.
///
/// # Errors
/// Rejects unknown programs, invalid extents or widths, failed supervision
/// and any incomplete, damaged or mismatched reply.
pub fn society(
    worker: &Path,
    program: u32,
    input: &[Vec<u32>],
    block: u32,
) -> Result<Vec<Result<Vec<u32>, hermeneutic_schema::rule::Refusal>>, Error> {
    let frame = pages::Frame::new(program, input, block)?;
    let reply = launch(worker, frame.command, &frame.bytes, frame.bytes.len())?;
    frame.read(&reply)
}

/// Submit one cooperative group per village and return its entire guarded frame.
///
/// Use a trusted local hc-guard binary. Pack one to 64 founding plans or one
/// to 32 continuations in the little-endian layout of the selected mode.
/// Every returned row retains its input and the device's completion receipt.
///
/// # Errors
/// [Error::Input] denotes a malformed request or a complete refusal from
/// the device. A missing receipt or damaged transfer is [Error::Verification].
/// Worker failures also invalidate the entire batch.
pub fn villages(
    worker: &Path,
    mode: hermeneutic_schema::batch::Mode,
    input: &[u8],
    block: u32,
) -> Result<Vec<u8>, Error> {
    let cmd = super::village::command(mode, input.len(), block)?;
    let batch = super::village::batch(cmd)?;
    let frame = launch(worker, cmd, input, batch.size()).inspect_err(|e| {
        if trace_village() {
            eprintln!("Metal village mode={mode:?} parent={e:?}");
        }
    })?;
    rules::verify(batch, frame, input)
}

#[cfg(test)]
mod village_tests {
    use super::{Error, finish};

    #[test]
    fn given_a_village_when_tracing_then_only_opted_in_jobs_print_grants() {
        let job = 13u32.to_le_bytes();
        assert!(super::measured(&job, true, false));
        assert!(!super::measured(&job, false, false));
        assert!(!super::measured(&4u32.to_le_bytes(), true, false));
        assert!(super::measured(&8u32.to_le_bytes(), false, false));
    }

    #[test]
    fn given_a_village_refusal_when_closing_then_require_eof_after_the_last_grant() {
        let refusal = Some(Err(Error::Input));
        assert_eq!(finish(&[][..], refusal.clone(), 4), Err(Error::Input));
        assert_eq!(finish(&[1][..], refusal, 4), Err(Error::Verification));
    }
}

#[cfg(test)]
mod exchange_tests {
    use super::{Error::*, reconcile};

    #[test]
    fn given_a_denied_sample_when_the_worker_loses_its_pipe_then_preserve_pressure() {
        assert_eq!(reconcile(Err(Dispatch), Err(Pressure)), Err(Pressure));
    }

    #[test]
    fn given_a_supervisor_failure_when_joining_then_never_accept_a_reply() {
        assert_eq!(reconcile(Err(Timeout), Err(Pressure)), Err(Timeout));
        assert_eq!(reconcile(Err(Pressure), Ok(vec![1])), Err(Pressure));
        assert_eq!(reconcile(Err(Dispatch), Err(Verification)), Err(Dispatch));
    }

    #[test]
    fn given_a_clean_exit_when_joining_then_require_the_complete_reply() {
        assert_eq!(reconcile(Ok(()), Err(Pressure)), Err(Pressure));
        assert_eq!(reconcile(Ok(()), Ok(vec![1])), Ok(vec![1]));
    }
}
