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

    fn sample(&self, main: Option<&ffi::Buffer>, phase: &str) -> Result<u64, Error> {
        let mut live = 0;
        for buffer in self.host.iter().chain(&self.card) {
            let bytes = buffer.allocated()?;
            if bytes > 16_384 {
                return Err(Error::Budget);
            }
            live += bytes;
        }
        if let Some(page) = main {
            let [h0, h1, h2] = &self.host;
            let [d0, d1, d2] = &self.card;
            super::leases::sample(self.device, phase, page, &[h0, h1, h2, d0, d1, d2])?;
        } else {
            let current = self.device.usage()?[0];
            eprintln!("Metal ring phase={phase} buffers=6 live={live} current={current}");
        }
        Ok(live)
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

fn reserve(device: &ffi::Device, stage: u32) -> Result<Copies<'_>, Error> {
    worker::permit(stage)?;
    // Charge one full 16 KiB Apple page per buffer before the first one.
    device.check(6 * 16_384)?;
    let block = || device.buffer(&[0; 4096]);
    Ok(Copies {
        device,
        host: [block()?, block()?, block()?],
        card: [block()?, block()?, block()?],
        commands: [None, None, None],
        flights: Flights::default(),
        stage,
        fault: None,
    })
}

// The two one-row records occupy 24 bytes each. Keep the same two
// 16-byte prefixes that the CUDA transfer trial compares on readback.
pub(super) fn prefixes(page: &[u8]) -> Result<[[u8; 16]; 2], Error> {
    let [first, second] = [0, 24].map(|start| page.get(start..)?.first_chunk().copied());
    Ok([first.ok_or(Error::Input)?, second.ok_or(Error::Input)?])
}

fn verify(words: &[u64; 16], pair: &[[u8; 16]; 2], peak: u64) -> Result<(), Error> {
    let returned = words[12..].iter().flat_map(|n| n.to_le_bytes());
    if words[..12] != [peak, 48, 64, 42, 41, 2, 3, 40, 1, 1, 1, 1]
        || !returned.eq(pair.as_flattened().iter().copied())
    {
        return Err(Error::Verification);
    }
    Ok(())
}

pub(super) fn exercise(
    device: &ffi::Device,
    pair: &[[u8; 16]; 2],
    main: Option<&ffi::Buffer>,
) -> Result<(), Error> {
    let stage = if main.is_some() { 6 } else { 106 };
    let mut copies = reserve(device, stage)?;
    let peak = copies.sample(main, "copy")?;
    let mut words =
        transfers(&mut copies, pair).map_err(|_| copies.fault.unwrap_or(Error::Verification))?;
    if copies.commands.iter().any(Option::is_some) || copies.stage != stage + 7 {
        return Err(Error::Verification);
    }
    words[0] = copies.sample(main, "copied")?;
    verify(&words, pair, peak)?;
    if main.is_none() || super::leases::enabled(2) {
        eprintln!("Metal transfer sources={pair:?} receipt={words:?}");
    }
    eprintln!(
        "Metal ring shared_bytes={peak} upload={} download={} observed={},{} loans={} cursor={} ack={} cancelled={} returns={} late_rejected={}",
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

#[cfg(test)]
mod tests {
    use super::*;
    const PAIR: [[u8; 16]; 2] = [[0; 16], [1; 16]];
    const SAMPLE: u64 = 0x0101_0101_0101_0101;
    const RECEIPT: [u64; 16] = [
        24576, 48, 64, 42, 41, 2, 3, 40, 1, 1, 1, 1, 0, 0, SAMPLE, SAMPLE,
    ];

    #[test]
    fn given_two_sources_when_completed_then_both_prefixes_are_bound_to_their_revision() {
        assert_eq!(verify(&RECEIPT, &PAIR, 24576), Ok(()));
        assert_eq!(
            verify(&RECEIPT, &[PAIR[1], PAIR[0]], 24576),
            Err(Error::Verification)
        );
        let mut corrupt = RECEIPT;
        corrupt[15] ^= 1;
        assert_eq!(verify(&corrupt, &PAIR, 24576), Err(Error::Verification));
    }

    #[test]
    fn given_a_measured_ring_when_the_recorded_peak_changes_then_refuse_it() {
        assert_eq!(verify(&RECEIPT, &PAIR, 24577), Err(Error::Verification));
    }

    #[test]
    fn given_two_arena_rows_when_sampling_then_omit_the_tail_and_the_index() {
        let mut page = [0xff; 52];
        page[..16].copy_from_slice(&PAIR[0]);
        page[24..40].copy_from_slice(&PAIR[1]);
        assert_eq!(prefixes(&page), Ok(PAIR));
        assert_eq!(prefixes(&page[..39]), Err(Error::Input));
    }
}
