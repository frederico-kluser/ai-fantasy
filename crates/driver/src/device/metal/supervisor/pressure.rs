//! Stream verified HCPR frames to the parent before granting the next command.
//! A bounded socket keeps observation independent of a blocked worker.
mod trace;
use super::{Error, gate, request, runtime};
use crate::device::metal::worker;
use hermeneutic_memory::pressure::{Case, EVENT_US, Report, STOP_US, Supervisor};
use runtime::publication;
use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};
use trace::Trace;

type Result<T> = std::result::Result<T, Error>;

struct Channel {
    socket: UnixStream,
    pid: u32,
    start: Instant,
    sampled: Instant,
    deadline: Instant,
    trace: Option<Trace>,
}

fn transport<T>(_: T) -> Error {
    Error::Dispatch
}

impl Channel {
    fn new(socket: UnixStream, pid: u32, trace: Option<Trace>) -> Self {
        let start = Instant::now();
        Self {
            socket,
            pid,
            start,
            sampled: start,
            deadline: start + Duration::from_secs(10),
            trace,
        }
    }

    fn now(&self) -> u64 {
        self.start.elapsed().as_micros() as u64
    }

    fn sample(&mut self) -> Result<()> {
        let reading = runtime::monitor::sample(self.pid)?;
        if self.sampled.elapsed() > Duration::from_millis(250) || Instant::now() >= self.deadline {
            return Err(Error::Timeout);
        }
        self.sampled = Instant::now();
        if let Some(trace) = &mut self.trace {
            trace.observe(reading.bytes(), self.sampled.duration_since(self.start));
        }
        Ok(())
    }

    fn receive(&mut self, mut bytes: &mut [u8]) -> Result<()> {
        while !bytes.is_empty() {
            self.sample()?;
            match self.socket.read(bytes) {
                Ok(0) => return Err(Error::Verification),
                Ok(n) => bytes = &mut bytes[n..],
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(_) => return Err(Error::Dispatch),
            }
        }
        self.sample()
    }

    fn expect(&mut self, stage: u32) -> Result<()> {
        let mut packet = [[0; 4]; 2];
        self.receive(packet.as_flattened_mut())?;
        if packet.map(u32::from_le_bytes) != [stage, self.pid] {
            return Err(Error::Verification);
        }
        Ok(())
    }

    fn reply(&mut self, tag: u32) -> Result<()> {
        let response = [tag, std::process::id()].map(u32::to_le_bytes);
        self.socket
            .write_all(response.as_flattened())
            .map_err(transport)
    }

    fn open(&mut self, cmd: [u32; 3]) -> Result<()> {
        self.socket
            .write_all(cmd.map(u32::to_le_bytes).as_flattened())
            .map_err(transport)?;
        for stage in [1, 2] {
            self.expect(stage)?;
            self.reply(stage)?;
        }
        Ok(())
    }
}

fn invalid<T>(_: T) -> Error {
    Error::Verification
}

struct Trial {
    link: Channel,
    state: Supervisor,
    frames: Vec<u8>,
    width: u32,
}

impl Trial {
    fn step(&mut self, event: u32, stage: u32) -> Result<bool> {
        self.link.expect(stage)?;
        if !self.state.grant(event, self.link.now()).map_err(invalid)? {
            self.link.reply(0)?;
            return Ok(false);
        }
        self.link.deadline = self.link.start + deadline(self.state.report());
        self.link.reply(stage)?;
        if self.state.report().case == Case::Frozen && event == 47 {
            self.link.expect(worker::HELD)?;
            self.state.freeze(self.link.now()).map_err(invalid)?;
            return Ok(false);
        }
        let i = (event - 1) as usize;
        let frame = &mut self.frames.as_chunks_mut::<256>().0[i];
        self.link.receive(frame)?;
        let (root, rev) = publication::checkpoint(self.width, i, frame)?;
        self.state
            .ack(event, root, rev, self.link.now())
            .map_err(invalid)?;
        self.link.deadline = self.link.start + Duration::from_secs(10);
        Ok(true)
    }

    fn run(&mut self, cmd: [u32; 3], child: &mut Child) -> Result<Report> {
        self.link.open(cmd)?;
        for (i, &stage) in publication::STAGES[2..publication::STAGES.len() - 1]
            .iter()
            .enumerate()
        {
            if !self.step(1 + i as u32, stage)? {
                return self.interrupt(child);
            }
        }
        self.link.expect(5)?;
        self.link.reply(5)?;
        self.close(child)?;
        self.state.finish(self.link.now(), false).map_err(invalid)
    }

    fn publish(&self, report: Report) -> Result<()> {
        report.verify().map_err(invalid)?;
        let width = self.width;
        eprintln!("Metal pressure width={width} {report}");
        if report.case == Case::Control {
            let series = publication::verify(width, &self.frames)?;
            eprintln!("Metal publication width={width}\n{series}");
        }
        if let Some(trace) = &self.link.trace {
            trace.write(width, report, &self.frames, std::io::stderr().lock())?;
        }
        Ok(())
    }

    fn interrupt(&mut self, child: &mut Child) -> Result<Report> {
        self.link.deadline = self.link.start + deadline(self.state.report());
        if self.state.report().case != Case::Frozen {
            self.close(child)?;
            return self.state.finish(self.link.now(), false).map_err(invalid);
        }
        // The fault marker must be followed by silence. No success packet,
        // no EOF, no second permit and no device reset.
        self.link.sample()?;
        match self.link.socket.read(&mut [0]) {
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            _ => return Err(Error::Verification),
        }
        self.link.sample()?;
        child.kill().map_err(transport)?;
        let status = wait(child, true, self.link.deadline)?;
        if status.signal() != Some(9) {
            return Err(Error::Dispatch);
        }
        eof(&mut self.link.socket)?;
        runtime::pressure()?;
        self.state.finish(self.link.now(), true).map_err(invalid)
    }

    fn close(&mut self, child: &mut Child) -> Result<()> {
        self.link
            .socket
            .shutdown(Shutdown::Write)
            .map_err(transport)?;
        let bound = Instant::now() + Duration::from_micros(STOP_US);
        if !wait(child, false, self.link.deadline.min(bound))?.success() {
            return Err(Error::Dispatch);
        }
        runtime::pressure()?;
        if self.state.report().case != Case::Control {
            super::expect(&mut self.link.socket, worker::STOPPED, self.link.pid)?;
        }
        eof(&mut self.link.socket)
    }
}

fn eof(reader: &mut impl Read) -> Result<()> {
    match reader.read(&mut [0]) {
        Ok(0) => Ok(()),
        _ => Err(Error::Verification),
    }
}

fn deadline(report: Report) -> Duration {
    let cutoff = match report.stop_us {
        Some(stop) => stop.saturating_add(STOP_US),
        None => report.grant_us.saturating_add(EVENT_US),
    };
    Duration::from_micros(cutoff).min(Duration::from_secs(10))
}

fn record_abort(state: &mut Supervisor, exit: Result<ExitStatus>, now: u64) {
    if let Ok(status) = exit {
        let _ = state.finish(now, status.signal() == Some(9));
    }
}

// Signal delivery alone does not prove termination. Bound observation even
// after SIGKILL and fail closed if the driver does not release the process.
fn wait(child: &mut Child, killed: bool, end: Instant) -> Result<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait().map_err(transport)? {
            return Ok(status);
        }
        if Instant::now() >= end {
            return Err(Error::Timeout);
        }
        // On a real pressure failure still reap our signalled process.
        if !killed {
            runtime::pressure()?;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn spawn(worker: &Path) -> Result<(Child, Channel)> {
    let (socket, peer) = UnixStream::pair().map_err(transport)?;
    let timeout = Some(Duration::from_millis(5));
    socket.set_read_timeout(timeout).map_err(transport)?;
    socket.set_write_timeout(timeout).map_err(transport)?;
    let trace = Trace::select(std::env::var_os("HC_METAL_PUBLICATION_TRACE").as_deref());
    let child = Command::new(worker)
        .arg("--metal-worker")
        .stdin(OwnedFd::from(peer.try_clone().map_err(transport)?))
        .stdout(OwnedFd::from(peer))
        .spawn()
        .map_err(|_| Error::Unavailable)?;
    let link = Channel::new(socket, child.id(), trace);
    Ok((child, link))
}

fn exercise(worker: &Path, width: u32, case: Case) -> Result<()> {
    let cmd = if case == Case::Frozen {
        [7, 47, width]
    } else {
        [5, 1, width]
    };
    request(cmd)?;
    let _guard = gate()?;
    runtime::pressure()?;
    let frames = vec![0; publication::BYTES];
    let (mut child, link) = spawn(worker)?;
    let mut trial = Trial {
        link,
        state: Supervisor::new(case),
        width,
        frames,
    };
    let report = trial.run(cmd, &mut child).inspect_err(|_| {
        let _ = trial.state.stop(trial.link.now());
        let _ = child.kill();
        let end = trial.link.start + deadline(trial.state.report());
        let exit = wait(&mut child, true, end);
        record_abort(&mut trial.state, exit, trial.link.now());
        eprintln!(
            "Metal aborted width={width} {} exit={exit:?}",
            trial.state.report()
        );
    })?;
    if trial.link.start.elapsed() > Duration::from_secs(10) {
        return Err(Error::Timeout);
    }
    trial.publish(report)
}

pub(super) fn check(worker: &Path, width: u32) -> Result<()> {
    for case in [Case::Vram, Case::Frozen, Case::Ram, Case::Control] {
        exercise(worker, width, case)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_late_valid_marker_when_stopping_then_allow_the_separate_exit_interval() {
        let mut state = Supervisor::new(Case::Frozen);
        let mut report = state.report();
        report.grant_us = 12;
        assert_eq!(deadline(report), Duration::from_micros(100_012));
        report.stop_us = Some(96_012);
        assert_eq!(deadline(report), Duration::from_micros(596_012));
        state.stop(1).unwrap();
        assert_eq!(deadline(state.report()), Duration::from_micros(500_001));
    }

    #[test]
    fn given_a_real_monitor_failure_when_sigkill_is_observed_then_record_a_failed_attempt() {
        let mut state = Supervisor::new(Case::Control);
        state.stop(100).unwrap();
        record_abort(&mut state, Ok(ExitStatus::from_raw(9)), 300);
        let report = state.report();
        assert_eq!((report.exit_us, report.killed), (Some(300), true));
        assert!(report.verify().is_err());
    }

    #[test]
    fn given_a_partial_ack_after_the_marker_when_reaped_then_reject_even_one_extra_byte() {
        assert_eq!(eof(&mut &[1_u8][..]), Err(Error::Verification));
        assert_eq!(eof(&mut &[][..]), Ok(()));
    }
}
