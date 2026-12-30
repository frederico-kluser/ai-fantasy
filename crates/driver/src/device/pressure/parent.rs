//! Only a worker owned by this caller can be terminated. Blocking pipe reads
//! stay on a dedicated thread so that even a partial message has a deadline.
use super::{
    Case, Error, Job, Receipt, Report, Supervisor, acknowledge, publication,
    wire::{self, Packet},
};
use hermeneutic_memory::pressure::{EVENT_US, STOP_US};
use std::{
    io::{Read, Write},
    os::unix::process::ExitStatusExt,
    process::{Child, ChildStdout, ExitStatus},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

/// The last independently verified recovery point survives a broken pipe,
/// a missed deadline, or a failure to observe worker exit.
#[derive(Debug)]
pub struct Failure {
    /// Parent state, including the observed exit if it was available.
    pub report: Report,
    /// First failure of the controlled attempt.
    pub cause: Cause,
}

/// A failed attempt does not count as a successful injected interruption.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    /// The real sensor or resource gate blocked admission.
    Monitor,
    /// Invalid or truncated worker traffic.
    Protocol,
    /// No timely response from the worker.
    Timeout,
    /// The worker did not exit as requested.
    Exit,
}

fn invalid<T>(_: T) -> Cause {
    Cause::Protocol
}

const PERIOD_US: u64 = 75_000;
const START_US: u64 = 3_000_000;
const RUN_US: u64 = 15_000_000;
type Channel = Receiver<Result<Packet, Error>>;
type ResultPair = (Report, Option<Receipt>);

fn stream(input: &mut impl Read, job: Job, tx: mpsc::SyncSender<Result<Packet, Error>>) {
    loop {
        let packet = Packet::read(job, input);
        let terminal = matches!(packet, Ok(Packet::Done(..) | Packet::Frozen));
        let failed = packet.is_err();
        if tx.send(packet).is_err() || failed {
            return;
        }
        if terminal {
            // No framing after the terminal signal. Even a single trailing
            // byte must invalidate the trial, including bytes in transit.
            let tail = match input.read(&mut [0; 1]) {
                Ok(0) => Ok(Packet::Eof),
                _ => Err(Error::Protocol),
            };
            let _ = tx.send(tail);
            return;
        }
    }
}

fn reader(mut pipe: ChildStdout, job: Job) -> Result<Channel, Cause> {
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("hc-pressure".into())
        .spawn(move || stream(&mut pipe, job, tx))
        .map_err(invalid)?;
    Ok(rx)
}

struct Trial<S, N> {
    state: Supervisor,
    sample: S,
    clock: N,
    sampled: u64,
    deadline: u64,
}

impl<S: FnMut() -> bool, N: Fn() -> u64> Trial<S, N> {
    fn new(case: Case, sample: S, clock: N) -> Self {
        Self {
            state: Supervisor::new(case),
            sample,
            clock,
            sampled: 0,
            deadline: START_US,
        }
    }

    fn now(&self) -> u64 {
        (self.clock)()
    }

    fn limit(&mut self, duration: u64) {
        self.deadline = RUN_US.min(self.now().saturating_add(duration));
    }

    fn monitor(&mut self) -> Result<(), Cause> {
        if !(self.sample)() {
            return Err(Cause::Monitor);
        }
        let now = self.now();
        if now > self.deadline || now.saturating_sub(self.sampled) > 250_000 {
            return Err(Cause::Timeout);
        }
        self.sampled = now;
        Ok(())
    }

    fn receive(&mut self, channel: &Channel) -> Result<Packet, Cause> {
        loop {
            let now = self.now();
            let remaining = self.deadline.checked_sub(now).ok_or(Cause::Timeout)?;
            let report = self.state.report();
            let sample = if report.sent > report.confirmed {
                remaining
            } else {
                self.sampled.saturating_add(PERIOD_US).saturating_sub(now)
            };
            let wait = Duration::from_micros(sample.min(remaining));
            match channel.recv_timeout(wait) {
                Ok(Ok(packet)) if self.now() <= self.deadline => return Ok(packet),
                Err(RecvTimeoutError::Timeout) if self.now() < self.deadline => self.monitor()?,
                Err(RecvTimeoutError::Timeout) | Ok(Ok(_)) => return Err(Cause::Timeout),
                _ => return Err(Cause::Protocol),
            }
        }
    }

    fn command(
        &mut self,
        channel: &Channel,
        input: &mut impl Write,
        job: Job,
        event: u32,
    ) -> Result<bool, Cause> {
        if !matches!(self.receive(channel)?, Packet::Grant(n) if n == event) {
            return Err(Cause::Protocol);
        }
        self.monitor()?;
        let grant = self.state.grant(event, self.now()).map_err(invalid)?;
        let answer = if grant { b'Y' } else { b'N' };
        input.write_all(&[answer, event as u8]).map_err(invalid)?;
        if !grant {
            return Ok(false);
        }
        self.limit(EVENT_US);
        match self.receive(channel)? {
            Packet::Ack(n, bytes) if n == event => {
                let now = self.now();
                acknowledge(&mut self.state, job.block(), n, &bytes, now).map_err(invalid)?;
                self.limit(STOP_US);
                Ok(true)
            }
            Packet::Frozen => {
                self.state.freeze(self.now()).map_err(invalid)?;
                // The held event met its own deadline. Reaping has a
                // separate bound, starting at the original stop request.
                self.limit(STOP_US);
                // A live, silent pipe distinguishes the controlled stall
                // from an extra ACK, driver error or early process exit.
                match channel.recv_timeout(Duration::from_millis(2)) {
                    Err(RecvTimeoutError::Timeout) => Ok(false),
                    _ => Err(Cause::Protocol),
                }
            }
            _ => Err(Cause::Protocol),
        }
    }

    fn run(
        &mut self,
        child: &mut Child,
        digest: &[u8; 64],
        block: u32,
    ) -> Result<ResultPair, Cause> {
        let job = publication(block).map_err(invalid)?;
        let mut input = child.stdin.take().ok_or(Cause::Protocol)?;
        let channel = reader(child.stdout.take().ok_or(Cause::Protocol)?, job)?;
        self.monitor()?;
        let case = self.state.report().case;
        wire::send(&mut input, digest, job, case).map_err(invalid)?;
        if !matches!(self.receive(&channel)?, Packet::Reserve) {
            return Err(Cause::Protocol);
        }
        self.monitor()?;
        input.write_all(&[b'Y', 0]).map_err(invalid)?;
        for event in 1..=64 {
            if !self.command(&channel, &mut input, job, event)? {
                break;
            }
        }
        self.close(child, &channel, job, &mut input)
    }

    fn close(
        &mut self,
        child: &mut Child,
        channel: &Channel,
        job: Job,
        input: &mut impl Write,
    ) -> Result<ResultPair, Cause> {
        let killed = self.state.report().case == Case::Frozen;
        let receipt = if killed {
            child.kill().map_err(|_| Cause::Exit)?;
            None
        } else {
            let receipt = self.done(channel, job)?;
            self.monitor()?;
            input
                .write_all(&[b'Q', self.state.report().confirmed as u8])
                .map_err(invalid)?;
            receipt
        };
        self.reap(child, killed)?;
        let exit = self.now();
        if !matches!(
            channel.recv_timeout(Duration::from_micros(PERIOD_US)),
            Ok(Ok(Packet::Eof))
        ) {
            return Err(Cause::Protocol);
        }
        let report = self.state.finish(exit, killed).map_err(invalid)?;
        Ok((report, receipt))
    }

    fn done(&mut self, channel: &Channel, job: Job) -> Result<Option<Receipt>, Cause> {
        self.limit(STOP_US);
        if let Some(stop) = self.state.report().stop_us {
            self.deadline = self.deadline.min(stop.saturating_add(STOP_US));
        }
        let Packet::Done(count, proof) = self.receive(channel)? else {
            return Err(Cause::Protocol);
        };
        let report = self.state.report();
        if count != report.confirmed || proof.is_some() != (report.case == Case::Control) {
            return Err(Cause::Protocol);
        }
        if let Some(r) = &proof {
            job.verify(&r.bytes, &r.progress).map_err(invalid)?;
        }
        Ok(proof)
    }

    fn reap(&mut self, child: &mut Child, killed: bool) -> Result<(), Cause> {
        let stop = self.state.report().stop_us.unwrap_or_else(|| self.now());
        let end = stop.saturating_add(STOP_US);
        while self.now() <= end {
            if let Some(status) = child.try_wait().map_err(|_| Cause::Exit)? {
                return check_exit(status, killed);
            }
            if self.now().saturating_sub(self.sampled) >= PERIOD_US {
                self.monitor()?;
            }
            thread::sleep(Duration::from_millis(1));
        }
        Err(Cause::Timeout)
    }

    fn abort(&mut self, child: &mut Child, cause: Cause) -> Failure {
        let _ = self.state.stop(self.now());
        if self.state.report().exit_us.is_none() {
            let killed = child.kill().is_ok();
            let end = self
                .state
                .report()
                .stop_us
                .unwrap_or(0)
                .saturating_add(STOP_US);
            while self.now() <= end {
                if let Ok(Some(status)) = child.try_wait() {
                    let _ = self
                        .state
                        .finish(self.now(), killed && status.signal() == Some(9));
                    break;
                }
                thread::sleep(Duration::from_millis(1));
            }
        }
        Failure {
            report: self.state.report(),
            cause,
        }
    }
}

fn check_exit(status: ExitStatus, killed: bool) -> Result<(), Cause> {
    match (killed, status.success(), status.signal()) {
        (true, false, Some(9)) | (false, true, None) => Ok(()),
        _ => Err(Cause::Exit),
    }
}

/// Supervise one child that is ready to enter [super::serve]. The caller
/// retains process ownership. The sensor callback must be independently
/// bounded and may never authorize a missing or unsafe physical reading.
///
/// # Errors
/// Reject any monitor, timing, transport, publication or termination error.
pub fn watch(
    child: &mut Child,
    digest: &[u8; 64],
    block: u32,
    case: Case,
    sample: impl FnMut() -> bool,
) -> Result<Report, Failure> {
    watch_with_receipt(child, digest, block, case, sample).map(|(report, _)| report)
}

/// As [watch], retaining the full HCPR transcript for a complete control.
/// An interrupted trial cannot carry a positive receipt.
///
/// # Errors
/// Return the last observed recovery point on failure.
pub fn watch_with_receipt(
    child: &mut Child,
    digest: &[u8; 64],
    block: u32,
    case: Case,
    sample: impl FnMut() -> bool,
) -> Result<ResultPair, Failure> {
    let start = Instant::now();
    let mut trial = Trial::new(case, sample, || start.elapsed().as_micros() as u64);
    trial
        .run(child, digest, block)
        .map_err(|cause| trial.abort(child, cause))
}

#[cfg(test)]
mod tests;
