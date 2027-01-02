//! The distributed worker accepts only the isolated, bounded Metal pipe.
use std::process::Command;

fn check(args: &[&str], code: i32) {
    let output = Command::new(env!("CARGO_BIN_EXE_hc-play"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code));
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn given_diagnostic_or_authoring_commands_when_starting_then_refuse_without_a_worker() {
    check(&[], 2);
    check(&["metal"], 2);
    check(&["inspect"], 2);
    check(&["dispatch"], 2);
    check(&["metal-memory", "1", "64"], 2);
    check(&["metal-arenas", "128"], 2);
    check(&["load", "untrusted"], 2);
    check(&["simulate", "1", "64"], 2);
    check(&["--metal-worker", "extra"], 2);
    check(&["--metal-worker", "--metal-worker"], 2);
}

#[test]
fn given_an_empty_pipe_when_requested_by_the_supervisor_then_close_without_device_output() {
    check(&["--metal-worker"], 1);
}
