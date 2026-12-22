//! The only signal target is an owned, unreaped Child.

use super::exercise::{Failure, Host, Observation, Timing};
use super::inspect::Probe;
use hermeneutic_driver::device::{Error, LocalId, Profile};
use hermeneutic_driver::telemetry::{Sampler, Worker};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;
use std::{env, thread};

pub(super) struct Linux {
    reader: Sampler,
    live: Option<Owned>,
    next: u64,
    inbox: Option<Receiver<Result<Profile, Error>>>,
}

impl Linux {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self::with(Sampler::start()?))
    }

    pub fn for_device(id: LocalId) -> std::io::Result<Self> {
        Ok(Self::with(Sampler::start_for(id)?))
    }

    pub fn finish(self) -> Result<(), Failure> {
        if self.live.is_some() {
            return Err(Failure::Stop);
        }
        self.reader.close().map_err(Failure::Sensor)
    }

    fn with(reader: Sampler) -> Self {
        Self {
            reader,
            live: None,
            next: 0,
            inbox: None,
        }
    }
}

impl Probe for Linux {
    fn request(&mut self, id: LocalId) -> Result<(), Error> {
        let owned = self.live.as_mut().ok_or(Error::Protocol)?;
        let output = owned.child.stdout.take().ok_or(Error::Protocol)?;
        let (sender, inbox) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("hc-reply".into())
            .spawn(move || {
                let _ = sender.send(Profile::receive(output));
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
            Ok(response) => Some(response),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Error::Protocol)),
        }
    }
}

impl Host for Linux {
    fn observe(&mut self) -> Observation {
        let delay = self.next.saturating_sub(self.reader.now_us());
        thread::sleep(Duration::from_micros(delay));
        self.next = self.reader.now_us().saturating_add(100_000);
        let worker = self.live.as_ref().map(|c| Worker::of(&c.child, c.attempt));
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
        self.live = Some(Owned::start(attempt).map_err(|_| Failure::Spawn)?);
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

struct Owned {
    child: Child,
    attempt: u64,
    reaped: bool,
}

impl Owned {
    fn start(attempt: u64) -> std::io::Result<Self> {
        let child = Command::new("/usr/bin/systemd-run")
            .args(["--user", "--quiet", "--scope", "--expand-environment=no"])
            .arg(format!("--unit={}", Worker::scope(attempt)))
            .arg(format!("--property=MemoryMax={}", Worker::LIMIT))
            .args(["--property=MemorySwapMax=0", "--"])
            .arg(env::current_exe()?)
            .arg("--idle-child")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self {
            child,
            attempt,
            reaped: false,
        })
    }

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
