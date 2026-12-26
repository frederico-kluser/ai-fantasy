//! The gate must inspect resolved Cargo graphs, even after lockfiles are renewed.

mod support;

use support::Workspace;

const TOOL: &str = "xtask = { path = \"../../xtask\" }\n";
const HOST: &str = "x86_64-unknown-linux-gnu";
const DEVICE: &str = "nvptx64-nvidia-cuda";

#[test]
fn given_two_clean_roots_when_resolved_then_their_normalized_inventories_match() {
    let a = Workspace::new().run(&["graph"]);
    let b = Workspace::new().run(&["graph"]);

    assert!(a.status.success(), "{a:?}");
    assert!(b.status.success(), "{b:?}");
    assert!(!a.stdout.is_empty());
    assert_eq!(a.stdout, b.stdout);
}

#[test]
fn given_test_tooling_when_added_to_the_product_then_the_host_graph_is_rejected() {
    let root = Workspace::new();
    root.edit(
        "crates/engine/Cargo.toml",
        "[lints]",
        &format!("{TOOL}[lints]"),
    );

    root.reject(HOST);
}

#[test]
fn given_a_driver_when_added_to_kernels_then_the_device_graph_is_rejected() {
    let root = Workspace::new();
    let dependency = "adapter = { package = \"hermeneutic-driver\", path = \"../crates/driver\" }";
    root.edit(
        "kernels/Cargo.toml",
        "[dependencies]",
        &format!("[dependencies]\n{dependency}"),
    );

    root.reject(DEVICE);
}

#[test]
fn given_an_external_schema_manifest_when_the_device_build_moves_then_the_graph_is_rejected() {
    let root = Workspace::new();
    root.edit(
        "kernels/Cargo.toml",
        "package = \"hermeneutic-device-schema\", version = \"=0.0.0\", path = \"schema\"",
        "version = \"=0.0.0\", path = \"../crates/schema\"",
    );

    root.reject(DEVICE);
}

#[test]
fn given_a_dev_dependency_when_hidden_in_schema_then_it_is_rejected() {
    let root = Workspace::new();
    root.edit(
        "crates/schema/Cargo.toml",
        "[lints]",
        &format!("[dev-dependencies]\n{TOOL}[lints]"),
    );

    root.reject(HOST);
}

#[test]
fn given_a_windows_edge_when_inspected_on_linux_then_the_all_target_pass_rejects_it() {
    let root = Workspace::new();
    let deps = "[target.'cfg(target_os=\"windows\")'.dependencies]";
    root.edit(
        "crates/engine/Cargo.toml",
        "[lints]",
        &format!("{deps}\n{TOOL}[lints]"),
    );

    root.reject("all");
}

#[test]
fn given_an_unreviewed_license_when_resolved_then_the_graph_is_rejected() {
    let root = Workspace::new();
    root.edit(
        "xtask/Cargo.toml",
        "license.workspace = true",
        "license = \"Apache-2.0\"",
    );

    root.reject(HOST);
}

#[test]
fn given_a_different_version_when_locked_then_the_inventory_is_still_required() {
    let root = Workspace::new();
    root.edit(
        "xtask/Cargo.toml",
        "version.workspace = true",
        "version = \"0.0.1\"",
    );

    root.reject(HOST);
}

#[test]
fn given_a_wrong_command_when_called_then_the_exit_code_signals_invalid_use() {
    let result = Workspace::new().run(&["graph", "--unknown"]);

    assert_eq!(result.status.code(), Some(2));
}

#[test]
fn given_a_missing_device_lock_when_inspected_then_no_partial_report_is_emitted() {
    let root = Workspace::new();
    root.remove_device_lock();
    let result = root.run(&["graph"]);

    assert_eq!(result.status.code(), Some(1));
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("kernels/Cargo.toml")
    );
    assert!(result.stdout.is_empty());
    assert!(!root.device_lock_exists());
}
