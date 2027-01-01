//! Offline vectors. No CUDA, GPU, Cargo build, shell or working tree changes.

use super::*;

fn check(text: &str) -> Result<(), String> {
    recipe::check(text, "rustc")
}

fn line(unit: &str) -> String {
    let units = if unit == "hermeneutic_kernels" {
        " -C codegen-units=1"
    } else {
        ""
    };
    format!(
        " Running `rustc --crate-name {unit} --crate-type cdylib --target nvptx64-nvidia-cuda -C opt-level=3{units} -C panic=abort -C overflow-checks=on -C target-cpu=sm_89 -C target-feature=+ptx78`"
    )
}

fn trace() -> String {
    [
        line("compiler_builtins"),
        line("core"),
        line("hermeneutic_schema"),
        line("hermeneutic_kernels"),
    ]
    .join("\n")
}

#[test]
fn given_the_frozen_dependencies_when_checked_then_every_device_unit_is_present() {
    assert_eq!(check(&trace()), Ok(()));
}

#[test]
fn given_a_different_core_cpu_when_the_final_image_says_sm89_then_the_package_is_rejected() {
    let wrong = line("core").replace("sm_89", "sm_80");
    let mixed = trace().replace(&line("core"), &wrong);
    let error = check(&mixed).unwrap_err();

    assert!(error.contains("core"));
    assert!(error.contains("target-cpu"));
}

#[test]
fn given_mixed_ptx_features_when_only_schema_differs_then_the_first_discrepancy_is_reported() {
    let wrong = line("hermeneutic_schema").replace("+ptx78", "+ptx80");
    let mixed = trace().replace(&line("hermeneutic_schema"), &wrong);

    assert!(check(&mixed).unwrap_err().contains("target-feature"));
}

#[test]
fn given_a_missing_core_build_when_checking_then_cached_standard_libraries_are_rejected() {
    assert!(
        check(&trace().replace(&line("core"), ""))
            .unwrap_err()
            .contains("core")
    );
}

#[test]
fn given_an_extra_device_dependency_when_inspecting_then_the_unreviewed_unit_is_rejected() {
    let text = format!("{}\n{}", trace(), line("unreviewed"));
    assert!(check(&text).is_err());
}

#[test]
fn given_a_split_kernel_when_qualifying_then_the_receipt_is_refused() {
    let split = trace().replace("codegen-units=1", "codegen-units=8");
    assert!(check(&split).unwrap_err().contains("codegen-units"));
}

#[test]
fn given_no_kernel_partition_flag_when_qualifying_then_implicit_defaults_are_refused() {
    let implicit = trace().replace("-C codegen-units=1", "");
    assert!(check(&implicit).unwrap_err().contains("codegen-units"));
}

#[test]
fn given_repeated_codegen_flags_when_qualifying_then_an_override_cannot_mask_the_first() {
    let duplicate = trace().replace("codegen-units=1", "codegen-units=1 -Ccodegen-units=1");
    assert!(check(&duplicate).unwrap_err().contains("codegen-units"));
}

#[test]
fn given_two_architecture_flags_when_inspecting_then_a_later_override_is_rejected() {
    let text = trace().replacen("target-cpu=sm_89", "target-cpu=sm_89 -Ctarget-cpu=sm_80", 1);
    assert!(check(&text).is_err());
}

#[test]
fn given_an_incorrect_architecture_even_with_additional_flags_when_checking_then_fail() {
    let text = trace().replacen("sm_89", "sm_80 -C target-cpu=sm_89", 1);
    assert!(check(&text).is_err());
}

#[test]
fn given_a_duplicate_compilation_when_validating_then_the_trace_is_ambiguous() {
    assert!(check(&format!("{}\n{}", trace(), line("core"))).is_err());
}

#[test]
fn given_only_a_library_when_checking_the_kernel_then_the_cdylib_is_required() {
    let text = trace().replace("cdylib", "rlib");
    assert!(check(&text).unwrap_err().contains("cdylib"));
}

#[test]
fn given_an_unrelated_host_build_script_when_inspecting_then_device_units_are_unchanged() {
    let text = format!(
        " Running `rustc --crate-name build_script_build --crate-type bin`\n{}",
        trace()
    );
    assert_eq!(check(&text), Ok(()));
}

#[test]
fn given_a_wrong_compiler_when_collecting_the_recipe_then_the_commit_must_match() {
    assert!(recipe::compiler("rustc 1.103.0-nightly").is_err());
}

#[test]
fn given_a_wrong_target_on_a_known_unit_when_verifying_then_the_mismatch_is_identified() {
    assert!(
        check(&trace().replacen("nvptx64-nvidia-cuda", "x86_64-unknown-linux-gnu", 1)).is_err()
    );
}

#[test]
fn given_an_extra_command_when_invoking_then_the_tool_reports_wrong_usage() {
    assert!(command(&["check", "one", "two"]).is_none());
}

#[test]
fn given_an_existing_destination_when_building_then_no_prior_artifact_is_overwritten() {
    assert!(command(&["."]).unwrap().unwrap_err().contains("destino"));
}

#[test]
fn given_a_non_digest_when_parsing_then_the_record_is_rejected() {
    assert!(recipe::parse_digest(b"not a hash  -\n").is_err());
}

#[test]
fn given_a_digest_when_reading_then_only_hexadecimal_content_is_kept() {
    let expected = "a".repeat(64);
    assert_eq!(
        recipe::parse_digest(format!("{expected}  -\n").as_bytes()),
        Ok(expected)
    );
}

#[test]
fn given_a_changed_manifest_when_comparing_then_the_specific_field_is_reported() {
    let error =
        compare_fields("format=1\nsource.core=aa\n", "format=1\nsource.core=bb\n").unwrap_err();
    assert!(error.contains("source.core"));
}

#[test]
fn given_a_hanging_field_when_comparing_then_only_equal_lengths_pass() {
    assert!(compare_fields("format=1\n", "format=1\nextra\n").is_err());
    assert!(compare_fields("format=1\nextra\n", "format=1\n").is_err());
    assert_eq!(compare_fields("format=1\n", "format=1\n"), Ok(()));
}

#[test]
fn given_a_generated_export_when_scanned_then_only_the_defined_symbol_is_reported() {
    let image = include_bytes!("../../../../kernels/probe/reviewed/hermeneutic_kernels.ptx");
    assert!(entries(image).unwrap().split(',').any(|s| s == "hc_abi_v1"));
}

#[test]
fn given_no_entry_when_constructing_the_manifest_then_the_package_fails() {
    assert!(entries(b"// .visible .entry foo()").is_err());
}

#[test]
fn given_a_duplicate_export_when_constructing_the_manifest_then_the_package_fails() {
    let image = include_bytes!("../../../../kernels/probe/reviewed/hermeneutic_kernels.ptx");
    assert!(entries(&image.repeat(2)).is_err());
}

#[test]
fn given_a_malformed_symbol_when_constructing_then_the_module_is_rejected() {
    assert!(entries(b".visible .entry \x00()").is_err());
    assert!(entries(b".visible .entry \xff()").is_err());
    assert!(entries(b".visible .entry ()").is_err());
    assert!(entries(b".visible .entry truncated").is_err());
}

#[test]
fn given_a_wrong_target_with_a_stray_expected_token_when_checked_then_the_true_target_wins() {
    let wrong = trace().replacen(
        "--target nvptx64-nvidia-cuda",
        "--target x86_64-unknown-linux-gnu nvptx64-nvidia-cuda",
        1,
    );
    assert!(check(&wrong).is_err());
}

#[test]
fn given_a_crate_type_with_a_similar_prefix_when_checked_then_the_abi_must_match_exactly() {
    assert!(check(&trace().replace("cdylib", "cdylib_other")).is_err());
}

#[test]
fn given_invalid_hash_characters_when_read_then_neither_case_changes_nor_non_hex_pass() {
    let upper = format!("{}  -\n", "A".repeat(64));
    let bad = format!("{}  -\n", "g".repeat(64));
    assert!(recipe::parse_digest(upper.as_bytes()).is_err());
    assert!(recipe::parse_digest(bad.as_bytes()).is_err());
}

#[test]
fn given_the_pinned_compiler_when_validating_then_the_release_host_commit_and_llvm_are_required() {
    let data = format!(
        "commit-hash: {}\nhost: x86_64-unknown-linux-gnu\nLLVM version: 23.1.8\nrelease: 1.103.0-nightly\n",
        REVISION
    );
    assert_eq!(recipe::compiler(&data), Ok(()));
    assert!(recipe::compiler(&data.replace("23.1.8", "23.1.9")).is_err());
}

fn project() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn given_the_device_workspace_when_binding_the_schema_then_the_shared_source_is_reviewed() {
    let sources = sources(project()).unwrap();
    assert!(sources.contains("source.kernels/schema/Cargo.toml="));
    assert!(sources.contains("source.crates/schema/src/lib.rs="));
    let schema = project().join("kernels/schema");
    let file = fs::read_to_string(schema.join("Cargo.toml")).unwrap();
    let path = file
        .lines()
        .find_map(|line| line.strip_prefix("path = \""))
        .unwrap()
        .trim_end_matches('"');
    assert_eq!(
        schema.join(path).canonicalize().unwrap(),
        project().join("crates/schema/src/lib.rs")
    );
}

#[test]
fn given_the_frozen_sources_when_regenerating_fields_then_hashes_and_symbols_agree_with_review() {
    let golden = project().join(GOLDEN);
    let saved = fs::read_to_string(golden.join("manifest.txt")).unwrap();
    let compiler = &saved[saved.find("channel=").unwrap()..saved.find("source.").unwrap()];
    let input = sources(project()).unwrap();
    let image = fs::read(golden.join(FILE)).unwrap();
    let generated = manifest(compiler, &input, &image).unwrap();

    assert_eq!(generated, saved);
    assert_eq!(compare(&golden, &image, &generated), Ok(()));
}

#[test]
fn given_tampered_bytes_even_with_the_reviewed_manifest_when_checked_then_comparison_rejects() {
    let golden = project().join(GOLDEN);
    let saved = fs::read_to_string(golden.join("manifest.txt")).unwrap();

    assert!(
        compare(&golden, b"tampered", &saved)
            .unwrap_err()
            .contains("bytes")
    );
}

#[test]
fn given_missing_inputs_when_assembling_a_receipt_then_neither_hash_nor_comparison_succeeds() {
    let missing = Path::new("/dev/null/missing");
    assert!(sources(missing).is_err());
    assert!(compare(missing, b"", "").is_err());
}

#[test]
fn given_a_foreign_compiler_when_checking_the_trace_then_the_package_is_refused() {
    let log = trace().replacen("rustc --crate-name", "/stable/bin/rustc --crate-name", 1);
    assert!(check(&log).is_err());
}

#[test]
fn given_the_reviewed_module_when_checked_then_every_kernel_and_source_is_bound() {
    let ptx = include_bytes!("../../../../kernels/probe/reviewed/hermeneutic_kernels.ptx");
    assert_eq!(
        entries(ptx).unwrap(),
        "hc_abi_v1,hc_advance_v1,hc_dispatch_v1,hc_village_v1"
    );
    assert!(INPUTS.contains(&"kernels/src/village/mod.rs"));
    assert!(INPUTS.contains(&"kernels/probe/dispatch.rs"));
}

#[test]
fn given_the_memory_probe_when_its_sources_are_listed_then_its_own_directory_is_bound() {
    let sources = inputs(project(), "memory").unwrap();
    let bound = |path: &str| sources.contains(&format!("\nsource.{path}="));

    assert!(bound("kernels/memory/mod.rs"));
    assert!(bound("crates/schema/src/memory.rs"));
}

#[test]
fn given_the_shared_schema_when_a_module_is_bound_then_every_schema_file_is_an_input() {
    let folder = project().join("crates/schema/src");
    let missing: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !INPUTS.contains(&format!("crates/schema/src/{name}").as_str()))
        .collect();

    assert_eq!(missing, Vec::<String>::new());
}
#[test]
fn given_a_clock_build_when_reviewing_then_bind_the_shared_rules_and_abi() {
    assert!(BUNDLES.contains(&"clock"));
    let sources = inputs(project(), "clock").unwrap();
    assert!(sources.contains("source.kernels/src/clock/mod.rs="));
    assert!(sources.contains("source.kernels/src/history/random.rs="));
    assert!(sources.contains("source.kernels/src/history/timeline.rs="));
    let ptx = fs::read(project().join(GOLDEN).join("clock").join(FILE)).unwrap();
    assert_eq!(
        entries(&ptx).unwrap(),
        "hc_abi_v1,hc_dispatch_v1,hc_history_v1"
    );
}

#[test]
fn given_multi_module_builds_when_comparing_then_the_inventory_covers_each_family() {
    for &family in BUNDLES {
        let dest = project().join(GOLDEN).join(family);
        let ptx = fs::read(dest.join(FILE)).unwrap();
        let fields = fs::read_to_string(dest.join("manifest.txt")).unwrap();
        let compiler = &fields[fields.find("channel=").unwrap()..fields.find("source.").unwrap()];
        let sources = inputs(project(), family).unwrap();
        assert_eq!(manifest(compiler, &sources, &ptx).unwrap(), fields);
        assert!(ptx.len() <= 1_048_576);
        assert!(fields.len() <= 16 * 1024);
        let entry = if family == "clock" || MARKET_IMAGES.contains(&family) {
            "history"
        } else {
            family
        };
        let expected = format!("hc_{entry}_v1");
        assert!(
            entries(&ptx)
                .unwrap()
                .split(',')
                .any(|name| name == expected)
        );
    }
    assert!(command(&["a", "../"]).is_none());
}

#[test]
fn given_a_b128_argument_when_creating_a_ptx78_receipt_then_the_build_is_refused() {
    let text = b".visible .entry main(.param .b128 part)\n";
    assert_eq!(entries(text), Err("tipo PTX incompatível com 7.8".into()));
}

mod shared;

#[test]
fn given_known_bytes_when_reviewed_on_the_host_then_the_digest_is_portable() {
    assert_eq!(
        recipe::sha(b"reviewed PTX\n").unwrap(),
        "84530b7a12735e57530a960f44434119d2f7d017d3853cebb50f12d13053bb5a"
    );
}

#[test]
fn given_market_history_when_building_then_bind_each_shared_source_and_abi() {
    let expected = [
        "geography",
        "resident",
        "planning",
        "production",
        "encounter",
        "trade",
    ];
    for name in expected {
        assert!(BUNDLES.contains(&name));
        let sources = inputs(project(), name).unwrap();
        assert!(sources.contains(&format!("source.kernels/src/history/{name}.rs=")));
        let image = fs::read(project().join(GOLDEN).join(name).join(FILE)).unwrap();
        assert_eq!(
            entries(&image).unwrap(),
            "hc_abi_v1,hc_dispatch_v1,hc_history_v1"
        );
        assert!(
            image.len()
                < fs::metadata(project().join(GOLDEN).join("history").join(FILE))
                    .unwrap()
                    .len() as usize
        );
    }
    let geo = inputs(project(), "geography").unwrap();
    assert!(geo.contains("source.kernels/src/history/occupation.rs="));
    let plan = inputs(project(), "planning").unwrap();
    assert!(plan.contains("source.kernels/src/history/walk.rs="));
}
