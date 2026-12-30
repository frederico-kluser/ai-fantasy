//! Physical v3 evidence after a v2 simulation, in synthetic histories only.
use super::{History, MODULE};
use std::fs;

const METAL: &str = "metal-apple-m1";
const CUDA: &str = "cuda-rtx-4070-laptop";
const BUILD: &str = "kernels/metal/build.py";
const LIBRARY: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const AIR: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const DISPATCH: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const GPU: &str = "docs/evaluation/2026-12-28-vrm-01-gpu";

fn libraries() -> String {
    format!(
        "FINGERPRINTS = {{\n    \"memory\": \"{AIR}\",\n}}\n\n\
        LIBRARIES = {{\n    \"dispatch\": \"{DISPATCH}\",\n    \"memory\": \"{LIBRARY}\",\n}}\n"
    )
}

impl History {
    fn physical(profile: &str, module: &str) -> Self {
        Self::prepared(profile, module, |h| h.write(BUILD, &libraries()))
    }

    fn prepared(profile: &str, module: &str, prepare: impl FnOnce(&History)) -> Self {
        let mut history = History::checked();
        history.squash();
        prepare(&history);
        history.transition("VRM-01", 10, false);
        history.upgrade(profile, module);
        history
    }

    fn upgrade(&self, profile: &str, module: &str) {
        let report = format!("{GPU}.md");
        let attachment = format!("{GPU}.txt");
        let blob = self.git(&["hash-object", &attachment]);
        for file in [&report, &attachment] {
            self.replace(file, "rtx-4070-laptop", profile);
            self.replace(file, MODULE, module);
        }
        self.replace(
            &attachment,
            "T3.1=pass c",
            "T3.1=pass c\nnegative.1=pass rejected",
        );
        let fresh = self.git(&["hash-object", &attachment]);
        let text = fs::read_to_string(self.dir.join(&report)).unwrap();
        self.commit(
            &report,
            &text
                .replace("protocol=2", "protocol=3")
                .replace("contract=0090", "contract=0096")
                .replace("A1=T1", "negative=1/1\nA1=T1")
                .replace(&blob, &fresh),
        );
    }

    fn reject_module(&self) {
        self.reject(&self.vrm("10"), "VRM-01 module");
    }
}

#[test]
fn given_metal_v3_when_its_library_changes_after_squash_then_the_tested_identity_still_applies() {
    let history = History::physical(METAL, LIBRARY);
    history.accept(&history.vrm("10"), "9/136 concluídas · 0/8 conferidas");
    history.squash();
    history.edit(BUILD, LIBRARY, DISPATCH);
    history.accept(&["roadmap", "audit"], "9/136 concluídas · 0/8 conferidas");
}

#[test]
fn given_cuda_v3_when_the_memory_ptx_matches_then_the_squash_remains_auditable() {
    let history = History::prepared(CUDA, MODULE, |_| {});
    history.accept(&history.vrm("10"), "9/136 concluídas · 0/8 conferidas");
    history.squash();
    history.accept(&["roadmap", "audit"], "9/136 concluídas · 0/8 conferidas");
}

#[test]
fn given_metal_v3_when_the_hash_matches_only_ptx_then_the_receipt_is_rejected() {
    History::physical(METAL, MODULE).reject_module();
}

#[test]
fn given_cuda_v3_when_the_hash_matches_only_metal_then_the_receipt_is_rejected() {
    History::physical(CUDA, LIBRARY).reject_module();
}

#[test]
fn given_metal_v3_when_the_hash_matches_only_the_intermediate_then_it_is_rejected() {
    History::physical(METAL, AIR).reject_module();
}

#[test]
fn given_metal_v3_when_another_reviewed_library_is_submitted_for_vrm_then_it_is_rejected() {
    History::physical(METAL, DISPATCH).reject_module();
}

#[test]
fn given_metal_v3_when_the_same_library_has_two_entries_then_the_map_is_rejected() {
    History::prepared(METAL, LIBRARY, |h| {
        h.write(BUILD, &libraries().replace("\"dispatch\"", "\"memory\""));
    })
    .reject_module();
}

#[test]
fn given_metal_v3_when_the_library_table_is_missing_then_the_module_is_rejected() {
    History::prepared(METAL, LIBRARY, |_| {}).reject_module();
}

#[test]
fn given_cuda_v3_when_the_manifest_covers_other_bytes_then_the_release_is_rejected() {
    History::prepared(CUDA, MODULE, |h| {
        h.write(
            "kernels/probe/reviewed/memory/hermeneutic_kernels.ptx",
            "other bytes",
        );
    })
    .reject_module();
}

#[test]
fn given_cuda_v3_when_another_reviewed_ptx_is_submitted_for_vrm_then_it_is_rejected() {
    let credit = "b0b93e635817afabf14244533a1eaacc49017409cbb6b8b569004341d13f5992";
    History::prepared(CUDA, credit, |h| {
        h.write(
            "kernels/probe/reviewed/credit/hermeneutic_kernels.ptx",
            "credit PTX\n",
        );
        h.write(
            "kernels/probe/reviewed/credit/manifest.txt",
            &format!("sha256={credit}\n"),
        );
    })
    .reject_module();
}

#[test]
fn given_metal_v3_when_the_library_is_added_only_after_testing_then_the_tree_is_rejected() {
    let history = History::prepared(METAL, LIBRARY, |_| {});
    history.commit(BUILD, &libraries());
    history.reject(&history.vrm("10"), "VRM-01 tree");
}

#[test]
fn given_a_rewritten_v3_protocol_when_reading_the_checkout_then_the_baseline_is_required() {
    let history = History::new();
    history.commit("docs/engineering/multiplatform-qualification.md", "altered");
    history.reject(
        &history.pr(),
        "protocolo docs/engineering/multiplatform-qualification.md",
    );
}
