//! Start with eight synthetic v1 squashes, then submit VRM-01 twice.

mod native;

use super::History;
use std::fs;

const CHECK: &str = "docs/evaluation/2026-12-28-vrm-01-sim";
const CARD: &str = "docs/planning/prompts/VRM-01.md";
const URL: &str = "https://github.com/frederico-kluser/ai-fantasy/pull";
const MODULE: &str = "84530b7a12735e57530a960f44434119d2f7d017d3853cebb50f12d13053bb5a";
const PROFILE: &str = "PantheonSim/0.2.3";

impl History {
    fn replace(&self, file: &str, from: &str, to: &str) {
        let source = fs::read_to_string(self.dir.join(file)).unwrap();
        assert!(source.contains(from), "{file}: {from}");
        self.write(file, &source.replace(from, to));
    }

    fn transition(&mut self, id: &str, pr: u32, sim: bool) {
        self.base = self.git(&["rev-parse", "HEAD"]);
        self.revision = self.commit("file", &format!("revision {pr}"));
        let tree = self.git(&["rev-parse", "HEAD^{tree}"]);
        let kind = if sim { "sim" } else { "gpu" };
        let path = format!("docs/evaluation/2026-12-28-{}-{kind}", id.to_lowercase());
        let legacy = id.starts_with("RIG-");
        let protocol = if legacy { 1 } else { 2 };
        let profile = if sim { PROFILE } else { "rtx-4070-laptop" };
        let module = MODULE;
        let mut raw = format!("id={id}\nrevision={}\nmodule={module}\n", self.revision);
        if !legacy {
            raw += &format!("profile={profile}\n");
        }
        raw += "T1.1=pass a\nT2.1=pass b\nT3.1=pass c\n";
        let (header, end) = if sim {
            raw += "negative.1=pass rejected\n";
            ("functional", "negative=1/1\nrtx=T3 peaks\ndecision=checked")
        } else {
            ("receipt", "A1=T1\nA2=T2\nA3=T3\ndecision=pass")
        };
        self.write(&format!("{path}.txt"), &raw);
        let blob = self.git(&["hash-object", &format!("{path}.txt")]);
        self.update_card(id, pr, sim, &path);
        self.commit(
            &format!("{path}.md"),
            &format!(
                "```text\n{header}=1\nid={id}\nprotocol={protocol}\ncontract=0090\npr={pr}\n\
            base={}\nrevision={}\ntree={tree}\nprofile={profile}\nmodule={module}\n\
            attachment={path}.txt\nblob={blob}\nT1=1/1\nT2=1/1\nT3=1/1\n{end}\n```\n",
                self.base, self.revision
            ),
        );
    }

    fn update_card(&self, id: &str, pr: u32, sim: bool, path: &str) {
        let simulation = format!("[Simulação](<{CHECK}.md>) · [#9]({URL}/9)");
        let mut old = "Disponível | —".to_string();
        let mut new = format!("Conferida | {simulation}");
        if !sim {
            let card = format!("docs/planning/prompts/{id}.md");
            let local = path.strip_prefix("docs/").unwrap();
            self.replace(&card, "- [ ]", "- [x]");
            self.replace(
                &card,
                "**Bloqueio.",
                &format!(
                    "[Recibo de aceite](<../../{local}.md>) · [PR {pr}]({URL}/{pr})\n**Bloqueio."
                ),
            );
            new = format!("Concluída | [Recibo](<{path}.md>) · [#{pr}]({URL}/{pr})");
        }
        if pr == 10 {
            old = format!("Conferida | {simulation}");
            new += &format!("<br>{simulation}");
        }
        self.replace("ROADMAP.md", &old, &new);
        if pr != 10 {
            self.replace(
                "ROADMAP.md",
                &format!("| {id} | Aguarda"),
                &format!("| {id} | Disponível"),
            );
        }
    }

    fn checked() -> Self {
        Self::checked_under("memory")
    }

    fn checked_under(family: &str) -> Self {
        let mut repo = Self::new();
        repo.squash();
        repo.write(
            &format!("kernels/probe/reviewed/{family}/hermeneutic_kernels.ptx"),
            "reviewed PTX\n",
        );
        repo.commit(
            &format!("kernels/probe/reviewed/{family}/manifest.txt"),
            &format!("sha256={}\n", MODULE),
        );
        for pr in 2..=8 {
            repo.transition(&format!("RIG-{pr:02}"), pr, false);
            repo.squash();
        }
        repo.transition("VRM-01", 9, true);
        repo
    }

    fn vrm(&self, number: &'static str) -> [&str; 6] {
        [
            "roadmap",
            "pr",
            &self.base,
            "@head",
            number,
            "docs/vrm-01-sample",
        ]
    }
}

#[test]
fn given_a_checked_squash_when_a_real_receipt_follows_then_both_remain_auditable() {
    let mut history = History::checked();
    history.accept(&history.vrm("9"), "8/136 concluídas · 1/8 conferidas");
    history.squash();
    history.accept(&["roadmap", "audit"], "8/136 concluídas · 1/8 conferidas");
    history.transition("VRM-01", 10, false);
    history.accept(&history.vrm("10"), "9/136 concluídas · 0/8 conferidas");
    history.squash();
    history.accept(&["roadmap", "audit"], "9/136 concluídas · 0/8 conferidas");
    history.edit(&format!("{CHECK}.md"), "```text", "edit\n```text");
    history.reject(&["roadmap", "audit"], "VRM-01 receipt alterado");
}

#[test]
fn given_a_checked_card_when_a_box_is_ticked_then_the_claim_is_rejected() {
    let history = History::checked();
    history.edit(CARD, "- [ ]", "- [x]");
    history.reject(&history.vrm("9"), "VRM-01 A1");
}

#[test]
fn given_an_unreviewed_ptx_when_checked_then_the_module_is_rejected() {
    let history = History::checked();
    history.edit(
        "kernels/probe/reviewed/memory/manifest.txt",
        "sha256=8",
        "sha256=c",
    );
    history.reject(&history.vrm("9"), "VRM-01 module");
}

#[test]
fn given_a_simulated_profile_when_repaying_then_the_gpu_receipt_is_rejected() {
    let mut history = History::checked();
    history.squash();
    history.transition("VRM-01", 10, false);
    history.edit(
        "docs/evaluation/2026-12-28-vrm-01-gpu.md",
        "rtx-4070-laptop",
        PROFILE,
    );
    history.reject(&history.vrm("10"), "VRM-01 profile");
}

#[test]
fn given_an_unlinked_simulation_when_auditing_then_the_orphan_is_rejected() {
    let history = History::new();
    history.commit(&format!("{CHECK}.md"), "unlinked");
    history.reject(&history.pr(), "VRM-01 receipt duplicado");
}

#[test]
fn given_a_changed_functional_protocol_when_checked_then_the_baseline_is_required() {
    let history = History::new();
    history.commit("docs/engineering/functional-qualification.md", "altered");
    history.reject(
        &history.pr(),
        "protocolo docs/engineering/functional-qualification.md",
    );
}

#[test]
fn given_modified_ptx_bytes_when_checking_the_manifest_then_the_module_is_rejected() {
    let history = History::checked();
    history.commit(
        "kernels/probe/reviewed/memory/hermeneutic_kernels.ptx",
        "altered",
    );
    history.reject(&history.vrm("9"), "VRM-01 module");
}

#[test]
fn given_only_a_reviewed_credit_module_when_checking_vrm_01_then_the_proof_is_rejected() {
    let history = History::checked_under("credit");
    history.reject(&history.vrm("9"), "VRM-01 module");
}
