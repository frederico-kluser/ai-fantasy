//! An isolated package may share only the six artifacts from its first build.
use super::*;
use crate::ptx::shared::{Dependencies, follow};
const ROOT: &str = "/build";
const KERNEL: &str = "hermeneutic_kernels";

fn command_line() -> String {
    let externals = [
        (
            "compiler_builtins",
            "compiler_builtins",
            "noprelude,nounused:",
        ),
        ("core", "core", "noprelude,nounused:"),
        ("hermeneutic-device-schema", "hermeneutic_schema", ""),
    ]
    .into_iter()
    .flat_map(|(unit, name, prefix)| {
        let dir = format!("{ROOT}/{TARGET}/release/build/{unit}/1234567890abcdef/out");
        let stem = format!("{dir}/lib{name}-1234567890abcdef");
        ["rlib", "rmeta"].map(move |ext| format!("--extern '{prefix}{name}={stem}.{ext}'"))
    })
    .collect::<Vec<_>>()
    .join(" ");
    line(KERNEL).replace(" --target ", &format!(" {externals} --target "))
}
fn good() -> String {
    format!(
        "Fresh core v0\n Fresh compiler_builtins v1\n Fresh hermeneutic-device-schema v0\n{}",
        command_line()
    )
}
fn digest(p: &Path) -> Result<String, String> {
    Ok(p.to_string_lossy().to_string())
}
fn capture(log: &str) -> Result<Dependencies, String> {
    Dependencies::capture(log, Path::new(ROOT), digest)
}
#[test]
fn given_a_single_cold_graph_when_sealing_then_all_metadata_and_libraries_are_pinned() {
    let bound = capture(&command_line()).unwrap();
    assert_eq!(bound.verify(digest), Ok(()));
    assert_eq!(capture(&good()).unwrap(), bound);
}
#[test]
fn given_a_new_module_when_compiling_then_only_its_kernel_may_be_freshly_built() {
    assert_eq!(follow(&good(), "rustc"), Ok(()));
}
#[test]
fn given_a_warm_first_build_when_checked_then_the_initial_proof_is_rejected() {
    assert!(check(&good()).is_err())
}
#[test]
fn given_a_stale_kernel_when_reusing_then_an_old_image_cannot_satisfy_a_new_request() {
    let cached = good().replace(&command_line(), " Fresh hermeneutic-kernels v0");
    assert!(follow(&cached, "rustc").is_err())
}
#[test]
fn given_a_second_core_invocation_when_linking_then_the_original_proof_is_invalid() {
    let mixed = format!("{}\n{}", good(), line("core"));
    assert!(follow(&mixed, "rustc").is_err())
}
#[test]
fn given_missing_schema_when_linking_then_three_fresh_dependencies_are_required() {
    assert!(
        follow(
            &good().replace("Fresh hermeneutic-device-schema", ""),
            "rustc"
        )
        .is_err()
    )
}
#[test]
fn given_the_host_schema_when_reused_for_a_kernel_then_the_package_is_rejected() {
    let host = good().replace("hermeneutic-device-schema", "hermeneutic-schema");
    assert!(follow(&host, "rustc").is_err());
    assert!(capture(&host).is_err());
}
#[test]
fn given_a_foreign_rustc_when_linking_then_reuse_is_refused() {
    assert!(follow(&good(), "other").is_err())
}
#[test]
fn given_changed_target_flags_when_linking_then_the_architecture_still_must_match() {
    let altered = good().replace("sm_89", "sm_80");
    assert!(follow(&altered, "rustc").is_err())
}
#[test]
fn given_a_changed_library_between_modules_when_checking_then_the_release_stops() {
    let bound = capture(&good()).unwrap();
    assert!(bound.verify(|_| Ok("altered".into())).is_err())
}
#[test]
fn given_an_extern_outside_the_fresh_directory_when_linking_then_the_package_is_rejected() {
    assert!(capture(&good().replacen(ROOT, "/elsewhere", 1)).is_err())
}
#[test]
fn given_an_extern_with_parent_traversal_when_checking_then_the_package_is_rejected() {
    assert!(capture(&good().replacen(ROOT, "/build/..", 1)).is_err())
}
#[test]
fn given_duplicate_metadata_when_checking_then_a_missing_library_is_detected() {
    assert!(capture(&good().replacen(".rlib", ".rmeta", 1)).is_err())
}
#[test]
fn given_a_mixed_fingerprint_when_binding_metadata_then_both_extensions_must_match() {
    let altered = good().replace("1234567890abcdef.rmeta", "fedcba0987654321.rmeta");
    assert!(capture(&altered).is_err())
}
#[test]
fn given_missing_or_unrecognized_externs_when_binding_then_no_partial_proof_is_created() {
    assert!(capture(&line(KERNEL)).is_err());
    assert!(capture(&good().replace("core=", "extra=")).is_err())
}
#[test]
fn given_unreadable_inputs_when_binding_then_the_error_is_returned() {
    let proof = Dependencies::capture(&good(), Path::new(ROOT), |_| Err("unreadable".into()));
    assert_eq!(proof.unwrap_err(), "unreadable");
}

#[test]
fn given_one_module_when_selected_then_its_build_always_starts_cold() {
    assert_eq!(selection(Some("mind")), vec!["mind"]);
    assert_eq!(selection(Some("")), vec![""]);
}
#[test]
fn given_the_whole_release_when_selected_then_the_primary_is_built_first() {
    let all = selection(None);
    assert_eq!(all[0], "");
    assert_eq!(&all[1..], BUNDLES);
}
