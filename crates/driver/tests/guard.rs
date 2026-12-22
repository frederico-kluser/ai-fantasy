//! The probe only exposes bounded diagnostics. It cannot target arbitrary processes.

use std::process::Command;

#[test]
fn given_a_pid_argument_when_running_the_probe_then_it_is_refused() {
    let output = Command::new(env!("CARGO_BIN_EXE_hc-guard"))
        .args(["exercise", "1"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn given_a_closed_supervisor_pipe_when_running_the_idle_child_then_it_exits() {
    let output = Command::new(env!("CARGO_BIN_EXE_hc-guard"))
        .arg("--idle-child")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}
