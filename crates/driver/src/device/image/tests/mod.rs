//! Mutate only an in-memory copy. Never submit a foreign image to the driver.

use super::*;

#[test]
fn given_the_public_modes_when_loading_then_every_image_includes_its_entry() {
    use hermeneutic_schema::batch::Mode;
    for &mode in Mode::ALL {
        let image = Image::embedded_for(mode.image()).unwrap();
        let text = image.bytes().to_str().unwrap();
        let symbol = mode.entry().to_str().unwrap();
        let prefix = format!(".visible .entry {symbol}(");
        assert_eq!(
            text.lines()
                .filter(|line| line.starts_with(&prefix))
                .count(),
            1
        );
    }
}

fn change(from: &str, to: &str) -> Result<Image, Issue> {
    let text = std::str::from_utf8(PTX).unwrap();
    let modified = text.replacen(from, to, 1);
    assert_ne!(text, modified);
    verify(modified.as_bytes(), MANIFEST)
}

#[test]
fn given_the_reviewed_ptx_when_authorizing_then_only_pinned_bytes_can_be_loaded() {
    let image = verify(PTX, MANIFEST).unwrap();
    assert_eq!(image.bytes().to_bytes(), PTX);
    assert_eq!(image.digest().len(), 64);
}

#[test]
fn given_a_mixed_target_when_inspecting_the_bundle_then_cpu_identifies_the_discrepancy() {
    assert_eq!(
        change(".target sm_89", ".target sm_80"),
        Err(Issue::Architecture)
    );
}

#[test]
fn given_a_wrong_isa_when_inspecting_then_ptx_version_identifies_the_discrepancy() {
    assert_eq!(change(".version 7.8", ".version 8.0"), Err(Issue::Version));
}

#[test]
fn given_a_different_pointer_width_when_inspecting_then_the_address_size_is_reported() {
    assert_eq!(
        change(".address_size 64", ".address_size 32"),
        Err(Issue::Address)
    );
}

#[test]
fn given_a_missing_entry_when_authorizing_then_the_loader_reports_symbol() {
    assert_eq!(
        change(".visible .entry hc_abi_v1", "// removed"),
        Err(Issue::Symbol)
    );
}

#[test]
fn given_a_renamed_entry_when_authorizing_then_the_loader_reports_symbol() {
    assert_eq!(
        change(".entry hc_abi_v1", ".entry hc_abi_v2"),
        Err(Issue::Symbol)
    );
}

#[test]
fn given_a_repeated_entry_when_authorizing_then_the_loader_detects_ambiguity() {
    let payload = [PTX, b"\n.visible .entry hc_abi_v1()\n"].concat();
    assert_eq!(verify(&payload, MANIFEST), Err(Issue::Symbol));
}

#[test]
fn given_an_embedded_nul_when_authorizing_then_the_driver_cannot_see_a_truncated_prefix() {
    assert_eq!(change("NVPTX", "NV\0TX"), Err(Issue::Encoding));
}

#[test]
fn given_a_same_size_text_mutation_when_authorizing_then_content_is_rejected() {
    assert_eq!(change("NVPTX", "NVPTZ"), Err(Issue::Content));
}

#[test]
fn given_an_altered_digest_when_approving_then_only_the_reviewed_digest_passes() {
    let manifest = MANIFEST.replace("sha256=", "sha256=0");
    assert_eq!(verify(PTX, &manifest), Err(Issue::Digest));
}

#[test]
fn given_an_altered_recipe_when_approving_then_the_manifest_is_required() {
    let manifest = MANIFEST.replace("llvm=", "compiler=");
    assert_eq!(verify(PTX, &manifest), Err(Issue::Manifest));
}

#[test]
fn given_a_stale_symbol_list_when_authorizing_then_the_field_divergence_is_visible() {
    let manifest = MANIFEST.replace("entries=", "entries=renamed,");
    assert_eq!(verify(PTX, &manifest), Err(Issue::Symbol));
}

#[test]
fn given_a_mixed_architecture_in_the_manifest_when_checking_then_the_specific_field_is_reported() {
    let manifest = MANIFEST.replace("sm_89", "sm_80");
    assert_eq!(verify(PTX, &manifest), Err(Issue::Architecture));
}

#[test]
fn given_an_oversized_image_when_checking_then_the_size_limit_is_enforced() {
    let payload = vec![0; MAX + 1];
    assert_eq!(verify(&payload, MANIFEST), Err(Issue::Size));
}

#[test]
fn given_a_missing_directory_when_opening_then_no_gpu_is_contacted() {
    assert_eq!(
        Image::open(Path::new("/dev/null/missing")),
        Err(Issue::File)
    );
}

#[test]
fn given_a_duplicate_hash_when_authorizing_then_the_manifest_is_invalid() {
    let mut duplicate = MANIFEST.to_string();
    duplicate.push_str("sha256=bad\n");
    assert_eq!(verify(PTX, &duplicate), Err(Issue::Digest));
}

#[test]
fn given_the_reviewed_snapshot_when_read_by_the_worker_then_the_same_bytes_are_embedded() {
    let image = Image::embedded().unwrap();
    assert_eq!(image.bytes().to_bytes(), PTX);
}

#[test]
fn given_the_reviewed_directory_when_checking_then_the_hash_is_recomputed_from_bytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    assert_eq!(Image::open(&root), Image::embedded());
}

#[test]
fn given_a_correctly_formatted_but_false_digest_when_recomputing_then_it_is_caught() {
    let image = Image::embedded().unwrap();
    assert_eq!(image.check_digest(b"changed"), Err(Issue::Digest));
}

#[test]
fn given_a_file_with_a_short_read_limit_when_opening_then_unread_bytes_fail_closed() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert_eq!(read(&source, 2), Err(Issue::Size));
}

#[test]
fn given_a_directory_when_reading_the_image_then_it_cannot_be_used_as_a_regular_file() {
    assert_eq!(read(Path::new("."), MAX), Err(Issue::File));
}

#[test]
fn given_a_second_target_directive_when_reading_then_the_target_is_ambiguous() {
    let data = [PTX, b"\n.target sm_89\n"].concat();
    assert_eq!(verify(&data, MANIFEST), Err(Issue::Architecture));
}

#[test]
fn given_a_symlink_when_opening_then_the_loader_rejects_it_before_reading() {
    assert_eq!(read(Path::new("/proc/self/exe"), 1), Err(Issue::File));
}
#[test]
fn given_a_different_module_when_matching_the_job_then_no_other_digest_is_accepted() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    let history = Image::open_for(&root, "history").unwrap();
    assert_ne!(history.digest(), Image::open(&root).unwrap().digest());
    assert_eq!(Image::embedded_for("history"), Ok(history));
    assert_eq!(Image::open_for(&root, "../"), Err(Issue::Manifest));
}

#[test]
fn given_an_unsupported_parameter_when_an_image_claims_ptx_78_then_admission_fails_before_loading()
{
    let ptx = [PTX, b"\n.param .b128 expanded_argument;\n"].concat();
    assert_eq!(verify(&ptx, MANIFEST), Err(Issue::Version));
}

#[test]
fn given_a_link_to_a_real_file_when_reading_then_the_target_is_never_opened() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let link = std::env::temp_dir().join(format!("hc-image-link-{}", std::process::id()));
    std::os::unix::fs::symlink(&source, &link).unwrap();
    let result = read(&link, 1);
    std::fs::remove_file(link).unwrap();

    assert_eq!(result, Err(Issue::File));
}

#[test]
fn given_a_fifo_without_a_writer_when_opening_then_admission_refuses_without_waiting() {
    let pipe = std::env::temp_dir().join(format!("hc-image-pipe-{}", std::process::id()));
    let created = Command::new("mkfifo").arg(&pipe).status().unwrap();
    assert!(created.success());
    let result = read(&pipe, MAX);
    std::fs::remove_file(pipe).unwrap();

    assert_eq!(result, Err(Issue::File));
}

#[test]
fn given_a_clock_bundle_when_loading_then_verify_its_distinct_smaller_image() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    let clock = Image::open_for(&root, "clock").unwrap();
    let history = Image::embedded_for("history").unwrap();
    assert_eq!(Image::embedded_for("clock"), Ok(clock));
    assert_ne!(clock.digest(), history.digest());
    assert!(clock.bytes().to_bytes().len() < history.bytes().to_bytes().len());
}

#[test]
fn given_a_history_receipt_when_verifying_clock_then_reject_the_swapped_image() {
    let clock = release("clock").unwrap();
    let history = release("history").unwrap();
    let bytes = Image::embedded_for("history").unwrap();
    assert_eq!(
        verify_bundle(clock, bytes.bytes().to_bytes(), history.receipt),
        Err(Issue::Digest)
    );
}

#[test]
fn given_market_history_when_the_trade_module_claims_planning_then_reject_the_swap() {
    let planning = release("planning").unwrap();
    let trade = release("trade").unwrap();
    let image = Image::embedded_for("trade").unwrap();
    assert_eq!(
        verify_bundle(planning, image.bytes().to_bytes(), trade.receipt),
        Err(Issue::Digest)
    );
}
