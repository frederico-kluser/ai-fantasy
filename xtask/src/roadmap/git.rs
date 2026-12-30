//! Bind evidence to Git objects. Never replace the checkout or its index.

mod metal;

use std::{env, fs, path::PathBuf, process::Command};

use super::{
    Check, Proposal,
    index::{Link, Row},
    receipt::{Native, Proof},
    require, run,
};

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
    verify_protocols()
}

fn verify_protocols() -> Check<()> {
    for (name, blob) in [
        (
            "docs/architecture/adr/0096-portable-qualification.md",
            "b696446b9e9565d0f4ecffa638fa39d90fe7e636",
        ),
        (
            "docs/engineering/multiplatform-qualification.md",
            "0b89b97f1bc20a22cf33959df5f3ffb6fe1c6bb0",
        ),
        (
            "docs/engineering/gpu-qualification.md",
            "8eec0593ac0eaab404754635509ccd9cd30634c8",
        ),
        (
            "docs/engineering/functional-qualification.md",
            "83f3d31bb4cbd492e4e003c6af088b3246f67ab3",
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
    unchanged(&commit, link, proof, row)?;
    let before = super::index::Plan::read(&file(&proof.base, "ROADMAP.md")?)?;
    let after = super::index::Plan::read(&file(&commit, "ROADMAP.md")?)?;
    let added = after.candidate(&before)?.ok_or("prefixo do squash")?;
    require(
        if link.functional() {
            added.id == row.id && added.title == row.title && added.latest() == Some(link)
        } else {
            added == row
        },
        "prefixo do squash",
    )?;
    Ok(commit)
}

fn unchanged(at: &str, link: &Link, proof: &Proof, row: &Row) -> Check<()> {
    let card = row.card_path();
    let mut args = vec![
        "diff",
        "--quiet",
        at,
        "HEAD",
        "--",
        &link.path,
        &proof.attachment,
    ];
    if link.functional() && row.link.is_some() {
        require(
            scope(&file(at, &card)?) == scope(&file("HEAD", &card)?),
            "ficha alterada",
        )?;
    } else {
        args.push(&card);
    }
    git(&args).map_err(|_| "receipt alterado depois do squash")?;
    Ok(())
}

fn reviewed_ptx(at: &str, memory: bool, module: &str) -> Check<()> {
    let scope = if memory {
        "kernels/probe/reviewed/memory/manifest.txt"
    } else {
        ":(glob)kernels/probe/reviewed/**/manifest.txt"
    };
    let manifests = git(&[
        "grep",
        "-l",
        "-E",
        &format!("^sha256={module}$"),
        at,
        "--",
        scope,
    ])
    .map_err(|_| "module fora dos manifestos revisados")?;
    let dir = manifests
        .lines()
        .next()
        .and_then(|line| line.strip_suffix("manifest.txt"))
        .ok_or("module")?;
    let output = Command::new("git")
        .args([
            "--no-replace-objects",
            "show",
            &format!("{dir}hermeneutic_kernels.ptx"),
        ])
        .output()
        .map_err(|_| "module")?;
    require(
        output.status.success() && crate::ptx::sha(&output.stdout)? == module,
        "module PTX",
    )
}

pub(super) fn tree(at: &str, proof: &Proof, link: &Link, row: &Row) -> Check<()> {
    if link.functional() {
        reviewed_ptx(at, row.id == "VRM-01", &proof.module)?;
    }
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
    )?;
    // The reconstructed tree survives squash even if the source commit
    // is absent from a later checkout. Never look up artifacts in HEAD.
    let memory = row.id.starts_with("VRM-");
    match proof.native {
        Some(Native::Cuda) => reviewed_ptx(&proof.tree, memory, &proof.module),
        Some(Native::Metal) => metal::reviewed(&proof.tree, memory, &proof.module),
        None => Ok(()),
    }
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
