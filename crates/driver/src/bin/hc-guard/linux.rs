//! The only signal target is an owned, unreaped Child.

use super::exercise::{Failure, Host, Observation, Timing};
use super::inspect::{Loader, Probe};
use super::policy::Policy;
use hermeneutic_driver::cache::{WorkerCache, configure};
use hermeneutic_driver::device::probe::Job;
use hermeneutic_driver::device::{Error, LocalId, Profile};
use hermeneutic_driver::device::{
    image::Image,
    link::{Fault, Receipt, Stage},
};
use hermeneutic_driver::telemetry::{Sampler, Worker};
use std::io::{Read, Write};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use std::{env, thread};

#[derive(Clone, Copy)]
enum Grant {
    Idle,
    Requested(u64),
    Sent,
}

struct Handoff {
    sender: Option<mpsc::SyncSender<ChildStdout>>,
    pipe: Receiver<ChildStdout>,
}

pub(super) struct Linux {
    publication: Option<Handoff>,
    policy: Policy,
    reader: Sampler,
    live: Option<Owned>,
    next: u64,
    wake: Option<Receiver<()>>,
    inbox: Option<Receiver<Result<Profile, Error>>>,
    image: Option<Image>,
    pub(super) cache: Option<WorkerCache>,
    pub(super) job: Job,
    payload: Vec<u8>,
    requests: Option<Receiver<Instant>>,
    grant: Grant,
    sent: usize,
    result: Option<Receiver<Result<Receipt, Fault>>>,
}

impl Linux {
    // A simulation response only advances the next sampling time. The
    // supervisor must still validate a new reading before acting on it.
    fn answered<T>(&mut self, value: T) -> Option<T> {
        if matches!(self.job, Job::Batch(_)) {
            self.next = 0;
        }
        Some(value)
    }

    // A one-slot notification may shorten sleep. It cannot carry a
    // receipt, grant a reservation or delay the next required reading.
    fn wait_for_sample(&self, delay: Duration) {
        if matches!(self.job, Job::Batch(_))
            && let Some(wake) = &self.wake
        {
            let _ = wake.recv_timeout(delay);
        } else {
            thread::sleep(delay);
        }
    }

    fn requested(&mut self, limit: u64) -> Option<Instant> {
        let requests = self.requests.as_ref()?;
        if !matches!(self.job, Job::Batch(_)) {
            return requests.try_recv().ok();
        }
        let delay = self.next.saturating_sub(self.reader.now_us()).min(limit);
        let arrival = requests.recv_timeout(Duration::from_micros(delay)).ok()?;
        self.next = 0;
        Some(arrival)
    }

    // The pipe reader stamps the arrival. A sensor reading in progress at
    // that moment is waiting time and must not be charged to the load.
    fn demand(&mut self, limit: u64) -> Option<u64> {
        if let Grant::Requested(at) = self.grant {
            return Some(at);
        }
        if self.sent >= self.job.permits() {
            return None;
        }
        let age = self.requested(limit)?.elapsed();
        let at = arrival(self.reader.now_us(), age);
        self.grant = Grant::Requested(at);
        Some(at)
    }

    pub fn new() -> std::io::Result<Self> {
        Ok(Self::with(Sampler::start()?, Policy::Reference))
    }

    pub fn for_device(id: LocalId) -> std::io::Result<Self> {
        Self::for_policy(id, Policy::Reference)
    }

    pub(super) fn for_policy(id: LocalId, policy: Policy) -> std::io::Result<Self> {
        Ok(Self::with(Sampler::start_for(id)?, policy))
    }

    pub fn arm(&mut self, image: Image) {
        self.image = Some(image);
    }
    pub fn supply(&mut self, job: Job, input: Vec<u8>) {
        self.job = job;
        self.payload = input;
    }

    pub fn finish(self) -> Result<(), Failure> {
        if self.live.is_some() {
            return Err(Failure::Stop);
        }
        self.reader.close().map_err(Failure::Sensor)
    }

    fn with(reader: Sampler, policy: Policy) -> Self {
        Self {
            policy,
            reader,
            publication: None,
            live: None,
            next: 0,
            wake: None,
            inbox: None,
            result: None,
            image: None,
            cache: None,
            job: Job::Load,
            payload: Vec::new(),
            requests: None,
            grant: Grant::Idle,
            sent: 0,
        }
    }
}

fn arrival(now: u64, age: Duration) -> u64 {
    now.saturating_sub(u64::try_from(age.as_micros()).unwrap_or(now))
}

fn protocol() -> Fault {
    Fault {
        step: Stage::Protocol,
        code: -1,
        cleanup: [0; 3],
        progress: Default::default(),
    }
}

fn receive(
    mut pipe: impl Read,
    request: mpsc::SyncSender<Instant>,
    image: Image,
    job: Job,
) -> Result<Receipt, Fault> {
    let mut data = [0];
    pipe.read_exact(&mut data).map_err(|_| protocol())?;
    for _ in 0..job.permits() {
        if &data != b"P" {
            break;
        }
        request.send(Instant::now()).map_err(|_| protocol())?;
        pipe.read_exact(&mut data).map_err(|_| protocol())?;
    }
    if &data != b"R" {
        return Err(protocol());
    }
    let mut digest = [0; 64];
    pipe.read_exact(&mut digest).map_err(|_| protocol())?;
    let actual = Job::receive(&mut pipe).map_err(|_| protocol())?;
    if image.digest().as_bytes() != digest || actual != job {
        return Err(protocol());
    }
    Receipt::receive(job, pipe)
}

impl Probe for Linux {
    fn request(&mut self, id: LocalId) -> Result<(), Error> {
        let owned = self.live.as_mut().ok_or(Error::Protocol)?;
        let mut output = owned.child.stdout.take().ok_or(Error::Protocol)?;
        let handoff = self.publication.as_mut().and_then(|h| h.sender.take());
        let policy = self.policy;
        let armed = self.image;
        let job = self.job;
        let (notify, wake) = mpsc::sync_channel(1);
        self.wake = Some(wake);
        let (request, requests) = mpsc::sync_channel(1);
        self.requests = Some(requests);
        let (reply, result) = mpsc::sync_channel(1);
        self.result = Some(result);
        let (sender, inbox) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("hc-reply".into())
            .spawn(move || {
                let profile = policy.receive(&mut output);
                if let Some(handoff) = handoff {
                    let _ = handoff.send(output);
                    let _ = sender.send(profile);
                    return;
                }
                let _ = sender.send(profile);
                let _ = notify.try_send(());
                if let Some(image) = armed {
                    let _ = reply.send(receive(output, request, image, job));
                    let _ = notify.try_send(());
                }
            })
            .map_err(|_| Error::Protocol)?;
        self.inbox = Some(inbox);
        let pipe = owned.child.stdin.as_mut().ok_or(Error::Protocol)?;
        pipe.write_all(&owned.attempt.to_le_bytes())
            .map_err(|_| Error::Protocol)?;
        id.send(pipe)
    }

    fn reply(&mut self) -> Option<Result<Profile, Error>> {
        let Some(inbox) = &self.inbox else {
            return Some(Err(Error::Protocol));
        };
        match inbox.try_recv() {
            Ok(response) => self.answered(response),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Error::Protocol)),
        }
    }
}

impl Loader for Linux {
    fn permits(&self) -> usize {
        self.job.permits()
    }
    fn step(&self, index: usize) -> &'static str {
        self.job.step(index)
    }
    fn now_us(&self) -> u64 {
        self.reader.now_us()
    }
    fn activate(&mut self) -> Result<(), Error> {
        let image = self.image.ok_or(Error::Protocol)?;
        let owned = self.live.as_mut().ok_or(Error::Protocol)?;
        let pipe = owned.child.stdin.as_mut().ok_or(Error::Protocol)?;
        pipe.write_all(image.digest().as_bytes())
            .map_err(|_| Error::Protocol)?;
        self.job.send(&mut *pipe).map_err(|_| Error::Protocol)?;
        send_payload(pipe, std::mem::take(&mut self.payload))
    }

    fn pending(&mut self) -> Option<u64> {
        self.demand(100_000)
    }

    fn arrived(&mut self) -> bool {
        self.demand(0).is_some()
    }

    fn permit(&mut self) -> Result<(), Error> {
        if !matches!(self.grant, Grant::Requested(_)) || self.sent >= self.job.permits() {
            return Err(Error::Protocol);
        }
        let child = &mut self.live.as_mut().ok_or(Error::Protocol)?.child;
        let pipe = child.stdin.as_mut().ok_or(Error::Protocol)?;
        pipe.write_all(b"Y").map_err(|_| Error::Protocol)?;
        self.sent += 1;
        self.grant = Grant::Sent;
        Ok(())
    }

    fn loaded(&mut self) -> Option<Result<Receipt, Fault>> {
        let invalid = Some(Err(protocol()));
        let Some(channel) = &self.result else {
            return invalid;
        };
        match channel.try_recv() {
            Ok(Ok(_)) if self.sent != self.job.permits() => invalid,
            Ok(Err(f))
                if f.step == Stage::InjectedCapacity
                    && self.sent != 1 + f.progress.program.launches as usize =>
            {
                invalid
            }
            Ok(result) => self.answered(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => invalid,
        }
    }
}

// Large batches may exceed a pipe's capacity. Never block the sampler
// on the worker. A failed write closes this duplicate, the worker rejects
// a short read or the independent deadline cancels the attempt.
fn send_payload(pipe: &std::process::ChildStdin, payload: Vec<u8>) -> Result<(), Error> {
    use std::os::fd::AsFd;
    if payload.is_empty() {
        return Ok(());
    }
    let fd = pipe
        .as_fd()
        .try_clone_to_owned()
        .map_err(|_| Error::Protocol)?;
    thread::Builder::new()
        .name("hc-input".into())
        .spawn(move || {
            let _ = std::fs::File::from(fd).write_all(&payload);
        })
        .map_err(|_| Error::Protocol)?;
    Ok(())
}

impl Host for Linux {
    fn observe(&mut self) -> Observation {
        let delay = self.next.saturating_sub(self.reader.now_us());
        self.wait_for_sample(Duration::from_micros(delay));
        self.next = self.reader.now_us().saturating_add(100_000);
        let worker = self.live.as_ref().map(|c| {
            let worker = Worker::of(&c.child, c.attempt);
            if self.image.is_some() {
                worker.for_context()
            } else {
                worker
            }
        });
        let sample = self.reader.read(worker);
        Observation {
            now: self.reader.now_us(),
            sample,
        }
    }

    fn spawn(&mut self, attempt: u64) -> Result<(), Failure> {
        if self.live.is_some() {
            return Err(Failure::Spawn);
        }
        let child = self.command(attempt)?.spawn().map_err(|_| Failure::Spawn)?;
        self.live = Some(Owned {
            child,
            attempt,
            reaped: false,
        });
        Ok(())
    }

    fn stop(&mut self, attempt: u64, critical: bool) -> Result<Timing, Failure> {
        if self
            .live
            .as_ref()
            .is_none_or(|current| current.attempt != attempt)
        {
            return Err(Failure::Stop);
        }
        let mut owned = self.live.take().ok_or(Failure::Stop)?;
        owned.signal(critical)?;
        let signaled = self.reader.now_us();
        // Leave time for forced cleanup within the current sample window.
        owned.reap(&self.reader, self.next.saturating_add(125_000), critical)?;
        Ok(Timing {
            signaled,
            reaped: self.reader.now_us(),
        })
    }
}

#[path = "linux_pressure.rs"]
mod pressure;

struct Owned {
    child: Child,
    attempt: u64,
    reaped: bool,
}

impl Linux {
    fn command(&self, attempt: u64) -> Result<Command, Failure> {
        let context = self.image.is_some();
        let switch = self
            .policy
            .worker(self.job, context)
            .map_err(|_| Failure::Spawn)?;
        let limit = if context {
            Worker::CONTEXT_LIMIT
        } else {
            Worker::LIMIT
        };
        let mut cmd = Command::new("/usr/bin/systemd-run");
        configure(&mut cmd, self.cache.as_ref());
        cmd.args(["--user", "--quiet", "--scope", "--expand-environment=no"])
            .arg(format!("--unit={}", Worker::scope(attempt)))
            .arg(format!("--property=MemoryMax={limit}"))
            .args(["--property=MemorySwapMax=0", "--"])
            .arg(env::current_exe().map_err(|_| Failure::Spawn)?)
            .arg(if self.publication.is_some() {
                super::pressure::CHILD
            } else {
                switch
            })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        Ok(cmd)
    }
}

impl Owned {
    fn signal(&mut self, critical: bool) -> Result<(), Failure> {
        if critical {
            return self.child.kill().map_err(|_| Failure::Stop);
        }
        drop(self.child.stdin.take());
        Ok(())
    }

    fn reap(&mut self, reader: &Sampler, deadline: u64, critical: bool) -> Result<(), Failure> {
        loop {
            if let Some(status) = self.child.try_wait().map_err(|_| Failure::Stop)? {
                self.reaped = true;
                if status.success() == critical {
                    return Err(Failure::Unexpected);
                }
                return Ok(());
            }
            if reader.now_us() >= deadline {
                return Err(Failure::Late);
            }
            thread::sleep(Duration::from_millis(1));
        }
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        if self.reaped {
            return;
        }
        let _ = self.child.kill();
        // Never wait indefinitely for a failing driver or an unresponsive child.
        for _ in 0..20 {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
    }
}

#[cfg(test)]
#[path = "tests/owned.rs"]
mod ownership;
