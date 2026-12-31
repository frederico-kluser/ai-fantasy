//! Metal shared storage uses a distinct pair of buffers for each lane.
//! This is a device copy, not a claim about CUDA page-locking on macOS.
use super::{Error, ffi, wait};
use crate::device::{
    metal::worker,
    probe::dispatch::{Pinned, transfers},
};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Upload,
    Download(usize),
}

#[derive(Default)]
pub(super) struct Flights {
    live: [Option<Action>; 3],
    initialized: [bool; 3],
    readable: [bool; 3],
}

impl Flights {
    pub(super) fn start(&mut self, slot: usize, action: Action) -> Result<(), Error> {
        if !matches!(self.live.get(slot), Some(None)) {
            return Err(Error::Dispatch);
        }
        let denied = match action {
            Action::Upload => self.live.contains(&Some(Action::Download(slot))),
            Action::Download(source) => {
                self.initialized.get(source) != Some(&true)
                    || self.live[source] == Some(Action::Upload)
            }
        };
        if denied {
            return Err(Error::Dispatch);
        }
        self.live[slot] = Some(action);
        self.readable[slot] = false;
        Ok(())
    }

    pub(super) fn finish(&mut self, slot: usize) -> Result<(), Error> {
        let op = self
            .live
            .get_mut(slot)
            .and_then(Option::take)
            .ok_or(Error::Dispatch)?;
        match op {
            Action::Upload => self.initialized[slot] = true,
            Action::Download(_) => self.readable[slot] = true,
        }
        Ok(())
    }

    pub(super) fn read(&self, slot: usize) -> Result<(), Error> {
        (self.readable.get(slot) == Some(&true))
            .then_some(())
            .ok_or(Error::Dispatch)
    }
}

struct Copies<'a> {
    device: &'a ffi::Device,
    host: [ffi::Buffer; 3],
    card: [ffi::Buffer; 3],
    commands: [Option<(ffi::Command, Instant)>; 3],
    flights: Flights,
    stage: u32,
    fault: Option<Error>,
}

impl Copies<'_> {
    fn issue(&mut self, slot: usize, command: ffi::Command) -> Result<(), Error> {
        self.stage += 1;
        worker::permit(self.stage)?;
        self.device.check(0)?;
        let start = Instant::now();
        command.commit();
        self.commands[slot] = Some((command, start));
        Ok(())
    }

    fn send(&mut self, slot: usize, bytes: &[u8; 16]) -> Result<(), Error> {
        self.flights.start(slot, Action::Upload)?;
        // SAFETY: the slot is idle. No GPU command can access its shared
        // host buffer until this exclusive borrow ends.
        let host = unsafe { self.host[slot].contents()? };
        host[..16].copy_from_slice(bytes);
        let cmd = self.device.copy(&self.host[slot], &self.card[slot])?;
        self.issue(slot, cmd)
    }

    fn fetch(&mut self, slot: usize, source: usize) -> Result<(), Error> {
        self.flights.start(slot, Action::Download(source))?;
        // SAFETY: no flight retains this host destination. Destroy any
        // earlier upload so an omitted copy cannot pass on stale bytes.
        let host = unsafe { self.host[slot].contents()? };
        host[..16].fill(0xa5);
        let cmd = self.device.copy(&self.card[source], &self.host[slot])?;
        self.issue(slot, cmd)
    }

    fn sync(&mut self, slot: usize) -> Result<(), Error> {
        let (cmd, start) = self
            .commands
            .get_mut(slot)
            .and_then(Option::take)
            .ok_or(Error::Dispatch)?;
        wait(&cmd, start)?;
        self.flights.finish(slot)
    }

    fn sample(&self, main: &ffi::Buffer, phase: &str) -> Result<(), Error> {
        let [h0, h1, h2] = &self.host;
        let [d0, d1, d2] = &self.card;
        super::leases::sample(self.device, phase, main, &[h0, h1, h2, d0, d1, d2])
    }

    fn record(&mut self, error: Error) -> i32 {
        self.fault = Some(error);
        -1
    }
}

impl Pinned for Copies<'_> {
    fn upload(&mut self, slot: usize, bytes: &[u8; 16]) -> Result<(), i32> {
        self.send(slot, bytes).map_err(|e| self.record(e))
    }

    fn download(&mut self, slot: usize, source: usize) -> Result<(), i32> {
        self.fetch(slot, source).map_err(|e| self.record(e))
    }

    fn wait(&mut self, slot: usize) -> Result<(), i32> {
        self.sync(slot).map_err(|e| self.record(e))
    }

    fn read(&self, slot: usize) -> Result<[u8; 16], i32> {
        self.flights.read(slot).map_err(|_| -1)?;
        // SAFETY: this slot's download finished. No other slot uses its
        // host allocation, and the only CPU access is this read.
        unsafe { self.host[slot].sample() }.map_err(|_| -1)
    }
}

fn reserve(device: &ffi::Device) -> Result<Copies<'_>, Error> {
    worker::permit(6)?;
    // Charge one full 16 KiB Apple page per buffer before the first one.
    device.check(6 * 16_384)?;
    let block = || device.buffer(&[0; 4096]);
    Ok(Copies {
        device,
        host: [block()?, block()?, block()?],
        card: [block()?, block()?, block()?],
        commands: [None, None, None],
        flights: Flights::default(),
        stage: 6,
        fault: None,
    })
}

pub(super) fn exercise(
    device: &ffi::Device,
    pair: &[[u8; 16]; 2],
    main: &ffi::Buffer,
) -> Result<(), Error> {
    let mut copies = reserve(device)?;
    copies.sample(main, "copy")?;
    let words =
        transfers(&mut copies, pair).map_err(|_| copies.fault.unwrap_or(Error::Verification))?;
    if words[1..12] != [48, 64, 42, 41, 2, 3, 40, 1, 1, 1, 1]
        || copies.commands.iter().any(Option::is_some)
        || copies.stage != 13
    {
        return Err(Error::Verification);
    }
    copies.sample(main, "copied")?;
    eprintln!(
        "Metal ring shared_bytes=24576 upload={} download={} observed={},{} loans={} cursor={} ack={} cancelled={} returns={} late_rejected={}",
        words[1],
        words[2],
        words[3],
        words[4],
        words[6],
        words[7],
        words[8],
        words[9],
        words[10],
        words[11]
    );
    Ok(())
}
