//! Parent-side interruption checks. Each ACK comes from a verified HCPR snapshot.
use hermeneutic_memory::{
    pressure::{Case, Reason, Report, Supervisor},
    publication,
};

#[path = "../src/publication/vectors.rs"]
mod vectors;

fn through(case: Case, last: u32) -> Supervisor {
    let mut parent = Supervisor::new(case);
    for words in &vectors::reference(128)[..last as usize] {
        let event = words[9];
        let at = u64::from(event) * 100;
        assert_eq!(parent.grant(event, at), Ok(true));
        publication::verify_step(128, event as usize - 1, words).unwrap();
        let root = words[10];
        let revision = words[24 + 8 * root as usize];
        parent.ack(event, root, revision, at + 50).unwrap();
    }
    parent
}

fn stalled() -> Supervisor {
    let mut parent = through(Case::Frozen, 46);
    assert_eq!(parent.grant(47, 4700), Ok(true));
    parent.freeze(4750).unwrap();
    parent
}

fn interrupted(report: Report, event: u32, reason: Reason) {
    assert_eq!((report.root, report.revision), (1, 2));
    assert_eq!(report.confirmed, event);
    assert_eq!(report.ack_us, Some(u64::from(event) * 100 + 50));
    assert_eq!(report.reason, Some(reason));
    assert_eq!(report.max_us, 50);
    assert_eq!(report.verify(), Ok(()));
}

#[test]
fn given_device_pressure_when_requesting_47_then_retain_revision_two_and_never_emit_again() {
    let mut parent = through(Case::Vram, 46);
    assert_eq!(parent.grant(47, 4700), Ok(false));
    assert_eq!(parent.grant(47, 4740), Ok(false));
    assert_eq!(parent.report().stop_us, Some(4700));
    assert!(parent.report().verify().is_err());
    let report = parent.finish(4800, false).unwrap();
    assert_eq!((report.sent, report.denied), (46, 1));
    assert_eq!(report.exit_us, Some(4800));
    interrupted(report, 46, Reason::Vram);
}

#[test]
fn given_a_frozen_worker_when_reaped_at_the_deadline_then_47_remains_unconfirmed() {
    let mut parent = stalled();
    assert_eq!(parent.grant(48, 4800), Ok(false));
    let report = parent.finish(504750, true).unwrap();
    assert_eq!((report.grant_us, report.stop_us), (4700, Some(4750)));
    assert_eq!((report.sent, report.confirmed), (47, 46));
    assert_eq!(report.exit_us, Some(504750));
    assert!(report.killed);
    interrupted(report, 46, Reason::Frozen);
}

#[test]
fn given_oscillating_ram_when_all_four_readings_arrive_then_recovery_requires_a_new_attempt() {
    let mut parent = through(Case::Ram, 47);
    assert_eq!(parent.grant(48, 4800), Ok(false));
    assert_eq!(parent.grant(48, 4810), Ok(false));
    let report = parent.finish(4900, false).unwrap();
    assert_eq!((report.sent, report.denied), (47, 4));
    interrupted(report, 47, Reason::Ram);
    let clean = through(Case::Control, 64).finish(1_000_000, false).unwrap();
    assert_eq!((clean.root, clean.revision), (2, 3));
    assert_eq!(clean.stop_us, None);
    assert_eq!(clean.verify(), Ok(()));
}

#[test]
fn given_a_pending_commit_when_granted_then_only_the_matching_ack_advances_the_root() {
    let mut parent = through(Case::Control, 38);
    assert_eq!(parent.grant(39, 3900), Ok(true));
    assert_eq!((parent.report().root, parent.report().revision), (0, 1));
    parent.ack(39, 1, 2, 3950).unwrap();
    assert_eq!((parent.report().root, parent.report().revision), (1, 2));
    let mut parent = through(Case::Control, 47);
    assert_eq!(parent.grant(48, 4800), Ok(true));
    assert_eq!((parent.report().root, parent.report().revision), (1, 2));
    parent.ack(48, 2, 3, 4850).unwrap();
    assert_eq!((parent.report().root, parent.report().revision), (2, 3));
}

#[test]
fn given_a_lost_monitor_when_stopping_then_never_acknowledge_a_pending_commit() {
    let mut parent = through(Case::Control, 47);
    assert_eq!(parent.grant(48, 4800), Ok(true));
    parent.stop(4820).unwrap();
    assert!(parent.ack(48, 2, 3, 4830).is_err());
    assert_ne!(parent.grant(49, 4900), Ok(true));
    assert!(parent.finish(5000, true).is_err());
    assert_eq!(parent.report().stop_us, Some(4820));
    assert_eq!(parent.report().exit_us, Some(5000));
    assert_eq!(parent.report().revision, 2);
}

#[test]
fn given_an_unconfirmed_event_when_a_second_is_requested_then_latch_the_failure() {
    let mut parent = through(Case::Control, 46);
    assert_eq!(parent.grant(47, 4700), Ok(true));
    assert!(parent.grant(48, 4800).is_err());
    assert!(parent.ack(47, 1, 2, 4810).is_err());
    assert_ne!(parent.grant(48, 4900), Ok(true));
    assert_eq!(parent.report().confirmed, 46);
}

#[test]
fn given_a_frozen_case_when_the_ack_is_invented_then_invalidate_the_trial() {
    let mut parent = through(Case::Frozen, 46);
    assert_eq!(parent.grant(47, 4700), Ok(true));
    assert!(parent.ack(47, 1, 2, 4740).is_err());
    assert!(parent.freeze(4750).is_err());
    assert!(parent.finish(4800, true).is_err());
    assert_eq!(parent.report().confirmed, 46);
    let mut marked = stalled();
    assert!(marked.ack(47, 1, 2, 4760).is_err());
    assert!(marked.finish(4800, true).is_err());
}

#[test]
fn given_a_wrong_root_or_revision_when_acknowledging_then_keep_the_prior_pair() {
    let mut parent = through(Case::Control, 47);
    parent.grant(48, 4800).unwrap();
    assert!(parent.ack(48, 1, 3, 4850).is_err());
    assert_eq!((parent.report().root, parent.report().revision), (1, 2));
    let mut parent = through(Case::Control, 47);
    parent.grant(48, 4800).unwrap();
    assert!(parent.ack(48, 2, 2, 4850).is_err());
    assert_eq!(parent.report().confirmed, 47);
}

#[test]
fn given_out_of_order_or_duplicate_signals_when_received_then_never_reopen_the_gate() {
    assert!(through(Case::Control, 0).grant(0, 10).is_err());
    assert!(through(Case::Control, 0).grant(2, 10).is_err());
    assert!(through(Case::Control, 1).ack(1, 0, 1, 200).is_err());
    let mut parent = through(Case::Control, 1);
    parent.grant(2, 200).unwrap();
    assert!(parent.ack(3, 0, 1, 250).is_err());
    assert_ne!(parent.grant(2, 300), Ok(true));
    assert_ne!(through(Case::Control, 64).grant(65, 6500), Ok(true));
}

#[test]
fn given_a_delayed_ack_or_marker_when_one_microsecond_late_then_fail_without_advancing() {
    let mut parent = through(Case::Control, 0);
    parent.grant(1, 10).unwrap();
    assert_eq!(parent.ack(1, 0, 1, 100010), Ok(()));
    parent.grant(2, 100020).unwrap();
    assert!(parent.ack(2, 0, 1, 200021).is_err());
    assert_eq!(parent.report().confirmed, 1);
    let mut parent = through(Case::Frozen, 46);
    parent.grant(47, 4700).unwrap();
    assert!(parent.freeze(104701).is_err());
    assert!(parent.finish(104702, true).is_err());
}

#[test]
fn given_missing_or_late_exit_when_finishing_then_refuse_premature_success() {
    assert!(stalled().finish(4751, false).is_err());
    assert!(stalled().finish(504751, true).is_err());
    assert!(through(Case::Control, 63).finish(6400, false).is_err());
    assert!(through(Case::Control, 64).finish(6500, true).is_err());
    assert!(through(Case::Ram, 47).finish(4800, false).is_err());
    let mut parent = stalled();
    parent.finish(4800, true).unwrap();
    assert!(parent.finish(4801, true).is_err());
}

#[test]
fn given_an_inconsistent_clock_when_recording_an_observation_then_never_backdate_the_ack() {
    let mut parent = through(Case::Control, 1);
    assert!(parent.grant(2, 149).is_err());
    assert_eq!(parent.report().ack_us, Some(150));
    assert!(stalled().finish(4749, true).is_err());
    let mut parent = through(Case::Control, 0);
    parent.grant(1, u64::MAX).unwrap();
    assert!(parent.ack(1, 0, 1, 0).is_err());
}

fn rejected(report: Report) {
    assert!(report.verify().is_err());
}

#[test]
fn given_an_altered_report_when_reviewed_then_reject_each_inconsistent_field() {
    let valid = stalled().finish(5000, true).unwrap();
    rejected(Report {
        confirmed: 47,
        ..valid
    });
    rejected(Report { sent: 48, ..valid });
    rejected(Report {
        ack_us: Some(4701),
        ..valid
    });
    rejected(Report {
        grant_us: 4800,
        ..valid
    });
    rejected(Report {
        stop_us: None,
        ..valid
    });
    rejected(Report {
        exit_us: None,
        ..valid
    });
    rejected(Report {
        max_us: 100001,
        ..valid
    });
    rejected(Report {
        killed: false,
        ..valid
    });
    rejected(Report {
        revision: 3,
        ..valid
    });
    rejected(Report {
        reason: Some(Reason::Ram),
        ..valid
    });
}

#[test]
fn given_a_device_warning_when_reporting_then_identify_the_injected_reading_and_real_exit() {
    let mut parent = through(Case::Vram, 46);
    assert_eq!(parent.grant(47, 4700), Ok(false));
    let text = parent.finish(4800, false).unwrap().to_string();
    assert!(text.contains("sent=46 confirmed=46 pending=0 root=1 revision=2"));
    assert!(text.contains("grant_us=4600 ack_us=4650 max_us=50 stop_us=4700 exit_us=4800"));
    assert!(text.contains("injected_vram_bytes=2147483647"));
    assert!(!text.contains("injected_ram_bytes="));
}

#[test]
fn given_ram_recovery_when_reporting_then_show_all_four_readings_and_deny_all_attempts() {
    let mut parent = through(Case::Ram, 47);
    assert_eq!(parent.grant(48, 4800), Ok(false));
    let valid = parent.finish(5000, false).unwrap();
    let text = valid.to_string();
    assert!(text.contains("injected_ram_bytes=[10737418240,10737418241,10737418239,10737418241]"));
    rejected(Report { denied: 1, ..valid });
    rejected(Report {
        confirmed: 46,
        ..valid
    });
    rejected(Report { root: 0, ..valid });
    rejected(Report {
        exit_us: Some(504801),
        ..valid
    });
}

#[test]
fn given_a_late_exit_when_inspecting_the_failure_then_keep_the_real_exit_and_why_it_failed() {
    let mut parent = stalled();
    assert!(parent.finish(504751, true).is_err());
    let report = parent.report();
    assert!(report.error.is_some());
    assert_eq!(report.stop_us, Some(4750));
    assert_eq!(report.exit_us, Some(504751));
    assert_eq!(report.ack_us, Some(4650));
}

#[test]
fn given_a_real_stop_when_requesting_again_then_keep_the_first_time_without_fake_readings() {
    let mut parent = Supervisor::new(Case::Vram);
    parent.stop(7).unwrap();
    parent.stop(8).unwrap();
    assert_eq!(parent.grant(1, 10), Ok(false));
    let report = parent.report();
    assert_eq!(report.stop_us, Some(7));
    assert_eq!(report.reason, Some(Reason::External));
    assert_eq!(report.ack_us, None);
    assert_eq!(report.revision, 0);
    assert!(!report.to_string().contains("injected_"));
}

#[test]
fn given_an_early_duplicate_or_unrequested_stall_when_arriving_then_refuse_the_signal() {
    assert!(through(Case::Frozen, 46).freeze(4700).is_err());
    assert!(stalled().freeze(4800).is_err());
    let mut parent = through(Case::Control, 46);
    parent.grant(47, 4700).unwrap();
    assert!(parent.freeze(4750).is_err());
    assert_ne!(parent.grant(48, 4800), Ok(true));
}

#[test]
fn given_a_case_number_when_selecting_a_trial_then_require_the_closed_domain() {
    assert_eq!(Case::try_from(0u32), Ok(Case::Control));
    assert_eq!(Case::try_from(1u32), Ok(Case::Vram));
    assert_eq!(Case::try_from(2u32), Ok(Case::Frozen));
    assert_eq!(Case::try_from(3u32), Ok(Case::Ram));
    assert!(Case::try_from(4u32).is_err());
}
