//! Exact local diagnostics. These tests cannot contact the GPU.

use super::*;
use hermeneutic_driver::device::probe::{Difference, ProgramTime, Progress};

fn image() -> Image {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    Image::open(&root).unwrap()
}

fn parse(args: &[&str]) -> Result<Challenge, Invalid> {
    let words: Vec<_> = args.iter().map(OsString::from).collect();
    Challenge::parse(&words)
}

fn frame() -> Receipt {
    let mut bytes: Vec<_> = (0..2368)
        .map(|pos| ((pos * 113 + 115) % 256) as u8)
        .collect();
    for (i, word) in hermeneutic_schema::probe::LAYOUT.iter().enumerate() {
        bytes[64 + i * 4..68 + i * 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes[192] = 0;
    bytes[194..220].fill(0);
    bytes[1248] = 0;
    bytes[1250..1276].fill(0);
    bytes[1276..1278].copy_from_slice(&4096u16.to_le_bytes());
    Receipt {
        context_free: 5 << 30,
        module_free: 5 << 30,
        bytes,
        progress: Progress {
            created: 63,
            closed: 63,
            free: 5 << 30,
            submitted: true,
            confirmed: true,
            wall_us: 100,
            gpu_ns: 3200,
            ..Progress::default()
        },
    }
}

#[test]
fn given_a_bad_original_when_injecting_then_the_control_never_hides_an_actual_mismatch() {
    let case = parse(&["1", "64", "zero", "--inject", "version"]).unwrap();
    let mut data = frame();
    data.bytes[68] ^= 1;
    let mut out = vec![];
    assert_eq!(
        case.emit(image(), data, &mut out),
        Err(Rejection::Original(Difference::Layout(1)))
    );
    assert!(out.is_empty());
}

#[test]
fn given_a_valid_response_when_a_gap_is_changed_then_only_the_original_trace_is_logged() {
    let case = parse(&["1", "64", "zero", "--inject", "gap1"]).unwrap();
    let mut out = vec![];
    assert_eq!(
        case.emit(image(), frame(), &mut out),
        Err(Rejection::Control(Difference::Gap(1249)))
    );
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("injected=Some(1249)"));
    assert!(!text.contains("load=ok"));
}

#[test]
fn given_a_complete_frame_when_checking_then_report_the_readback_and_completed_launch() {
    let case = parse(&["1", "64", "zero"]).unwrap();
    let mut out = vec![];
    case.emit(image(), frame(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("readback="));
    assert!(text.contains("confirmed=true"));
    assert!(text.ends_with("launches=1 live=0\n"));
}

#[test]
fn given_load_only_when_checking_then_no_diagnostic_bytes_are_required() {
    let mut out = vec![];
    Challenge::default()
        .emit(image(), loaded(), &mut out)
        .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.starts_with("load=ok"));
    assert!(text.ends_with("launches=0 live=0\n"));
}

#[test]
fn given_a_full_output_when_sending_then_no_success_can_be_acknowledged() {
    let case = parse(&["1", "64", "zero"]).unwrap();
    assert_eq!(
        case.emit(image(), frame(), &mut [0; 1][..]),
        Err(Rejection::Output)
    );
    assert_eq!(
        Challenge::default().emit(image(), loaded(), &mut [0; 1][..]),
        Err(Rejection::Output)
    );
}

#[test]
fn given_the_last_unused_row_when_selected_then_the_injection_starts_at_that_row() {
    assert_eq!(
        parse(&["32", "256", "mixed", "--inject", "unused"])
            .unwrap()
            .damage,
        Some(2272)
    );
    assert!(parse(&["33", "128", "max", "--inject", "unused"]).is_err());
    assert!(parse(&["0", "64", "zero", "--inject", "prefix"]).is_err());
}

#[test]
fn given_malformed_inputs_when_parsing_then_no_arbitrary_case_is_run() {
    assert!(parse(&["1", "128", "alternating"]).is_ok());
    assert!(parse(&["+1", "64", "max"]).is_err());
    assert!(parse(&["0", "64", "untrusted"]).is_err());
    assert!(parse(&["1", "64", "mixed", "--inject", "99"]).is_err());
    assert!(parse(&["1", "64", "mixed", "5"]).is_err());
    assert!(parse(&["1", "64", "mixed", "--x", "version"]).is_err());
    assert!(parse(&["1", "64"]).is_err());
}

fn loaded() -> Receipt {
    Receipt {
        progress: Progress {
            created: 3,
            closed: 3,
            ..Progress::default()
        },
        ..Receipt::default()
    }
}

fn vector(args: &[&str]) -> Result<Challenge, Invalid> {
    let words: Vec<_> = args.iter().map(OsString::from).collect();
    Challenge::dispatch(&words)
}

#[test]
fn given_only_a_sync_control_when_parsing_then_other_actions_and_empty_controls_are_rejected() {
    assert!(
        vector(&["1", "64", "--inject", "sync"])
            .unwrap()
            .job
            .inject_sync()
    );
    assert!(vector(&["0", "64", "--inject", "sync"]).is_err());
    assert!(vector(&["1", "64", "--inject", "version"]).is_err());
    assert!(vector(&["1", "64", "extra"]).is_err());
    assert!(vector(&["1"]).is_err());
    assert!(vector(&["1026", "256"]).is_err());
}

#[test]
fn given_a_zero_dispatch_when_reporting_then_the_right_entry_and_actual_balance_are_required() {
    let job = vector(&["0", "128"]).unwrap();
    let mut out = vec![];
    job.emit(image(), loaded(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("entry=hc_dispatch_v1"));
    assert!(text.contains("grid=0 block=128"));
    assert!(text.contains("created=3 closed=3"));
    assert!(text.ends_with("launches=0 live=0\n"));
    assert!(!text.contains("readback="));
    assert!(
        job.emit(image(), Receipt::default(), &mut Vec::new())
            .is_err()
    );
}

#[test]
fn given_a_post_submit_failure_when_reporting_then_the_trace_binds_the_entry_and_preserves_cleanup()
{
    use hermeneutic_driver::device::link::{Fault, Stage};
    let challenge = vector(&["33", "64", "--inject", "sync"]).unwrap();
    let fault = Fault {
        step: Stage::InjectedWait,
        code: -8,
        cleanup: [0; 3],
        progress: Progress {
            free: 5 << 30,
            submitted: true,
            fallback: true,
            created: 63,
            closed: 63,
            ..Progress::default()
        },
    };
    let mut bytes = vec![];
    challenge.abort(&mut bytes, image(), fault).unwrap();
    let message = String::from_utf8(bytes).unwrap();
    assert!(message.contains(image().digest()));
    assert!(message.contains("entry=hc_dispatch_v1"));
    assert!(message.contains("stage=InjectedWait code=-8"));
    assert!(message.contains("fallback=true sync_control=true"));
    assert!(message.contains("submitted=true confirmed=false"));
    assert!(message.contains("live=0"));
    assert!(!message.contains("load=ok"));
    assert!(!message.contains("readback="));
}

#[test]
fn given_a_sequence_when_counted_then_the_receipt_shows_every_launch_and_never_invents_one() {
    let single = Progress {
        submitted: true,
        ..Progress::default()
    };
    let sequence = Progress {
        program: ProgramTime {
            launches: 3,
            ..ProgramTime::default()
        },
        ..single
    };

    let counts = [Progress::default(), single, sequence].map(|p| launches(&p));
    assert_eq!(counts, [0, 1, 3]);
}

#[test]
fn given_capacity_when_the_output_budget_shrinks_then_report_the_first_unavailable_byte() {
    use hermeneutic_driver::device::probe::Probe;
    let trial = Challenge::new(Job::Memory(Probe::capacity(64, 64, 64, 5).unwrap()));
    let fault = Fault {
        step: Stage::InjectedCapacity,
        code: -605,
        cleanup: [0; 3],
        progress: Progress {
            program: ProgramTime {
                launches: 1,
                ..ProgramTime::default()
            },
            ..frame().progress
        },
    };
    let mut bytes = vec![];
    trial.abort(&mut bytes, image(), fault).unwrap();
    let message = String::from_utf8(bytes).unwrap();
    assert!(message.contains(
        "capacity_control=pressure requested_bytes=256 available_bytes=255 launches=1 emitted=0"
    ));
    assert!(
        message.contains("abort stage=InjectedCapacity code=-605 cleanup=[0, 0, 0] published=0")
    );
    assert!(!message.contains("load=ok"));
}
