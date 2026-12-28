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

fn stdin(args: &[&str], bytes: &[u8]) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_hc-guard"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn given_a_private_incomplete_selector_when_inspecting_then_diagnostics_do_not_echo_it() {
    let output = stdin(&["inspect", "--stdin"], b"GPU-12345678");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("InvalidSelector"));
    assert!(!error.contains("12345678"));
}

#[test]
fn given_an_incomplete_attempt_when_bypassing_the_parent_then_no_query_is_possible() {
    let output = stdin(&["--idle-child"], &[1, 2, 3]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn given_a_private_selector_as_argument_when_inspecting_then_argument_mode_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_hc-guard"))
        .args(["inspect", "GPU-12345678"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(
        !String::from_utf8(output.stderr)
            .unwrap()
            .contains("12345678")
    );
}

#[test]
fn given_a_missing_package_when_loading_then_fail_before_contacting_the_driver() {
    let output = Command::new(env!("CARGO_BIN_EXE_hc-guard"))
        .args(["load", "/dev/null/missing"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let reason = String::from_utf8(output.stderr).unwrap();
    assert!(reason.contains("File"));
    assert!(!reason.contains("/dev/null"));
}

#[test]
fn given_a_forged_attempt_outside_its_scope_when_reading_then_the_child_never_emits_a_reply() {
    let output = stdin(&["--idle-child"], &[0xff; 24]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn given_an_empty_selector_when_the_package_is_valid_then_no_implicit_device_is_allowed() {
    let package =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    let output = stdin(&["load", package.to_str().unwrap(), "--stdin"], b"");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("InvalidSelector")
    );
}

#[test]
fn given_excess_record_count_when_qualifying_then_the_limit_blocks_before_files_and_driver() {
    let result = stdin(&["abi", "/dev/null", "34", "64", "zero"], b"");
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stderr).unwrap().contains("Count"));
}

#[test]
fn given_an_unsupported_block_when_qualifying_then_the_context_is_not_created() {
    let result = stdin(&["abi", "/dev/null", "32", "63", "max"], b"");
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stderr).unwrap().contains("Block"));
}

#[test]
fn given_an_excess_dispatch_when_parsed_then_no_filename_or_device_is_required() {
    let o = stdin(&["dispatch", "/dev/null/absent", "1026", "64"], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert!(String::from_utf8(o.stderr).unwrap().contains("Count"));
}

#[test]
fn given_no_rows_when_measuring_then_the_refusal_needs_no_files_or_device() {
    let o = stdin(&["memory", "/dev/null/absent", "0", "64"], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert!(String::from_utf8(o.stderr).unwrap().contains("Count"));
}

#[test]
fn given_an_unknown_option_when_measuring_then_the_command_shows_its_syntax() {
    let o = stdin(&["memory", "/dev/null/absent", "5", "64", "--x"], &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    let help = "hc-guard memory DIR LINHAS BLOCO [--reader] [--stdin]";
    assert!(String::from_utf8(o.stderr).unwrap().contains(help));
}

#[test]
fn given_an_empty_selector_when_measuring_then_no_implicit_device_is_allowed() {
    let package =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    let o = stdin(
        &["memory", package.to_str().unwrap(), "5", "64", "--stdin"],
        b"",
    );
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert!(
        String::from_utf8(o.stderr)
            .unwrap()
            .contains("InvalidSelector")
    );
}

#[test]
fn given_an_empty_fault_control_when_requested_then_no_launch_can_be_forged() {
    let o = stdin(
        &[
            "dispatch",
            "/dev/null/absent",
            "0",
            "64",
            "--inject",
            "sync",
        ],
        &[],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    assert!(String::from_utf8(o.stderr).unwrap().contains("dispatch"));
}
