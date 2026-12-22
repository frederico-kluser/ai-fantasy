//! Bind evidence to Git objects. Never replace the checkout or its index.

use std::{env, fs, path::PathBuf, process::Command};

use super::{Check, Proposal, index::Link, index::Row, receipt::Proof, require, run};

pub(super) fn git(args: &[&str]) -> Check<String> {
    run(
        Command::new("git").arg("--no-replace-objects").args(args),
        "git",
    )
}

pub(super) fn rev(name: &str) -> Check<String> {
    git(&["rev-parse", "--verify", name])
}

pub(super) fn file(reference: &str, path: &str) -> Check<String> {
    git(&["show", &format!("{reference}:{path}")]).map_err(|_| format!("arquivo {path}"))
}

pub(super) fn checkout() -> Check<()> {
    let top = git(&["rev-parse", "--show-prefix"]).map_err(|e| {
        if e == "git" {
            "fora de um repositório git".to_string()
        } else {
            e
        }
    })?;
    require(top.is_empty(), "checkout fora da raiz")?;
    require(
        git(&["status", "--porcelain"])?.is_empty(),
        "checkout com alterações",
    )?;
    for (name, blob) in [
        (
            "docs/engineering/gpu-qualification.md",
            "8eec0593ac0eaab404754635509ccd9cd30634c8",
        ),
        (
            "docs/architecture/adr/0090-native-gpu-engine.md",
            "b7b3ebac4299ccdcf0dbac6c98625fa775ba2262",
        ),
    ] {
        require(
            rev(&format!("HEAD:{name}"))? == blob,
            format!("protocolo {name}"),
        )?;
    }
    Ok(())
}

pub(super) fn read(link: &Link, id: &str) -> Check<Proof> {
    let report = file("HEAD", &link.path).map_err(|_| "receipt")?;
    let proof = Proof::parse(id, link, &report)?;
    let blob = rev(&format!("HEAD:{}", proof.attachment)).map_err(|_| "attachment")?;
    require(blob == proof.blob, "blob")?;
    let contents = file("HEAD", &proof.attachment)?;
    proof.verify(id, &contents)?;
    Ok(proof)
}

pub(super) fn proposal(pr: &Proposal<'_>, proof: &Proof, branch: &str, link: &Link) -> Check<()> {
    require(pr.number == link.number, "pr")?;
    require(pr.branch == branch, "branch")?;
    require(pr.base == proof.base, "base")?;
    require(
        proof.revision != pr.base && proof.revision != pr.head,
        "revision",
    )?;
    for (older, newer) in [(pr.base, &*proof.revision), (&*proof.revision, pr.head)] {
        git(&["merge-base", "--is-ancestor", older, newer]).map_err(|_| "revision ancestral")?;
    }
    require(
        rev(&format!("{}^{{tree}}", proof.revision))? == proof.tree,
        "revision tree",
    )?;
    require(
        rev(&format!("{}^{{tree}}", pr.head))? == rev("HEAD^{tree}")?,
        "checkout tree",
    )
}

pub(super) fn integration(reference: &str, proof: &Proof, link: &Link, row: &Row) -> Check<String> {
    let commit = git(&[
        "log",
        "--first-parent",
        "--diff-filter=A",
        "-1",
        "--format=%H",
        reference,
        "--",
        &link.path,
    ])?;
    require(!commit.is_empty(), "squash ausente")?;
    let parents = git(&["show", "-s", "--format=%P", &commit])?;
    require(parents == proof.base, "base do squash")?;
    git(&[
        "diff",
        "--quiet",
        &commit,
        "HEAD",
        "--",
        &link.path,
        &proof.attachment,
        &row.card_path(),
    ])
    .map_err(|_| "receipt alterado depois do squash")?;
    let before = super::index::Plan::read(&file(&proof.base, "ROADMAP.md")?)?;
    let after = super::index::Plan::read(&file(&commit, "ROADMAP.md")?)?;
    require(after.candidate(&before)? == Some(row), "prefixo do squash")?;
    Ok(commit)
}

pub(super) fn tree(at: &str, proof: &Proof, link: &Link, row: &Row) -> Check<()> {
    let card = row.card_path();
    let base = file(&proof.base, &card)?;
    let proposed = file(at, &card)?;
    require(scope(&base) == scope(&proposed), "ficha da base alterada")?;
    let scratch = Scratch::new()?;
    scratch.git(&["read-tree", at])?;
    scratch.git(&[
        "restore",
        "--staged",
        &format!("--source={}", proof.base),
        "--",
        "ROADMAP.md",
        &row.card_path(),
        &link.path,
        &proof.attachment,
    ])?;
    require(
        scratch.git(&["write-tree"])? == proof.tree,
        "tree diferente da revisão ensaiada",
    )
}

// A fresh directory prevents symlink substitution of the scratch index.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Check<Self> {
        let name = format!("hc-index-{}", std::process::id());
        let path = env::temp_dir().join(name);
        fs::create_dir(&path).map_err(|_| "índice temporário indisponível")?;
        Ok(Self(path))
    }

    fn git(&self, args: &[&str]) -> Check<String> {
        let mut command = Command::new("git");
        command.env("GIT_INDEX_FILE", self.0.join("index"));
        run(
            command.arg("--no-replace-objects").args(args),
            "git índice temporário",
        )
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scope(card: &str) -> Vec<String> {
    card.lines()
        .filter(|s| !s.is_empty() && !s.starts_with("[Recibo de aceite]"))
        .map(|s| s.replacen("- [x] ", "- [ ] ", 1))
        .collect()
}
