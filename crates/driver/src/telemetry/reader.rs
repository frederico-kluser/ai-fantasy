//! The clock and the watchdog live outside the worker.

use super::{Sample, Sensor, Worker, assemble, micros, parse};
use crate::device::{self, Error, LocalId};
use std::cell::OnceCell;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

type Meter = OnceCell<Result<device::Meter, Error>>;
type Reply = Result<Sample, Sensor>;
type Request = (u64, Option<Worker>);

/// Serial sensor reader with one bounded outstanding request. A timeout
/// permanently closes this reader so no late reply can authorize a retry.
pub struct Sampler {
    epoch: Instant,
    last: Option<u64>,
    requests: SyncSender<Request>,
    responses: Receiver<Reply>,
    finished: Receiver<Result<(), Sensor>>,
    closed: bool,
}

impl Sampler {
    /// Start a dedicated thread without opening a driver context.
    ///
    /// # Errors
    ///
    /// Returns the thread creation error if the sensor cannot be isolated.
    pub fn start() -> std::io::Result<Self> {
        Self::create(None)
    }

    /// Bind every sample to the selected NVIDIA identity, regardless of order.
    ///
    /// # Errors
    ///
    /// Returns the thread creation error if the sensor cannot be isolated.
    pub fn start_for(id: LocalId) -> std::io::Result<Self> {
        Self::create(Some(id))
    }

    fn create(selected: Option<LocalId>) -> std::io::Result<Self> {
        let (requests, inbox) = mpsc::sync_channel(1);
        let (outbox, responses) = mpsc::sync_channel(1);
        let (signal, finished) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("hc-sensors".into())
            .spawn(move || {
                let meter = Meter::new();
                for request in inbox {
                    if outbox.send(collect(request, selected, &meter)).is_err() {
                        break;
                    }
                }
                let result = match meter.into_inner() {
                    Some(Ok(session)) => session.close().map_err(|_| Sensor::Device),
                    Some(Err(_)) => Err(Sensor::Device),
                    None => Ok(()),
                };
                let _ = signal.send(result);
            })?;
        Ok(Self {
            epoch: Instant::now(),
            last: None,
            requests,
            responses,
            finished,
            closed: false,
        })
    }

    /// Stop after the last sample. A successful inspection also requires
    /// acknowledgment of the sensor thread's NVML shutdown.
    ///
    /// # Errors
    ///
    /// Reject a failed release, disconnected reader or missing confirmation.
    pub fn close(self) -> Result<(), Sensor> {
        drop(self.requests);
        drop(self.responses);
        self.finished
            .recv_timeout(Duration::from_millis(175))
            .map_err(|_| Sensor::Deadline)?
    }

    /// Current monotonic microseconds since starting this sampler.
    #[must_use]
    pub fn now_us(&self) -> u64 {
        micros(self.epoch.elapsed()).unwrap_or(u64::MAX)
    }

    /// Read the current directory's filesystem, the supervisor, system RAM,
    /// selected GPU (ordinal zero for legacy idle diagnostics) and the optional, isolated worker.
    ///
    /// # Errors
    ///
    /// Any unavailable input fails the entire reading. A missed deadline or
    /// closed channel invalidates the reader.
    pub fn read(&mut self, worker: Option<Worker>) -> Reply {
        let now = self.now_us();
        let wait = budget(now, self.last);
        if self.closed || wait.is_zero() || self.requests.try_send((now, worker)).is_err() {
            self.closed = true;
            return Err(Sensor::Deadline);
        }
        self.last = Some(now);
        match self.responses.recv_timeout(wait) {
            Ok(reply) => reply,
            Err(_) => {
                self.closed = true;
                Err(Sensor::Deadline)
            }
        }
    }
}

// Keep 25 ms between the soft read deadline and the hard monitor window.
fn budget(now: u64, last: Option<u64>) -> Duration {
    let gap = now.saturating_sub(last.unwrap_or(now));
    Duration::from_micros(225_000_u64.saturating_sub(gap).min(175_000))
}

const NVIDIA: &str = "/usr/bin/nvidia-smi";
const FORMAT: &str = "--format=csv,noheader,nounits";

/// Resolve an optional explicit identifier before arming the worker.
///
/// # Errors
///
/// Reject unavailable inventory, duplicates, non-reference models and ambiguity.
pub fn select(requested: Option<LocalId>) -> Result<LocalId, Error> {
    let text = query(NVIDIA, &["--query-gpu=uuid,name", FORMAT])?;
    device::from_inventory(&text, requested)
}

/// Resolve the sole NVIDIA GPU matching the reviewed compute target.
/// The driver must confirm the same identity and limits inside the worker.
///
/// # Errors
///
/// Reject malformed inventories, incompatible cards and ambiguous selections.
pub fn select_local() -> Result<LocalId, Error> {
    let text = query(NVIDIA, &["--query-gpu=uuid,compute_cap", FORMAT])?;
    device::from_local_inventory(&text)
}

fn memory(selected: Option<LocalId>, meter: &Meter) -> Option<(u64, u64)> {
    if let Some(id) = selected {
        return meter
            .get_or_init(device::Meter::open)
            .as_ref()
            .ok()?
            .read(id)
            .ok();
    }
    let row = query(
        NVIDIA,
        &[
            "--id=0",
            "--query-gpu=index,memory.total,memory.free",
            FORMAT,
        ],
    )
    .ok()?;
    parse::device(&row)
}

fn collect((at, worker): Request, selected: Option<LocalId>, meter: &Meter) -> Reply {
    let gpu = memory(selected, meter);
    let disk =
        query("/usr/bin/df", &["-B1", "--output=avail", "--", "."]).map_err(|_| Sensor::Disk)?;
    assemble(
        at,
        &|file| std::fs::read_to_string(file).ok(),
        worker,
        gpu,
        &disk,
    )
}

fn command_error(code: Option<i32>) -> Error {
    match code {
        Some(4) => Error::Permission,
        Some(6) => Error::NoDevice,
        Some(9 | 12 | 13) => Error::Unavailable,
        _ => Error::Inventory,
    }
}

fn query(program: &str, args: &[&str]) -> Result<String, Error> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::PermissionDenied => Error::Permission,
            _ => Error::Unavailable,
        })?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(command_error(status.code())),
            Ok(None) if start.elapsed() < Duration::from_millis(120) => {
                thread::sleep(Duration::from_millis(1))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Inventory);
            }
        }
    }
    let mut reply = String::new();
    child
        .stdout
        .take()
        .ok_or(Error::Inventory)?
        .take(4097)
        .read_to_string(&mut reply)
        .map_err(|_| Error::Inventory)?;
    (reply.len() <= 4096)
        .then_some(reply)
        .ok_or(Error::Inventory)
}

#[cfg(test)]
#[path = "tests/deadline.rs"]
mod tests;
