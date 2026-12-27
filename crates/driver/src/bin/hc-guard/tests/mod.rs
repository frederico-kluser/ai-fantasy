//! The watchdog exercises its full command sequence with a logical clock.

use super::exercise::*;
use hermeneutic_driver::capacity::*;
use hermeneutic_driver::telemetry::Sensor;

#[derive(Default)]
pub(crate) struct Fake {
    us: u64,
    pub(crate) starts: u64,
    loads: u64,
    program: Vec<u64>,
    pending_at: Option<u64>,
    permitted: Vec<u64>,
    failed_permit: bool,
    load_error: Option<hermeneutic_driver::device::Error>,
    module_error: Option<hermeneutic_driver::device::link::Fault>,
    loaded_at: u64,
    free_device: Option<u64>,
    available_disk: Option<u64>,
    small_cuda: bool,
    requests: usize,
    ready: u64,
    write_error: Option<hermeneutic_driver::device::Error>,
    read_error: Option<hermeneutic_driver::device::Error>,
    worker: Option<u64>,
    kills: Vec<u64>,
    eof: Vec<u64>,
    missing_at: Option<u64>,
    signal_delay: u64,
    release_delay: u64,
}

impl Fake {
    pub(crate) fn with_free_device(bytes: u64) -> Self {
        Self {
            free_device: Some(bytes),
            ..Self::default()
        }
    }

    pub(crate) fn without_reading_at(us: u64) -> Self {
        Self {
            missing_at: Some(us),
            ..Self::default()
        }
    }
}

impl Host for Fake {
    fn observe(&mut self) -> Observation {
        self.us += 100_000;
        if self.missing_at == Some(self.us) {
            return Observation {
                now: self.us,
                sample: Err(Sensor::Disk),
            };
        }
        let sample = Sample {
            at_us: self.us,
            free: Available {
                ram: 15 * GIB,
                device: self.free_device.unwrap_or(7 * GIB),
                disk: self.available_disk.unwrap_or(20 * GIB),
            },
            pressure: Pressure::default(),
            used: Footprint {
                device: if self.small_cuda { 1000 * MIB } else { 0 },
                ..Footprint::default()
            },
        };
        Observation {
            now: self.us,
            sample: Ok(sample),
        }
    }

    fn spawn(&mut self, attempt: u64) -> Result<(), Failure> {
        assert!(self.worker.replace(attempt).is_none());
        self.starts += 1;
        Ok(())
    }

    fn stop(&mut self, attempt: u64, critical: bool) -> Result<Timing, Failure> {
        assert_eq!(self.worker.take(), Some(attempt));
        if critical {
            self.kills.push(attempt);
        } else {
            self.eof.push(attempt);
        }
        let signaled = self.us + self.signal_delay;
        Ok(Timing {
            signaled,
            reaped: signaled + self.release_delay,
        })
    }
}

#[test]
fn given_all_scenarios_when_exercised_then_only_the_owned_attempt_is_stopped() {
    let mut host = Fake::default();
    let mut lab = Lab::new();
    lab.exercise(&mut host).unwrap();

    assert_eq!(host.starts, 6);
    assert_eq!(host.kills, [3, 4, 5]);
    assert_eq!(host.eof, [1, 2, 6]);
    assert_eq!(host.worker, None);
}

#[test]
fn given_healthy_idle_samples_when_observing_then_the_probe_never_creates_a_context_or_worker() {
    let mut host = Fake::default();
    Lab::new().idle(&mut host).unwrap();

    assert_eq!(host.starts, 0);
}

#[test]
fn given_telemetry_loss_before_admission_when_starting_then_no_worker_is_created() {
    let mut host = Fake {
        missing_at: Some(200_000),
        ..Fake::default()
    };
    let result = Lab::new().exercise(&mut host);

    assert_eq!(result, Err(Failure::Admission));
    assert_eq!(host.starts, 0);
}

#[test]
fn given_telemetry_loss_after_admission_when_observing_then_only_the_live_child_is_killed() {
    let mut host = Fake {
        missing_at: Some(300_000),
        ..Fake::default()
    };
    let result = Lab::new().exercise(&mut host);

    assert_eq!(result, Err(Failure::Unexpected));
    assert_eq!(host.kills, [1]);
    assert_eq!(host.starts, 1);
}

#[test]
fn given_an_unplanned_failure_when_injecting_pressure_then_it_cannot_pass_as_a_control() {
    let mut host = Fake {
        missing_at: Some(400_000),
        ..Fake::default()
    };
    let result = Lab::new().exercise(&mut host);

    assert_eq!(result, Err(Failure::Unexpected));
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_signal_over_250_ms_when_reaping_then_the_next_attempt_is_blocked() {
    let mut host = Fake {
        signal_delay: 150_001,
        ..Fake::default()
    };
    let result = Lab::new().exercise(&mut host);

    assert_eq!(result, Err(Failure::Late));
    assert_eq!(host.starts, 1);
}

#[test]
fn given_a_release_over_500_ms_when_reaping_then_the_next_attempt_is_blocked() {
    let mut host = Fake {
        release_delay: 400_001,
        ..Fake::default()
    };
    let result = Lab::new().exercise(&mut host);

    assert_eq!(result, Err(Failure::Late));
    assert_eq!(host.starts, 1);
}

#[test]
fn given_a_preflight_error_when_reading_idle_counters_then_the_error_is_visible() {
    let mut host = Fake {
        missing_at: Some(100_000),
        ..Fake::default()
    };

    assert_eq!(Lab::new().idle(&mut host), Err(Failure::Admission));
}

#[test]
fn given_an_interrupt_when_a_new_attempt_starts_then_the_report_preserves_the_original_order() {
    let mut lab = Lab::new();
    lab.exercise(&mut Fake::default()).unwrap();
    let mut bytes = Vec::new();
    lab.report(&mut bytes).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let rows: Vec<_> = text.lines().collect();

    assert_eq!(rows.len(), 24);
    assert!(rows[11].contains("attempt=3 safe=41 input=Five decision=Interrupt(Ram)"));
    assert!(rows[11].contains("signal_us=1200000 reaped_us=1200000"));
    assert!(rows[13].contains("attempt=4 safe=41 input=Twelve decision=Admit"));
}

#[test]
fn given_a_failed_sensor_when_reporting_then_the_specific_fault_is_preserved() {
    let mut lab = Lab::new();
    let mut host = Fake {
        missing_at: Some(100_000),
        ..Fake::default()
    };
    lab.idle(&mut host).unwrap_err();
    let mut bytes = Vec::new();
    lab.report(&mut bytes).unwrap();

    assert!(String::from_utf8(bytes).unwrap().contains("fault=Disk"));
}

mod inspect;

#[test]
fn given_a_jit_scope_when_reserving_disk_then_cold_space_and_temporary_writes_are_included() {
    use hermeneutic_driver::capacity::MIB;
    let cold = Lab::program();
    let mut warm = Lab::program();
    warm.charge_cache();
    assert_eq!(cold.peak.disk, MIB);
    assert_eq!(warm.peak.disk, 129 * MIB);
    assert_eq!(warm.peak.device, cold.peak.device);
    assert_eq!(warm.peak.rss, cold.peak.rss);
}
