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

use crate::inspect::Loader;
use hermeneutic_driver::device::link::{Fault, Receipt, Stage};

impl Loader for Fake {
    fn permits(&self) -> usize {
        self.program.len().max(1)
    }
    fn pending(&mut self) -> bool {
        self.pending_at == Some(self.us) || self.program.contains(&self.us)
    }
    fn permit(&mut self) -> Result<(), Error> {
        self.permitted.push(self.us);
        if self.failed_permit {
            Err(Error::Protocol)
        } else {
            Ok(())
        }
    }

    fn activate(&mut self) -> Result<(), Error> {
        assert!(self.us >= 400_000);
        self.loads += 1;
        self.load_error.map_or(Ok(()), Err)
    }

    fn loaded(&mut self) -> Option<Result<Receipt, Fault>> {
        if self.us < self.loaded_at {
            return None;
        }
        Some(self.module_error.map_or_else(
            || {
                Ok(Receipt {
                    context_free: 6 * GIB,
                    module_free: 6 * GIB,
                    ..Receipt::default()
                })
            },
            Err,
        ))
    }
}

#[test]
fn given_a_valid_inspection_when_loading_then_only_a_fresh_reading_can_authorize() {
    let mut host = Fake {
        loaded_at: 900_000,
        ..Fake::default()
    };
    let result = Lab::inspection().load(&mut host, key()).unwrap();

    assert_eq!(host.loads, 1);
    assert_eq!(host.requests, 1);
    assert_eq!(result.1.context_free, 6 * GIB);
    assert_eq!(host.us, 1_000_000);
    assert_eq!(host.eof, [1]);
}

#[test]
fn given_a_missing_sensor_after_the_profile_when_loading_then_no_context_is_requested() {
    let mut host = Fake {
        missing_at: Some(400_000),
        ..Fake::default()
    };
    assert!(Lab::inspection().load(&mut host, key()).is_err());
    assert_eq!(host.loads, 0);
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_low_cuda_capacity_when_the_supervisor_receives_the_profile_then_creation_is_refused() {
    let mut host = Fake {
        small_cuda: true,
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().load(&mut host, key()),
        Err(Failure::Device(Error::Memory))
    );
    assert_eq!(host.loads, 0);
}

#[test]
fn given_a_sensor_loss_while_the_jit_is_busy_when_monitoring_then_kill_the_owned_worker() {
    let mut host = Fake {
        missing_at: Some(600_000),
        loaded_at: u64::MAX,
        ..Fake::default()
    };
    assert!(Lab::inspection().load(&mut host, key()).is_err());
    assert_eq!(host.loads, 1);
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_stalled_jit_when_the_attempt_expires_then_a_missing_confirmation_is_an_error() {
    let mut host = Fake {
        loaded_at: u64::MAX,
        ..Fake::default()
    };
    assert_eq!(Lab::inspection().load(&mut host, key()), Err(Failure::Late));
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_failed_symbol_when_the_worker_exits_cleanly_then_the_fault_is_preserved() {
    let error = Fault {
        step: Stage::Entry,
        code: 500,
        cleanup: [0; 3],
        progress: Default::default(),
    };
    let mut host = Fake {
        module_error: Some(error),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().load(&mut host, key()),
        Err(Failure::Module(error))
    );
    assert_eq!(host.eof, [1]);
}

#[test]
fn given_an_unwritable_command_when_authorizing_then_no_unobserved_child_remains() {
    let mut host = Fake {
        load_error: Some(Error::Protocol),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().load(&mut host, key()),
        Err(Failure::Device(Error::Protocol))
    );
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_preflight_error_when_a_module_is_requested_then_no_loader_command_is_sent() {
    let mut host = Fake {
        read_error: Some(Error::Permission),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().load(&mut host, key()),
        Err(Failure::Device(Error::Permission))
    );
    assert_eq!(host.loads, 0);
    assert_eq!(host.eof, [1]);
    assert!(host.kills.is_empty());
}

#[test]
fn given_a_request_to_reserve_when_the_next_reading_is_safe_then_a_single_fresh_permit_is_sent() {
    let mut host = Fake {
        pending_at: Some(500_000),
        loaded_at: 900_000,
        ..Fake::default()
    };
    let mut lab = Lab::inspection();
    lab.load(&mut host, key()).unwrap();
    assert_eq!(host.permitted, [600_000]);
    let mut out = vec![];
    lab.report(&mut out).unwrap();
    assert!(
        String::from_utf8(out)
            .unwrap()
            .ends_with("reservation_sample_us=600000\n")
    );
}

#[test]
fn given_telemetry_lost_after_a_request_when_reserving_then_the_worker_never_receives_a_permit() {
    let mut host = Fake {
        pending_at: Some(500_000),
        missing_at: Some(600_000),
        loaded_at: 900_000,
        ..Fake::default()
    };
    assert!(Lab::inspection().load(&mut host, key()).is_err());
    assert!(host.permitted.is_empty());
    assert_eq!(host.kills, [1]);
}

#[test]
fn given_a_failed_reservation_message_when_the_worker_waits_then_the_supervisor_ends_the_attempt() {
    let mut host = Fake {
        pending_at: Some(500_000),
        failed_permit: true,
        loaded_at: 900_000,
        ..Fake::default()
    };
    assert!(Lab::inspection().load(&mut host, key()).is_err());
    assert_eq!(host.kills, [1]);
}
#[test]
fn given_a_program_when_two_jits_take_twenty_samples_each_then_each_has_its_own_permit() {
    let mut h = Fake {
        program: vec![2_400_000, 4_400_000],
        loaded_at: 4_800_000,
        ..Fake::default()
    };
    assert!(Lab::program().load(&mut h, key()).is_ok());
    assert_eq!(h.permitted, [2_500_000, 4_500_000]);
    assert_eq!(h.eof, [1]);
}
#[test]
fn given_a_hung_auxiliary_module_when_waiting_then_later_deadlines_cannot_be_borrowed() {
    let mut h = Fake {
        program: vec![600_000, 3_200_000],
        loaded_at: 4_500_000,
        ..Fake::default()
    };
    assert_eq!(Lab::program().load(&mut h, key()), Err(Failure::Late));
    assert_eq!(h.permitted, [700_000]);
    assert_eq!(h.kills, [1]);
}
#[test]
fn given_a_missing_sample_between_phases_when_requested_then_the_worker_is_retired_without_a_grant()
{
    let mut h = Fake {
        program: vec![500_000, 900_000],
        missing_at: Some(1_000_000),
        loaded_at: 1_100_000,
        ..Fake::default()
    };
    assert!(Lab::program().load(&mut h, key()).is_err());
    assert_eq!(h.permitted, [600_000]);
    assert_eq!(h.kills, [1]);
}

#[test]
fn given_only_cold_space_when_a_cache_is_enabled_then_admission_stops_before_spawn() {
    let mut host = Fake {
        available_disk: Some(10 * GIB + 128 * MIB),
        ..Fake::default()
    };
    let mut lab = Lab::program();
    lab.charge_cache();
    assert_eq!(
        lab.load(&mut host, key()),
        Err(Failure::Gate(Decision::Retreat(Cause::Disk)))
    );
    assert_eq!(host.starts, 0);
}

#[test]
fn given_exactly_enough_disk_when_a_cache_is_enabled_then_a_regular_batch_fits() {
    let mut host = Fake {
        available_disk: Some(10 * GIB + 129 * MIB),
        loaded_at: 900_000,
        ..Fake::default()
    };
    let mut lab = Lab::inspection();
    lab.charge_cache();
    assert!(lab.load(&mut host, key()).is_ok());
    assert_eq!(host.starts, 1);
}

#[test]
fn given_a_device_reply_during_the_last_observation_when_checking_then_consume_without_an_extra_wait()
 {
    let mut host = Fake {
        ready: 2_700_000,
        ..Fake::default()
    };
    let result = Lab::inspection().inspect(&mut host, key());
    assert_eq!(result, Ok(response()));
    assert_eq!(host.us, 2_800_000);
    assert_eq!(host.eof, [1]);
}
#[test]
fn given_a_confirmed_transfer_during_the_last_sample_when_checking_then_consume_without_waiting_again()
 {
    let mut host = Fake {
        pending_at: Some(2_400_000),
        loaded_at: 2_800_000,
        ..Fake::default()
    };
    assert!(Lab::inspection().load(&mut host, key()).is_ok());
    assert_eq!(host.permitted, [2_500_000]);
    assert_eq!(host.us, 2_900_000);
    assert_eq!(host.eof, [1]);
}
#[test]
fn given_no_transfer_at_the_last_sample_when_checking_then_keep_the_original_deadline() {
    let mut host = Fake {
        pending_at: Some(2_400_000),
        loaded_at: 2_800_001,
        ..Fake::default()
    };
    assert_eq!(Lab::inspection().load(&mut host, key()), Err(Failure::Late));
    assert_eq!(host.permitted, [2_500_000]);
    assert_eq!(host.us, 2_800_000);
    assert_eq!(host.kills, [1]);
}
#[test]
fn given_lost_telemetry_when_a_transfer_becomes_visible_then_the_final_reply_is_discarded() {
    let mut host = Fake {
        loaded_at: 2_800_000,
        missing_at: Some(2_800_000),
        ..Fake::default()
    };
    assert_eq!(
        Lab::inspection().load(&mut host, key()),
        Err(Failure::Unexpected)
    );
    assert!(host.eof.is_empty());
    assert_eq!(host.kills, [1]);
}
