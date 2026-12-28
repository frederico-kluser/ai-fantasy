//! Order and reservations of the memory probe. The fake only keeps a ledger
//! rounded like the driver, so its readings come from what is really alive.

use super::*;
use crate::device::probe::dispatch::{Slots, measure};
use crate::device::probe::memory::{INDEX, NEXT, PUBLISHED, QUEUE, SCRATCH};
use hermeneutic_schema::memory::Operation;

pub(super) const ROOT_BYTES: usize = 112;
const GRAIN: u64 = 2 << 20;

fn probe(reader: bool) -> Probe {
    Probe::new(33, 64, reader).unwrap()
}

impl Fake {
    pub(super) fn charge(&mut self, slot: usize, bytes: usize) {
        assert!(self.live.iter().all(|(other, _)| *other != slot));
        self.live
            .push((slot, (bytes as u64).next_multiple_of(GRAIN)));
    }

    fn slots(&self) -> Vec<usize> {
        self.live.iter().map(|(slot, _)| *slot).collect()
    }
}

impl Slots for Fake {
    fn reserve(&mut self, slot: usize) -> Result<(), i32> {
        self.step(Stage::Allocate)?;
        self.charge(slot, self.probe.ok_or(-1)?.bytes(slot));
        self.in_flight = true;
        Ok(())
    }
    fn write(&mut self, slot: usize, bytes: &[u8]) -> Result<(), i32> {
        assert_eq!(slot, PUBLISHED);
        assert_eq!(bytes, self.probe.ok_or(-1)?.input());
        self.in_flight = true;
        self.step(Stage::Upload)
    }
    fn point(&mut self, operation: Operation) -> Result<(), i32> {
        let needed: &[usize] = match operation {
            Operation::Index => &[INDEX],
            Operation::Step => &[PUBLISHED, INDEX, NEXT, SCRATCH],
            Operation::Read => &[PUBLISHED, QUEUE],
        };
        assert!(needed.iter().all(|slot| self.slots().contains(slot)));
        self.operations.push(operation);
        self.in_flight = true;
        self.step(Stage::Upload)
    }
    fn read(&mut self, slot: usize, bytes: &mut [u8]) -> Result<(), i32> {
        assert!(self.slots().contains(&slot) && !self.in_flight);
        self.step(Stage::Download)?;
        bytes.fill(slot as u8);
        Ok(())
    }
    fn retire(&mut self, slot: usize) -> Result<(), i32> {
        assert!(!self.in_flight);
        self.step(Stage::Free)?;
        let at = self.live.iter().position(|(other, _)| *other == slot);
        self.live.remove(at.ok_or(-1)?);
        Ok(())
    }
    fn resident(&mut self) -> Result<u64, i32> {
        Ok(100 + self.live.len() as u64)
    }
}

fn host(reader: bool) -> Fake {
    Fake {
        probe: Some(probe(reader)),
        ..Fake::default()
    }
}

#[test]
fn given_both_readers_when_measured_then_every_phase_costs_exactly_its_price() {
    // The resident bytes of the fake are 100 plus one for each live buffer.
    for (reader, resident) in [
        (false, [100, 102, 103, 105, 102, 102]),
        (true, [100, 102, 103, 106, 104, 103]),
    ] {
        let mut host = host(reader);
        let output = measure(&mut host, probe(reader), || true).unwrap();

        let trace = probe(reader).trace(&output.bytes);
        let price = probe(reader).price().unwrap();
        let charged: Vec<_> = price.phases.iter().map(|c| c.device).collect();
        let observed: Vec<_> = (0..charged.len()).map(|i| trace.cost(i)).collect();
        assert_eq!(observed, charged);
        assert_eq!(trace.resident, resident);
        assert_eq!((trace.before, trace.after), (6 << 30, 6 << 30));
        assert_eq!(output.progress.free, trace.before);
        assert!(host.live.is_empty());
    }
}

#[test]
fn given_whole_pages_when_measured_then_the_host_copies_are_exactly_the_priced_ones() {
    // 4,096 rows fill eleven pages, so the rounding cannot hide a forgotten
    // copy. The log of the fake has its room before the first reading.
    let probe = Probe::new(4096, 64, true).unwrap();
    let mut host = Fake {
        probe: Some(probe),
        seen: Vec::with_capacity(128),
        live: Vec::with_capacity(8),
        operations: Vec::with_capacity(4),
        ..Fake::default()
    };
    let mut peaks = Vec::with_capacity(6);
    let base = heap::live();

    let grant = || {
        peaks.push(heap::take() - base);
        true
    };
    let output = measure(&mut host, probe, grant).unwrap();
    peaks.push(heap::take() - base);

    // One staging copy, then a reply with 13 readings and two revisions.
    let reply = 104 + 2 * 45_056;
    assert_eq!(peaks, [0, 45_056, 0, 0, 0, reply]);
    let priced = probe.price().unwrap().phases;
    assert_eq!(priced[0].pageable, 45_056);
    // The worker and the supervisor keep one reply each, in whole pages.
    assert_eq!(priced[4].pageable, 2 * (4096 + 2 * 45_056));
    assert_eq!(output.bytes.len() as isize, reply);
}

#[test]
fn given_a_reader_when_measured_then_the_retained_revision_is_copied_after_the_step() {
    use Operation::{Index, Read, Step};
    let mut quiet = host(false);
    let mut watched = host(true);

    let first = measure(&mut quiet, probe(false), || true).unwrap();
    let second = measure(&mut watched, probe(true), || true).unwrap();

    assert_eq!(quiet.operations, [Index, Step]);
    assert_eq!(watched.operations, [Index, Step, Read]);
    assert_eq!(first.progress.program.launches, 2);
    assert_eq!(second.progress.program.launches, 3);
    // 33 rows take 40 + 264 + 66 bytes, padded to 376 in each revision.
    assert_eq!(first.bytes[104..], [NEXT as u8; 376]);
    assert_eq!(second.bytes[104..480], [NEXT as u8; 376]);
    assert_eq!(second.bytes[480..], [QUEUE as u8; 376]);
}

#[test]
fn given_a_refused_phase_when_measuring_then_nothing_else_is_reserved_and_all_is_released() {
    // Reservations made before each refusal, the root included.
    for (granted, reserved) in [(0, 0), (1, 2), (2, 3), (3, 6), (4, 6)] {
        let mut host = host(true);
        let mut left = granted;
        let fault = measure(&mut host, probe(true), || {
            left -= 1;
            left >= 0
        })
        .unwrap_err();

        let made = |stage| host.seen.iter().filter(|s| **s == stage).count();
        assert_eq!(fault.step, Stage::Permit);
        assert_eq!(made(Stage::Allocate), reserved, "{granted}");
        assert!(host.live.is_empty());
        assert_eq!(fault.progress.live(), 0);
    }
}

// The fake also refuses to launch, read or release with a copy in flight.
#[test]
fn given_a_fault_in_each_driver_call_when_measuring_then_it_is_named_and_no_buffer_survives() {
    let mut whole = host(true);
    measure(&mut whole, probe(true), || true).unwrap();

    for (call, stage) in whole.seen.iter().enumerate() {
        let mut host = Fake {
            fail_call: Some(call),
            ..host(true)
        };
        let fault = measure(&mut host, probe(true), || true).unwrap_err();

        assert_eq!(fault.step, *stage, "{call}");
        assert!(host.live.is_empty(), "{call} {stage:?}");
    }
}

#[test]
fn given_a_slow_launch_when_measuring_then_the_peaks_and_the_totals_are_separate() {
    let mut host = Fake {
        elapsed_ns: Some(7000),
        ..host(true)
    };
    let progress = measure(&mut host, probe(true), || true).unwrap().progress;

    assert_eq!((progress.gpu_ns, progress.program.gpu_ns), (7000, 21_000));
    assert!(progress.program.matches(progress, true));
}
