//! Read-only preflight and controlled fault injection with one idle worker.

use hermeneutic_driver::capacity::{
    Cause, Decision, Event, Footprint, GIB, MIB, Monitor, Order, STALL_US, Sample, WINDOW_US,
};
use hermeneutic_driver::telemetry::Sensor;

const POINT: u64 = 41;
const PEAK: Footprint = Footprint {
    rss: 512 * MIB,
    pinned: 0,
    device: 528 * MIB,
    buffers: 16 * MIB,
    disk: MIB,
};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Admission,
    Device(hermeneutic_driver::device::Error),
    Gate(Decision),
    Module(hermeneutic_driver::device::link::Fault),
    Sensor(Sensor),
    Spawn,
    Stop,
    Unexpected,
    Late,
}

#[derive(Clone, Copy)]
pub(super) struct Timing {
    pub signaled: u64,
    pub reaped: u64,
}

impl Timing {
    fn timely(self, armed: u64, decided: u64) -> bool {
        armed <= decided
            && decided <= self.signaled
            && self.signaled <= self.reaped
            && self.signaled - armed <= WINDOW_US
            && self.reaped - armed <= 500_000
    }
}

pub(super) struct Observation {
    pub now: u64,
    pub sample: Result<Sample, Sensor>,
}

pub(super) trait Host {
    fn observe(&mut self) -> Observation;
    fn spawn(&mut self, attempt: u64) -> Result<(), Failure>;
    fn stop(&mut self, attempt: u64, critical: bool) -> Result<Timing, Failure>;
}

#[derive(Debug, Clone, Copy)]
enum Injection {
    Actual,
    Twelve,
    Ten,
    Six,
    Five,
    Lost,
    Stall,
    Pause,
}

impl Injection {
    fn apply(self, mut sample: Sample) -> Option<Sample> {
        let limit = match self {
            Self::Twelve => 12 * GIB,
            Self::Ten => 10 * GIB,
            Self::Six => 6 * GIB,
            Self::Five => 5 * GIB,
            Self::Lost => return None,
            Self::Stall => {
                sample.pressure.system_us = sample.pressure.system_us.checked_add(STALL_US)?;
                15 * GIB
            }
            _ => u64::MAX,
        };
        sample.free.ram = sample.free.ram.min(limit);
        Some(sample)
    }
}

#[derive(Clone, Copy)]
struct Record {
    fault: Injection,
    actual: Result<Sample, Sensor>,
    event: Event,
    timing: Option<Timing>,
}

impl Record {
    fn write(self, output: &mut impl std::io::Write) -> std::io::Result<()> {
        let event = self.event;
        write!(
            output,
            "at_us={} attempt={} safe={} input={:?} decision={:?}",
            event.at_us, event.attempt, event.confirmed, self.fault, event.decision
        )?;
        match self.actual {
            Ok(s) => write!(
                output,
                " read_us={} ram={} rss={} pinned={} vram_free={} vram_charged={} disk={} full_us={} group_us={} oom={}",
                s.at_us,
                s.free.ram,
                s.used.rss,
                s.used.pinned,
                s.free.device,
                s.used.device,
                s.free.disk,
                s.pressure.system_us,
                s.pressure.group_us,
                s.pressure.oom
            ),
            Err(error) => write!(output, " fault={error:?}"),
        }?;
        if let Some(t) = self.timing {
            write!(output, " signal_us={} reaped_us={}", t.signaled, t.reaped)?;
        }
        writeln!(output)
    }
}

/// One answered authorization. The load that follows it ends at the next
/// request, so consecutive rows separate loading from waiting for a sensor.
#[derive(Clone, Copy)]
struct Permit {
    step: &'static str,
    request: u64,
    sample: u64,
    grant: u64,
}

pub(super) struct Lab {
    gate: Monitor,
    pub(super) peak: Footprint,
    records: Vec<Record>,
    permits: Vec<Permit>,
    replied: Option<u64>,
}

impl Lab {
    pub fn new() -> Self {
        Self::at(POINT)
    }

    pub fn inspection() -> Self {
        Self::at(0)
    }

    pub fn program() -> Self {
        Self::steps(hermeneutic_schema::program::PROGRAM.len() + 1)
    }

    /// Room for a job with this number of authorizations.
    pub fn steps(count: usize) -> Self {
        Self {
            // Preflight, 24 per load, 72 for the script and cancellation.
            records: Vec::with_capacity(64 + 24 * count + 72),
            permits: Vec::with_capacity(count),
            ..Self::at(0)
        }
    }

    pub(super) fn charge_cache(&mut self) {
        self.peak.disk = PEAK.disk + hermeneutic_driver::cache::RESERVE;
    }

    fn at(point: u64) -> Self {
        // Preallocate even the cancellation records, and print only after release.
        Self {
            gate: Monitor::new(point),
            peak: PEAK,
            records: Vec::with_capacity(64),
            permits: Vec::with_capacity(1),
            replied: None,
        }
    }

    pub fn report(&self, output: &mut impl std::io::Write) -> std::io::Result<()> {
        for record in &self.records {
            record.write(output)?;
        }
        self.timeline(output)
    }

    // Without a reply, the last row names the step that never finished.
    // Without any row, the main module never finished loading.
    fn timeline(&self, output: &mut impl std::io::Write) -> std::io::Result<()> {
        for (i, p) in self.permits.iter().enumerate() {
            writeln!(
                output,
                "permit={} step={} request_us={} sample_us={} grant_us={}",
                i + 1,
                p.step,
                p.request,
                p.sample,
                p.grant
            )?;
        }
        if let Some(time) = self.replied {
            writeln!(output, "reply_us={time}")?;
        }
        if let Some(last) = self.permits.last() {
            writeln!(output, "reservation_sample_us={}", last.sample)?;
        }
        Ok(())
    }

    fn poll(&mut self, host: &mut impl Host, order: Order, fault: Injection) -> Event {
        self.evaluate(host.observe(), order, fault)
    }

    pub(super) fn monitor(
        &mut self,
        sample: Observation,
        profile: &hermeneutic_driver::device::Profile,
    ) -> bool {
        let event = self.evaluate(sample, Order::Observe, Injection::Actual);
        event.decision == Decision::Monitor && self.available(profile) >= PEAK.device + 2 * GIB
    }

    fn evaluate(&mut self, reading: Observation, order: Order, fault: Injection) -> Event {
        let Observation { now, sample } = reading;
        let applied = sample.ok().and_then(|s| fault.apply(s));
        let event = self.gate.step(now, applied, order);
        self.records.push(Record {
            fault,
            actual: sample,
            event,
            timing: None,
        });
        event
    }

    fn prime(&mut self, host: &mut impl Host) -> Result<(), Failure> {
        let idle = self.poll(host, Order::Observe, Injection::Actual);
        if idle.decision != Decision::Idle {
            return Err(Failure::Admission);
        }
        Ok(())
    }

    /// One idle reading, kept in the trace like any other.
    pub fn reading(&mut self, host: &mut impl Host) -> Result<Sample, Failure> {
        self.prime(host)?;
        let last = self.records.last().ok_or(Failure::Admission)?;
        last.actual.map_err(Failure::Sensor)
    }

    pub fn idle(&mut self, host: &mut impl Host) -> Result<(), Failure> {
        for _ in 0..5 {
            self.prime(host)?;
        }
        Ok(())
    }

    pub fn exercise(&mut self, host: &mut impl Host) -> Result<(), Failure> {
        for (input, expected) in [
            (Injection::Ten, Decision::Retreat(Cause::Ram)),
            (Injection::Six, Decision::Retreat(Cause::Ram)),
            (Injection::Five, Decision::Interrupt(Cause::Ram)),
            (Injection::Lost, Decision::Interrupt(Cause::Missing)),
            (Injection::Stall, Decision::Interrupt(Cause::SystemPressure)),
            (Injection::Pause, Decision::Retreat(Cause::Requested)),
        ] {
            self.scenario(host, input, expected)?;
        }
        Ok(())
    }

    fn scenario(
        &mut self,
        host: &mut impl Host,
        fault: Injection,
        expected: Decision,
    ) -> Result<(), Failure> {
        self.prime(host)?;
        let start = self.poll(host, Order::Begin(PEAK), Injection::Twelve);
        if start.decision != Decision::Admit {
            return Err(Failure::Admission);
        }
        host.spawn(start.attempt)?;
        let ready = self.poll(host, Order::Observe, Injection::Actual);
        if ready.decision != Decision::Monitor {
            self.stop(host, start.at_us, ready)?;
            return Err(Failure::Unexpected);
        }
        let order = match fault {
            Injection::Pause => Order::Pause(start.attempt),
            _ => Order::Observe,
        };
        let stop = self.poll(host, order, fault);
        self.stop(host, ready.at_us, stop)?;
        if stop.decision != expected || stop.confirmed != POINT {
            return Err(Failure::Unexpected);
        }
        self.gate
            .released(stop.attempt)
            .map_err(|_| Failure::Unexpected)
    }

    fn stop(&mut self, host: &mut impl Host, armed: u64, event: Event) -> Result<(), Failure> {
        let critical = !matches!(event.decision, Decision::Retreat(_));
        let timing = host.stop(event.attempt, critical)?;
        let record = self.records.last_mut().ok_or(Failure::Unexpected)?;
        record.timing = Some(timing);
        if !timing.timely(armed, event.at_us) {
            return Err(Failure::Late);
        }
        if record.actual.is_err() {
            return Err(Failure::Unexpected);
        }
        Ok(())
    }
}

#[path = "inspection.rs"]
mod inspection;
