//! Only the scratch repository is modified. Git never receives a remote.

mod functional;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

const STAGES: &str = "RIG VRM DET GEO POP SAV API BIO COG TRC ORG VDA LOC ESC BAS VEL LIB";
const PROOF: &str = "docs/evaluation/2026-12-22-rig-01-gpu.md";
pub const ATTACHMENT: &str = "docs/evaluation/2026-12-22-rig-01-gpu.txt";
const BRANCH: &str = "docs/rig-01-sample";
const PR: &str = "https://github.com/frederico-kluser/ai-fantasy/pull/1";

pub struct History {
    dir: PathBuf,
    pub base: String,
    pub revision: String,
}

impl History {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let i = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gate {} {i}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut repo = Self {
            dir,
            base: String::new(),
            revision: String::new(),
        };
        repo.git(&["init", "--initial-branch=main", "--template="]);
        repo.documents();
        repo.plan(false);
        repo.base = repo.commit("file", "initial");
        repo.revision = repo.commit("file", "tested");
        repo.evidence();
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                // A detached pack writer can recreate files while Drop removes
                // this scratch repository. Scope both settings to this command.
                "-c",
                "maintenance.auto=false",
                "-c",
                "gc.auto=0",
            ])
            .args(args)
            .current_dir(&self.dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn documents(&self) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for path in [
            "docs/engineering/gpu-qualification.md",
            "docs/engineering/functional-qualification.md",
            "docs/architecture/adr/0090-native-gpu-engine.md",
            "docs/architecture/adr/0096-portable-qualification.md",
            "docs/engineering/multiplatform-qualification.md",
        ] {
            self.write(path, &fs::read_to_string(root.join(path)).unwrap());
        }
    }

    fn plan(&self, completed: bool) {
        let ids: Vec<_> = STAGES
            .split_whitespace()
            .flat_map(|s| (1..=8).map(move |i| format!("{s}-{i:02}")))
            .collect();
        let mut index = String::new();
        for (i, id) in ids.iter().enumerate() {
            let prior = i.checked_sub(1).map(|n| ids[n].as_str()).unwrap_or("—");
            let state = state(i, completed);
            let path = format!("docs/planning/prompts/{id}.md");
            index.push_str(&format!(
                "| [{id}](<{path}>) | Test | {prior} | {state} |\n"
            ));
            if !completed || i == 0 {
                self.write(&path, &card(&ids, i, completed));
            }
        }
        self.write("ROADMAP.md", &index);
    }

    fn evidence(&self) {
        let source = &self.revision;
        let tree = self.git(&["rev-parse", "HEAD^{tree}"]);
        let base = &self.base;
        self.plan(true);
        self.write(
            ATTACHMENT,
            &format!(
                "id=RIG-01\nrevision={source}\nmodule=none\n\
            T1.1=pass a\nT2.1=pass b\nT3.1=pass c\n"
            ),
        );
        let blob = self.git(&["hash-object", ATTACHMENT]);
        self.commit(
            PROOF,
            &format!(
                "```text\nreceipt=1\nid=RIG-01\nprotocol=1\ncontract=0090\n\
            pr=1\nbase={base}\nrevision={source}\ntree={tree}\nprofile=documentation\nmodule=none\n\
            attachment={ATTACHMENT}\nblob={blob}\nT1=1/1\nT2=1/1\nT3=1/1\n\
            A1=T1\nA2=T2\nA3=T3\ndecision=pass\n```\n"
            ),
        );
    }

    pub fn write(&self, path: &str, text: &str) {
        let dest = self.dir.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, text).unwrap();
    }

    pub fn commit(&self, path: &str, text: &str) -> String {
        self.write(path, text);
        self.git(&["add", "."]);
        self.git(&["commit", "-m", "test(rig): create synthetic tree"]);
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn edit_proof(&self, old: &str, new: &str) {
        self.edit(PROOF, old, new);
    }

    pub fn edit(&self, path: &str, old: &str, new: &str) {
        let report = fs::read_to_string(self.dir.join(path)).unwrap();
        assert!(report.contains(old));
        self.commit(path, &report.replacen(old, new, 1));
    }

    pub fn reject_card(&self, id: &str, from: &str, to: &str, field: &str) {
        self.accept(&self.pr(), "candidata RIG-01");
        self.edit(&format!("docs/planning/prompts/{id}.md"), from, to);
        self.reject(&self.pr(), &format!("{id} {field}"));
    }

    pub fn reject_index(&self, from: &str, to: &str, field: &str) {
        self.accept(&self.pr(), "candidata RIG-01");
        self.edit("ROADMAP.md", from, to);
        self.reject(&self.pr(), field);
    }

    pub fn omit_seven(&self) {
        let old = self.git(&["hash-object", ATTACHMENT]);
        let cases = (1..=18)
            .filter(|n| *n != 7)
            .map(|n| format!("T2.{n}=pass b"))
            .collect::<Vec<_>>()
            .join("\n");
        self.edit(ATTACHMENT, "T2.1=pass b", &cases);
        let new = self.git(&["hash-object", ATTACHMENT]);
        self.edit_proof(&old, &new);
        self.edit_proof("T2=1/1", "T2=17/18");
    }

    pub fn remove_attachment(&self) {
        fs::remove_file(self.dir.join(ATTACHMENT)).unwrap();
        self.git(&["commit", "-am", "test(rig): omit the attachment"]);
    }

    pub fn squash(&self) {
        let tree = self.git(&[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            &self.base,
            "-m",
            "squash",
        ]);
        self.git(&["switch", "--detach", &tree]);
    }

    pub fn pr(&self) -> [&str; 6] {
        ["roadmap", "pr", &self.base, "@head", "1", BRANCH]
    }

    fn run(&self, args: &[&str]) -> Output {
        let head = self.git(&["rev-parse", "HEAD"]);
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(
                args.iter()
                    .map(|a| if *a == "@head" { head.as_str() } else { *a }),
            )
            .current_dir(&self.dir)
            .env("GH_HOST", "example.invalid")
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .output()
            .unwrap()
    }

    pub fn accept(&self, args: &[&str], label: &str) {
        let out = self.run(args);
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            text.contains(label) && text.contains("sem autorização"),
            "{text}"
        );
    }

    pub fn reject(&self, args: &[&str], field: &str) {
        let out = self.run(args);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(field),
            "{out:?}"
        );
    }
}

fn state(i: usize, completed: bool) -> String {
    match (i, completed) {
        (0, true) => format!("Concluída | [Recibo](<{PROOF}>) · [#1]({PR})"),
        (0, false) | (1, true) => "Disponível | —".into(),
        _ => "Aguarda | —".into(),
    }
}

fn card(ids: &[String], i: usize, done: bool) -> String {
    let id = &ids[i];
    let order = i + 1;
    let prior = i
        .checked_sub(1)
        .map(|n| &ids[n])
        .map(|p| format!("[{p}](<{p}.md>) integrada e comprovada."))
        .unwrap_or("Decisão D-44 e integração deste roteiro.".into());
    let next = ids
        .get(order)
        .map(|n| format!("[{n}](<{n}.md>) e todo o restante da fila."))
        .unwrap_or("o encerramento técnico.".into());
    let branch = format!("docs/{}-sample", id.to_lowercase());
    let mark = if done { "x" } else { " " };
    let receipt = if done {
        format!("[Recibo de aceite](<../../evaluation/2026-12-22-rig-01-gpu.md>) · [PR 1]({PR})")
    } else {
        String::new()
    };
    format!(
        "# {id} — Test\n- **Ordem** — {order:03} de 136.\n- **Pré-requisito** — {prior}\n\
        - **Branch** — `{branch}`.\n## Testes obrigatórios\n1. A\n2. B\n3. C\n\
        ## Critérios de aceite bloqueantes\n- [{mark}] one\n- [{mark}] two\n- [{mark}] three\n\
        ## Evidência e retomada\n{receipt}\n**Bloqueio.** Qualquer pendência em `{id}` impede {next}\n"
    )
}

impl Drop for History {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}

#[test]
fn given_a_short_lived_history_when_git_writes_then_maintenance_cannot_outlive_the_fixture() {
    let history = History::new();
    let auto = history.git(&[
        "config",
        "--type=bool",
        "--default=true",
        "maintenance.auto",
    ]);
    let gc = history.git(&["config", "--type=int", "--default=6700", "gc.auto"]);
    assert_eq!(auto, "false");
    assert_eq!(gc, "0");
}

// Migration matrix: keep squashed receipts, allow independent roots, reject
// missing evidence, a second transition, and removal of the active index.
mod society;
