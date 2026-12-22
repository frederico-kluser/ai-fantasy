//! Device handoff, execution and cancellation without a real GPU.

use super::*;
use crate::inspect::{Probe, selector};
use hermeneutic_driver::device::{Error, LocalId, Profile};

const TOKEN: &str = "GPU-01234567-89ab-cdef-0123-456789abcdef";

fn key() -> LocalId {
    LocalId::parse(TOKEN).unwrap()
}

fn response() -> Profile {
    profile(8585740288)
}

fn profile(total: u64) -> Profile {
    let words: [u64; 17] = [
        0, 13000, 1, 1, 8, 9, total, 1024, 1024, 1024, 64, 2147483647, 65535, 65535, 49152, 32, 36,
    ];
    let bytes = words.map(u64::to_le_bytes).concat();
    Profile::receive(bytes.as_slice()).unwrap()
}

impl Probe for Fake {
    fn request(&mut self, id: LocalId) -> Result<(), Error> {
        assert_eq!(id, key());
        assert_eq!(self.worker, Some(1));
        assert_eq!(self.us, 300_000);
        self.requests += 1;
        self.write_error.map_or(Ok(()), Err)
    }

    fn reply(&mut self) -> Option<Result<Profile, Error>> {
        if self.us < self.ready {
            return None;
        }
        if self.small_cuda {
            return Some(Ok(profile(3576 * MIB - 1)));
        }
        Some(self.read_error.map_or_else(|| Ok(response()), Err))
    }
}

#[test]
fn given_an_explicit_private_line_when_reading_then_the_whole_key_is_required() {
    assert_eq!(selector(format!("{TOKEN}\n").as_bytes()), Ok(key()));
    assert_eq!(selector(TOKEN.as_bytes()), Ok(key()));
}

#[test]
fn given_two_lines_when_reading_then_arbitrary_order_is_refused() {
    assert_eq!(
        selector(format!("{TOKEN}\n{TOKEN}").as_bytes()),
        Err(Error::InvalidSelector)
    );
}

#[test]
fn given_an_admitted_device_when_the_reply_is_delayed_then_monitoring_continues_through_release() {
    let mut host = Fake {
        ready: 600000,
        ..Fake::default()
    };
    let result = Lab::inspection().inspect(&mut host, key());
    assert_eq!(result, Ok(response()));
    assert_eq!(host.requests, 1);
    assert_eq!(host.eof, [1]);
    assert!(host.us >= 700000);
}

#[test]
fn given_unavailable_vram_when_admitting_then_no_worker_is_created() {
    let mut host = Fake {
        low_device: true,
        ..Fake::default()
    };
    assert!(Lab::inspection().inspect(&mut host, key()).is_err());
    assert_eq!(host.starts, 0);
}

#[test]
fn given_a_lost_sensor_after_spawn_when_the_scope_is_unverified_then_no_driver_work_is_sent() {
    let mut host = Fake {
        missing_at: Some(300000),
        ..Fake::default()
    };
    assert!(Lab::inspection().inspect(&mut host, key()).is_err());
    assert_eq!(host.requests, 0);
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_valid_profile_when_a_final_reading_is_missing_then_the_report_is_rejected() {
    let mut host = Fake {
        missing_at: Some(400000),
        ..Fake::default()
    };
    assert!(Lab::inspection().inspect(&mut host, key()).is_err());
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_stalled_driver_when_monitoring_then_the_supervisor_stops_the_attempt() {
    let mut host = Fake {
        ready: u64::MAX,
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().inspect(&mut host, key()),
        Err(Failure::Late)
    );
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_failure_sending_the_key_when_requesting_then_the_probe_stops_immediately() {
    let mut host = Fake {
        write_error: Some(Error::Protocol),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().inspect(&mut host, key()),
        Err(Failure::Device(Error::Protocol))
    );
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_device_error_when_receiving_then_it_survives_clean_shutdown() {
    let mut host = Fake {
        read_error: Some(Error::NoDevice),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().inspect(&mut host, key()),
        Err(Failure::Device(Error::NoDevice))
    );
    assert_eq!(host.eof, [1]);
}

#[test]
fn given_a_smaller_cuda_total_when_nvml_alone_would_admit_then_the_result_is_refused() {
    let mut host = Fake {
        small_cuda: true,
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().inspect(&mut host, key()),
        Err(Failure::Device(Error::Memory))
    );
    assert_eq!(host.eof, [1]);
}

#[test]
fn given_a_sensor_fault_during_an_unfinished_probe_when_polling_then_stop_immediately() {
    let mut host = Fake {
        missing_at: Some(400_000),
        ready: u64::MAX,
        ..Fake::default()
    };
    assert!(Lab::inspection().inspect(&mut host, key()).is_err());
    assert_eq!(host.kills, [1]);
}
