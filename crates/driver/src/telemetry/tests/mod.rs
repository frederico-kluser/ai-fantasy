//! Fixtures include invalid drivers, cgroup ownership and counter failures.

use super::*;
use crate::capacity::{GIB, MIB};

const SAMPLE: &str = "some avg10=0.0 total=400\nfull avg10=0.0 avg60=0.0 total=100\n";
const HOST: &str = "/sys/fs/cgroup/user.slice/test.scope/";
const STATUS: &str = "VmRSS:\t2048 kB\nVmLck:\t128 kB\nVmPin:\t64 kB\n";
const EVENTS: &str = "low 0\nhigh 0\noom 0\noom_kill 0\noom_group_kill 0\n";

fn input(path: &str) -> Option<String> {
    let data = match path {
        "/proc/meminfo" => "MemFree: 1024 kB\nMemAvailable: 16777216 kB\n",
        "/proc/pressure/memory" => SAMPLE,
        "/proc/self/cgroup" => "0::/user.slice/test.scope\n",
        "/proc/123/cgroup" => "0::/user.slice/hc-probe-9-1.scope\n",
        "/proc/self/status" | "/proc/123/status" => STATUS,
        "/sys/fs/cgroup/user.slice/hc-probe-9-1.scope/cgroup.procs" => "123\n",
        "/sys/fs/cgroup/user.slice/hc-probe-9-1.scope/memory.max" => "134217728\n",
        "/sys/fs/cgroup/user.slice/hc-probe-9-1.scope/memory.swap.max" => "0\n",
        p if p.ends_with("/memory.pressure") => SAMPLE,
        p if p.ends_with("/memory.current") => "4194304\n",
        p if p.ends_with("/memory.events") => EVENTS,
        _ => return None,
    };
    Some(data.into())
}

fn worker() -> Worker {
    Worker {
        owner: 9,
        limit: Worker::LIMIT,
        pid: 123,
        attempt: 1,
    }
}

#[test]
fn given_a_complete_snapshot_when_converted_then_every_charge_is_in_bytes() {
    let s = assemble(
        40,
        &input,
        Some(worker()),
        parse::device("0, 8188, 6100\n"),
        " Avail\n17179869184",
    )
    .unwrap();

    assert_eq!((s.at_us, s.free.ram, s.free.disk), (40, 16 * GIB, 16 * GIB));
    assert_eq!(s.free.device, 6099 * MIB);
    assert!(s.used.device >= 2088 * MIB);
    assert_eq!(s.used.rss, 8 * MIB);
    assert_eq!(s.used.pinned, 384 * 1024);
    assert_eq!(
        s.pressure,
        Pressure {
            system_us: 100,
            group_us: 200,
            oom: false
        }
    );
}

#[test]
fn given_a_parent_only_when_sampling_then_own_rss_and_pressure_are_not_omitted() {
    let s = assemble(
        7,
        &input,
        None,
        parse::device("0, 8188, 6100"),
        "Avail\n123",
    )
    .unwrap();

    assert_eq!(s.used.rss, 4 * MIB);
    assert_eq!(s.pressure.group_us, 100);
}

#[test]
fn given_a_missing_file_when_collecting_then_the_whole_reading_is_rejected() {
    let missing = |p: &str| if p == "/proc/meminfo" { None } else { input(p) };

    assert_eq!(
        assemble(
            1,
            &missing,
            None,
            parse::device("0,8188,6100"),
            "Avail\n123"
        ),
        Err(Sensor::Memory)
    );
}

#[test]
fn given_the_wrong_scope_when_collecting_then_the_worker_is_rejected() {
    let wrong = Worker {
        attempt: 2,
        ..worker()
    };

    assert_eq!(
        assemble(
            1,
            &input,
            Some(wrong),
            parse::device("0,8188,6100"),
            "Avail\n123"
        ),
        Err(Sensor::Scope)
    );
}

#[test]
fn given_a_shared_scope_when_collecting_then_the_worker_is_rejected() {
    let extra = |p: &str| {
        if p.ends_with("cgroup.procs") {
            Some("123\n124".into())
        } else {
            input(p)
        }
    };

    assert_eq!(
        assemble(
            1,
            &extra,
            Some(worker()),
            parse::device("0,8188,6100"),
            "Avail\n123"
        ),
        Err(Sensor::Scope)
    );
}

#[test]
fn given_an_unlimited_child_when_collecting_then_context_creation_is_forbidden() {
    let bad = |p: &str| {
        if p.ends_with("memory.max") {
            Some("max".into())
        } else {
            input(p)
        }
    };

    assert_eq!(
        assemble(
            1,
            &bad,
            Some(worker()),
            parse::device("0,8188,6100"),
            "Avail\n123"
        ),
        Err(Sensor::Scope)
    );
}

#[test]
fn given_a_past_oom_when_collecting_then_the_counter_is_preserved() {
    let oom = |p: &str| {
        if p.starts_with(HOST) && p.ends_with("events") {
            Some(EVENTS.replace("oom 0", "oom 1"))
        } else {
            input(p)
        }
    };

    assert!(
        assemble(1, &oom, None, parse::device("0,8188,6100"), "Avail\n123")
            .unwrap()
            .pressure
            .oom
    );
}

#[test]
fn given_a_missing_full_counter_when_collecting_then_some_is_not_an_alternative() {
    assert_eq!(parse::stall("some avg10=0.0 total=55"), None);
}

#[test]
fn given_two_full_counters_when_collecting_then_the_reading_is_ambiguous() {
    assert_eq!(parse::stall(&SAMPLE.repeat(2)), None);
}

#[test]
fn given_an_incorrect_ram_unit_when_converting_then_the_sensor_is_rejected() {
    assert_eq!(parse::kib("MemAvailable: 12 MB", "MemAvailable:"), None);
}

#[test]
fn given_a_kib_overflow_when_converting_then_the_sensor_is_rejected() {
    assert_eq!(
        parse::kib("MemAvailable: 18446744073709551615 kB", "MemAvailable:"),
        None
    );
}

#[test]
fn given_an_unsupported_gpu_metric_when_reading_then_the_sensor_is_rejected() {
    assert_eq!(
        assemble(0, &input, None, parse::device("0,8188,N/A"), "Avail\n1"),
        Err(Sensor::Device)
    );
}

#[test]
fn given_an_overstated_free_metric_when_reading_then_the_sensor_is_rejected() {
    assert_eq!(parse::device("0, 8188, 8189"), None);
}

#[test]
fn given_a_different_adapter_when_reading_then_the_sample_is_rejected() {
    assert_eq!(parse::device("1, 8188, 6000"), None);
}

#[test]
fn given_two_adapter_rows_when_reading_then_the_measurement_is_ambiguous() {
    assert_eq!(parse::device("0, 8188, 6000\n1, 8188, 6000"), None);
}

#[test]
fn given_a_missing_volume_when_checking_then_telemetry_is_unavailable() {
    assert_eq!(
        assemble(0, &input, None, parse::device("0,8188,6100"), "Avail\n-"),
        Err(Sensor::Disk)
    );
}

#[test]
fn given_a_relative_group_escape_when_reading_then_only_the_cgroup_tree_is_allowed() {
    assert!(parse::group("0::/../../etc").is_none());
}

#[test]
fn given_a_legacy_cgroup_when_reading_then_the_required_v2_fields_are_missing() {
    assert!(parse::group("1:memory:/user.slice/old").is_none());
}

#[test]
fn given_an_unsafe_clock_conversion_when_converting_then_overflow_is_rejected() {
    assert_eq!(micros(std::time::Duration::MAX), None);
}

#[test]
fn given_the_parent_and_the_expected_scope_when_the_child_checks_then_only_this_attempt_is_valid() {
    let read = |p: &str| match p {
        "/proc/self/status" => Some("PPid:\t9\n".into()),
        "/proc/9/cgroup" => Some("0::/user.slice/test.scope\n".into()),
        _ => input(p),
    };
    assert_eq!(group::isolated(&read, 123, 1), Some(()));
    assert_eq!(group::isolated(&read, 123, 2), None);
}

#[test]
fn given_a_cuda_worker_when_using_the_context_budget_then_an_idle_worker_still_has_the_lower_limit()
{
    let read = |name: &str| {
        if name.ends_with("/memory.max") {
            Some((384 * MIB).to_string())
        } else {
            input(name)
        }
    };
    assert!(group::read_usage(&read, Some(worker().for_context())).is_ok());
    assert!(group::read_usage(&read, Some(worker())).is_err());
}

#[test]
fn given_a_context_budget_exceeded_when_checking_the_scope_then_it_is_rejected() {
    let read = |name: &str| {
        if name.ends_with("/memory.max") {
            Some((384 * MIB + 1).to_string())
        } else {
            input(name)
        }
    };
    assert!(group::read_usage(&read, Some(worker().for_context())).is_err());
}
