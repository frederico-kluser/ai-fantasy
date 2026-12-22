//! No real pressure, system clock, graphics driver, cgroup or physical memory load.

use hermeneutic_driver::capacity::{
    Available, Cause, Decision, Event, Footprint, GIB, MIB, Monitor, Order, Pressure, Sample,
};

fn sample(us: u64, ram: u64) -> Sample {
    Sample {
        at_us: us,
        free: Available {
            ram,
            device: 6100 * MIB,
            disk: 15 * GIB,
        },
        used: Footprint {
            device: 400 * MIB,
            ..Footprint::default()
        },
        pressure: Pressure::default(),
    }
}

fn need() -> Footprint {
    Footprint {
        rss: 128 * MIB,
        pinned: 0,
        device: 512 * MIB,
        buffers: 16 * MIB,
        disk: 2 * GIB,
    }
}

fn primed() -> Monitor {
    let mut gate = Monitor::new(41);
    let _ = gate.step(0, Some(sample(0, 15 * GIB)), Order::Observe);
    gate
}

fn admit(s: Sample, demand: Footprint) -> Event {
    primed().step(s.at_us, Some(s), Order::Begin(demand))
}

fn active() -> Monitor {
    let mut gate = primed();
    let event = gate.step(
        100_000,
        Some(sample(100_000, 12 * GIB)),
        Order::Begin(need()),
    );
    assert_eq!(event.decision, Decision::Admit);
    gate
}

fn observe(gate: &mut Monitor, us: u64, ram: u64) -> Event {
    gate.step(us, Some(sample(us, ram)), Order::Observe)
}

fn stalled(us: u64, host_us: u64, group_us: u64) -> Sample {
    let mut s = sample(us, 15 * GIB);
    s.pressure = Pressure {
        system_us: host_us,
        group_us,
        oom: false,
    };
    s
}

#[test]
fn given_a_cold_monitor_when_starting_then_a_baseline_is_required() {
    let mut gate = Monitor::new(41);
    let event = gate.step(0, Some(sample(0, 12 * GIB)), Order::Begin(need()));

    assert_eq!(event.decision, Decision::Refuse(Cause::Baseline));
    assert!(!event.permits_growth());
}

#[test]
fn given_twelve_gib_when_admitting_then_only_the_reserved_peak_is_authorized() {
    let event = admit(sample(100_000, 12 * GIB), need());

    assert_eq!(
        event,
        Event {
            at_us: 100_000,
            attempt: 1,
            confirmed: 41,
            decision: Decision::Admit
        }
    );
    assert!(event.permits_growth());
}

#[test]
fn given_ten_gib_when_monitoring_then_admission_closes_immediately() {
    let event = observe(&mut active(), 200_000, 10 * GIB);

    assert_eq!(event.decision, Decision::Retreat(Cause::Ram));
    assert!(!event.permits_growth());
    assert_eq!(event.confirmed, 41);
}

#[test]
fn given_six_gib_when_monitoring_then_a_retreat_preserves_the_safe_point() {
    let event = observe(&mut active(), 200_000, 6 * GIB);

    assert_eq!(event.decision, Decision::Retreat(Cause::Ram));
    assert!(!event.permits_growth());
    assert_eq!(event.confirmed, 41);
}

#[test]
fn given_five_gib_when_monitoring_then_the_same_sample_interrupts() {
    let event = observe(&mut active(), 200_000, 5 * GIB);

    assert_eq!(event.decision, Decision::Interrupt(Cause::Ram));
    assert_eq!(event.at_us, 200_000);
    assert!(!event.permits_growth());
}

#[test]
fn given_a_projected_ten_gib_when_starting_then_even_the_first_allocation_is_blocked() {
    let event = admit(sample(1, 10 * GIB + need().rss), need());

    assert_eq!(event.decision, Decision::Retreat(Cause::Ram));
    assert_eq!(event.attempt, 0);
}

#[test]
fn given_one_byte_of_extra_headroom_when_starting_then_the_strict_boundary_passes() {
    assert!(admit(sample(1, 10 * GIB + need().rss + 1), need()).permits_growth());
}

#[test]
fn given_a_resident_group_at_capacity_when_promising_one_byte_then_growth_is_blocked() {
    let mut data = sample(1, 15 * GIB);
    data.used.rss = 4 * GIB;
    let demand = Footprint { rss: 1, ..need() };

    assert_eq!(admit(data, demand).decision, Decision::Retreat(Cause::Rss));
}

#[test]
fn given_a_group_over_the_cap_when_running_then_work_is_cancelled() {
    let mut s = sample(200_000, 15 * GIB);
    s.used.rss = 4 * GIB + 1;
    let event = active().step(200_000, Some(s), Order::Observe);

    assert_eq!(event.decision, Decision::Interrupt(Cause::Rss));
}

#[test]
fn given_the_pinned_subset_when_at_both_limits_then_the_subset_is_not_added_twice() {
    let demand = Footprint {
        rss: 4 * GIB,
        pinned: 256 * MIB,
        ..need()
    };

    assert!(admit(sample(1, 15 * GIB), demand).permits_growth());
}

#[test]
fn given_excessive_pinned_memory_when_starting_then_no_allocation_is_allowed() {
    let demand = Footprint {
        rss: 512 * MIB,
        pinned: 256 * MIB + 1,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 15 * GIB), demand).decision,
        Decision::Retreat(Cause::Pinned)
    );
}

#[test]
fn given_unaccounted_pinned_bytes_when_starting_then_the_budget_is_invalid() {
    let demand = Footprint {
        pinned: need().rss + 1,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 15 * GIB), demand).decision,
        Decision::Interrupt(Cause::Invalid)
    );
}

#[test]
fn given_the_published_device_example_when_4052_mib_are_requested_then_the_floor_is_respected() {
    let demand = Footprint {
        device: 4052 * MIB,
        ..need()
    };

    assert!(admit(sample(1, 12 * GIB), demand).permits_growth());
}

#[test]
fn given_the_published_device_example_when_4053_mib_are_requested_then_growth_is_blocked() {
    let demand = Footprint {
        device: 4053 * MIB,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 12 * GIB), demand).decision,
        Decision::Retreat(Cause::Headroom)
    );
}

#[test]
fn given_enough_free_vram_when_group_usage_would_exceed_the_limit_then_the_group_cap_still_applies()
{
    let mut s = sample(1, 12 * GIB);
    s.free.device = 8 * GIB;
    let demand = Footprint {
        device: 4720 * MIB + 1,
        ..need()
    };

    assert_eq!(admit(s, demand).decision, Decision::Retreat(Cause::Device));
}

#[test]
fn given_a_probe_above_sixteen_mib_when_admitting_then_a_large_gpu_does_not_override_the_limit() {
    let demand = Footprint {
        buffers: 16 * MIB + 1,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 12 * GIB), demand).decision,
        Decision::Retreat(Cause::Probe)
    );
}

#[test]
fn given_probe_bytes_missing_from_total_vram_when_checked_then_the_request_is_invalid() {
    let demand = Footprint {
        device: 1,
        buffers: 2,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 12 * GIB), demand).decision,
        Decision::Interrupt(Cause::Invalid)
    );
}

#[test]
fn given_exactly_ten_gib_remaining_on_disk_when_publishing_then_the_floor_passes() {
    assert!(
        admit(
            sample(1, 12 * GIB),
            Footprint {
                disk: 5 * GIB,
                ..need()
            }
        )
        .permits_growth()
    );
}

#[test]
fn given_insufficient_disk_when_publishing_then_the_previous_generation_is_retained() {
    let demand = Footprint {
        disk: 5 * GIB + 1,
        ..need()
    };
    let event = admit(sample(1, 12 * GIB), demand);

    assert_eq!(event.decision, Decision::Retreat(Cause::Disk));
    assert_eq!(event.confirmed, 41);
}

#[test]
fn given_an_overflow_when_counting_a_peak_then_the_monitor_fails_closed() {
    let demand = Footprint {
        device: u64::MAX,
        ..need()
    };

    assert_eq!(
        admit(sample(1, 15 * GIB), demand).decision,
        Decision::Interrupt(Cause::Overflow)
    );
}

#[test]
fn given_a_pending_reservation_when_growing_then_outstanding_promises_are_counted() {
    let more = Footprint {
        device: 3541 * MIB,
        ..Footprint::default()
    };
    let event = active().step(
        200_000,
        Some(sample(200_000, 12 * GIB)),
        Order::Grow(1, more),
    );

    assert_eq!(event.decision, Decision::Retreat(Cause::Headroom));
    assert!(!event.permits_growth());
}

#[test]
fn given_an_active_attempt_when_growing_inside_the_budget_then_a_new_permit_is_issued() {
    let more = Footprint {
        device: MIB,
        ..Footprint::default()
    };
    let event = active().step(
        200_000,
        Some(sample(200_000, 12 * GIB)),
        Order::Grow(1, more),
    );

    assert_eq!(event.decision, Decision::Reserve);
    assert!(event.permits_growth());
}

#[test]
fn given_a_retreat_when_capacity_returns_then_fresh_readings_alone_never_restart() {
    let mut gate = active();
    let stop = observe(&mut gate, 200_000, 10 * GIB);
    let retry = gate.step(
        300_000,
        Some(sample(300_000, 15 * GIB)),
        Order::Begin(need()),
    );
    gate.released(1).unwrap();
    let healthy = observe(&mut gate, 400_000, 15 * GIB);
    let go = gate.step(
        500_000,
        Some(sample(500_000, 15 * GIB)),
        Order::Begin(need()),
    );

    assert_eq!(retry.decision, Decision::Refuse(Cause::Release));
    assert_eq!(healthy.decision, Decision::Idle);
    assert_eq!(go.decision, Decision::Admit);
    assert_eq!((stop.attempt, go.attempt), (1, 2));
    assert!(stop.at_us < go.at_us);
    assert_eq!(go.confirmed, 41);
}

#[test]
fn given_a_recovered_attempt_when_an_old_message_arrives_then_it_cannot_grow_the_budget() {
    let mut gate = active();
    observe(&mut gate, 200_000, 10 * GIB);
    gate.released(1).unwrap();
    observe(&mut gate, 300_000, 15 * GIB);
    let _ = gate.step(
        400_000,
        Some(sample(400_000, 15 * GIB)),
        Order::Begin(need()),
    );
    let stale = gate.step(
        500_000,
        Some(sample(500_000, 15 * GIB)),
        Order::Grow(1, need()),
    );

    assert_eq!(stale.decision, Decision::Refuse(Cause::Order));
}

#[test]
fn given_an_active_attempt_when_another_caller_tries_release_then_ownership_is_preserved() {
    assert_eq!(active().released(1), Err(Cause::Order));
}

#[test]
fn given_a_confirmed_revision_when_the_next_publication_hits_pressure_then_the_last_revision_wins()
{
    let mut gate = active();
    let first = gate.step(
        200_000,
        Some(sample(200_000, 12 * GIB)),
        Order::Confirm(1, 42),
    );
    let stop = gate.step(
        300_000,
        Some(sample(300_000, 5 * GIB)),
        Order::Confirm(1, 43),
    );

    assert_eq!(first.decision, Decision::Confirm);
    assert_eq!(stop.decision, Decision::Interrupt(Cause::Ram));
    assert_eq!(stop.confirmed, 42);
}

#[test]
fn given_telemetry_loss_when_a_reservation_is_requested_then_the_previous_reading_is_not_reused() {
    let event = active().step(150_000, None, Order::Grow(1, need()));

    assert_eq!(event.decision, Decision::Interrupt(Cause::Missing));
    assert!(!event.permits_growth());
}

#[test]
fn given_a_stale_sensor_when_a_new_order_arrives_then_it_is_rejected() {
    let event = active().step(
        400_001,
        Some(sample(150_000, 15 * GIB)),
        Order::Grow(1, need()),
    );

    assert_eq!(event.decision, Decision::Interrupt(Cause::Stale));
}

#[test]
fn given_a_sampling_gap_when_fresh_values_return_then_the_gap_itself_is_unsafe() {
    assert_eq!(
        observe(&mut active(), 350_001, 15 * GIB).decision,
        Decision::Interrupt(Cause::Stale)
    );
}

#[test]
fn given_a_repeated_sample_when_requesting_more_then_the_old_observation_cannot_be_reused() {
    assert_eq!(
        observe(&mut active(), 100_000, 15 * GIB).decision,
        Decision::Interrupt(Cause::Clock)
    );
}

#[test]
fn given_a_future_observation_when_checking_the_age_then_clock_wrap_is_refused() {
    let event = active().step(150_000, Some(sample(150_001, 15 * GIB)), Order::Observe);

    assert_eq!(event.decision, Decision::Interrupt(Cause::Clock));
}

#[test]
fn given_fifteen_gib_when_full_system_stall_reaches_fifty_ms_then_interrupt_in_this_poll() {
    let event = active().step(200_000, Some(stalled(200_000, 50_000, 0)), Order::Observe);

    assert_eq!(event.decision, Decision::Interrupt(Cause::SystemPressure));
    assert_eq!(event.at_us, 200_000);
    assert!(!event.permits_growth());
}

#[test]
fn given_group_stall_when_the_system_is_healthy_then_interrupt_in_this_poll() {
    let event = active().step(200_000, Some(stalled(200_000, 0, 50_000)), Order::Observe);

    assert_eq!(event.decision, Decision::Interrupt(Cause::GroupPressure));
}

#[test]
fn given_split_stalls_when_their_total_reaches_the_limit_then_short_polls_do_not_hide_them() {
    let mut gate = active();
    let first = gate.step(175_000, Some(stalled(175_000, 29_999, 0)), Order::Observe);
    let second = gate.step(250_000, Some(stalled(250_000, 50_000, 0)), Order::Observe);

    assert_eq!(first.decision, Decision::Monitor);
    assert_eq!(second.decision, Decision::Interrupt(Cause::SystemPressure));
}

#[test]
fn given_stalls_outside_the_window_when_another_increment_arrives_then_only_recent_time_counts() {
    let mut gate = active();
    let _ = gate.step(200_000, Some(stalled(200_000, 49_999, 0)), Order::Observe);
    let _ = gate.step(350_000, Some(stalled(350_000, 49_999, 0)), Order::Observe);
    let event = gate.step(450_000, Some(stalled(450_000, 50_001, 0)), Order::Observe);

    assert_eq!(event.decision, Decision::Monitor);
}

#[test]
fn given_a_decreasing_counter_when_monitoring_then_a_reset_is_unsafe() {
    let mut gate = active();
    let _ = gate.step(175_000, Some(stalled(175_000, 1, 0)), Order::Observe);
    let next = observe(&mut gate, 200_000, 15 * GIB);

    assert_eq!(next.decision, Decision::Interrupt(Cause::Counter));
}

#[test]
fn given_a_group_oom_event_when_ram_is_available_then_immediate_cancellation_wins() {
    let mut s = sample(200_000, 15 * GIB);
    s.pressure.oom = true;

    assert_eq!(
        active().step(200_000, Some(s), Order::Observe).decision,
        Decision::Interrupt(Cause::Oom)
    );
}

#[test]
fn given_a_sample_started_before_admission_when_growing_then_the_pre_admission_reading_is_rejected()
{
    let mut monitor = primed();
    let first = monitor.step(
        150_000,
        Some(sample(100_000, 15 * GIB)),
        Order::Begin(need()),
    );
    let next = monitor.step(
        160_000,
        Some(sample(110_000, 15 * GIB)),
        Order::Grow(1, Footprint::default()),
    );

    assert_eq!(first.decision, Decision::Admit);
    assert_eq!(next.decision, Decision::Interrupt(Cause::Clock));
    assert!(!next.permits_growth());
}

#[test]
fn given_a_stop_when_an_old_sample_is_delivered_after_release_then_it_cannot_prime_recovery() {
    let mut monitor = active();
    let _ = monitor.step(200_000, Some(sample(200_000, 15 * GIB)), Order::Pause(1));
    monitor.released(1).unwrap();
    let stale = monitor.step(210_000, Some(sample(180_000, 15 * GIB)), Order::Observe);
    let request = monitor.step(
        240_000,
        Some(sample(240_000, 15 * GIB)),
        Order::Begin(need()),
    );

    assert_eq!(stale.decision, Decision::Interrupt(Cause::Clock));
    assert_eq!(request.decision, Decision::Refuse(Cause::Baseline));
}

#[test]
fn given_an_explicit_pause_when_waiting_for_release_then_only_the_matching_identity_is_accepted() {
    let mut monitor = active();
    let _ = monitor.step(200_000, Some(sample(200_000, 15 * GIB)), Order::Pause(1));

    assert_eq!(monitor.released(2), Err(Cause::Order));
    assert!(monitor.released(1).is_ok());
}

#[test]
fn given_a_commit_for_an_older_revision_when_active_then_it_cannot_replace_the_checkpoint() {
    let event = active().step(
        200_000,
        Some(sample(200_000, 15 * GIB)),
        Order::Confirm(1, 40),
    );

    assert_eq!(event.decision, Decision::Refuse(Cause::Order));
    assert_eq!(event.confirmed, 41);
}

#[test]
fn given_a_higher_cumulative_pressure_when_the_last_increment_is_small_then_the_whole_window_counts()
 {
    let mut monitor = active();
    let _ = monitor.step(200_000, Some(stalled(200_000, 0, 49_999)), Order::Observe);
    let stop = monitor.step(
        300_000,
        Some(stalled(300_000, 0, 50_000)),
        Order::Grow(1, Footprint::default()),
    );

    assert_eq!(stop.decision, Decision::Interrupt(Cause::GroupPressure));
}
