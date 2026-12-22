//! The clock and the watchdog live outside the worker.

use super::{Sample, Sensor, Worker, assemble, micros};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

type Reply = Result<Sample, Sensor>;
type Request = (u64, Option<Worker>);

/// Serial sensor reader with one bounded outstanding request. A timeout
/// permanently closes this reader so no late reply can authorize a retry.
pub struct Sampler {
    epoch: Instant,
    last: Option<u64>,
    requests: SyncSender<Request>,
    responses: Receiver<Reply>,
    closed: bool,
}

impl Sampler {
    /// Start a dedicated thread without opening a driver context.
    ///
    /// # Errors
    ///
    /// Returns the thread creation error if the sensor cannot be isolated.
    pub fn start() -> std::io::Result<Self> {
        let (requests, inbox) = mpsc::sync_channel(1);
        let (outbox, responses) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("hc-sensors".into())
            .spawn(move || {
                for request in inbox {
                    if outbox.send(collect(request)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            epoch: Instant::now(),
            last: None,
            requests,
            responses,
            closed: false,
        })
    }

    /// Current monotonic microseconds since starting this sampler.
    #[must_use]
    pub fn now_us(&self) -> u64 {
        micros(self.epoch.elapsed()).unwrap_or(u64::MAX)
    }

    /// Read the current directory's filesystem, the supervisor, system RAM,
    /// GPU ordinal zero and the optional, isolated worker.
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

fn collect((at, worker): Request) -> Reply {
    let gpu = query(
        "/usr/bin/nvidia-smi",
        &[
            "--id=0",
            "--query-gpu=index,memory.total,memory.free",
            "--format=csv,noheader,nounits",
        ],
    )
    .ok_or(Sensor::Device)?;
    let disk = query("/usr/bin/df", &["-B1", "--output=avail", "--", "."]).ok_or(Sensor::Disk)?;
    assemble(
        at,
        &|file| std::fs::read_to_string(file).ok(),
        worker,
        &gpu,
        &disk,
    )
}

fn query(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return None,
            Ok(None) if start.elapsed() < Duration::from_millis(120) => {
                thread::sleep(Duration::from_millis(1))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut reply = String::new();
    child
        .stdout
        .take()?
        .take(4097)
        .read_to_string(&mut reply)
        .ok()?;
    (reply.len() <= 4096).then_some(reply)
}

#[cfg(test)]
#[path = "tests/deadline.rs"]
mod tests;
