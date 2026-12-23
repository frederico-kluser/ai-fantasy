//! Closed set of reviewed Rust-generated modules. Validate the entire input
//! before admission, then load only the byte-identical embedded image.

use std::ffi::CStr;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(test)]
mod tests;

const MAX: usize = 1024 * 1024;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bundle {
    receipt: &'static str,
    code: &'static [u8],
}

macro_rules! bundle {
    ($folder:literal) => {{
        const DIR_RECEIPT: &str = include_str!(concat!(
            "../../../../../kernels/probe/reviewed/",
            $folder,
            "manifest.txt"
        ));
        const CODE: &str = concat!(
            include_str!(concat!(
                "../../../../../kernels/probe/reviewed/",
                $folder,
                "hermeneutic_kernels.ptx"
            )),
            "\0"
        );
        Bundle {
            receipt: DIR_RECEIPT,
            code: CODE.as_bytes(),
        }
    }};
}

const PRIMARY: Bundle = bundle!("");
fn release(name: &str) -> Result<Bundle, Issue> {
    match name {
        "" => Ok(PRIMARY),
        "history" => Ok(bundle!("history/")),
        "archive" => Ok(bundle!("archive/")),
        "settlement" => Ok(bundle!("settlement/")),
        "credit" => Ok(bundle!("credit/")),
        "home" => Ok(bundle!("home/")),
        "daily" => Ok(bundle!("daily/")),
        "vital" => Ok(bundle!("vital/")),
        "cohort" => Ok(bundle!("cohort/")),
        "family" => Ok(bundle!("family/")),
        "mind" => Ok(bundle!("mind/")),
        "disposition" => Ok(bundle!("disposition/")),
        "appraisal" => Ok(bundle!("appraisal/")),
        "reason" => Ok(bundle!("reason/")),
        "goal" => Ok(bundle!("goal/")),
        "risk" => Ok(bundle!("risk/")),
        "moral" => Ok(bundle!("moral/")),
        "plan" => Ok(bundle!("plan/")),
        "skill" => Ok(bundle!("skill/")),
        "inventory" => Ok(bundle!("inventory/")),
        "factory" => Ok(bundle!("factory/")),
        "payroll" => Ok(bundle!("payroll/")),
        "market" => Ok(bundle!("market/")),
        "finance" => Ok(bundle!("finance/")),
        "budget" => Ok(bundle!("budget/")),
        "exchange" => Ok(bundle!("exchange/")),
        "relation" => Ok(bundle!("relation/")),
        "milling" => Ok(bundle!("milling/")),
        "customs" => Ok(bundle!("customs/")),
        "journey" => Ok(bundle!("journey/")),
        "entropy" => Ok(bundle!("entropy/")),
        "space" => Ok(bundle!("space/")),
        "pulse" => Ok(bundle!("pulse/")),
        "cast" => Ok(bundle!("cast/")),
        "floor" => Ok(bundle!("floor/")),
        "voice" => Ok(bundle!("voice/")),
        "response" => Ok(bundle!("response/")),
        "impact" => Ok(bundle!("impact/")),
        "chronicle" => Ok(bundle!("chronicle/")),
        "interval" => Ok(bundle!("interval/")),
        "reunion" => Ok(bundle!("reunion/")),
        "insight" => Ok(bundle!("insight/")),
        "menu" => Ok(bundle!("menu/")),
        "utility" => Ok(bundle!("utility/")),
        "verdict" => Ok(bundle!("verdict/")),
        "direction" => Ok(bundle!("direction/")),
        "march" => Ok(bundle!("march/")),
        "play" => Ok(bundle!("play/")),
        "month" => Ok(bundle!("month/")),
        _ => Err(Issue::Manifest),
    }
}

#[cfg(test)]
const PTX: &[u8] = include_bytes!("../../../../../kernels/probe/reviewed/hermeneutic_kernels.ptx");
#[cfg(test)]
const MANIFEST: &str = PRIMARY.receipt;

/// The first unsupported field. Untrusted bytes never appear in diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    /// Missing or unreadable file.
    File,
    /// Artifact size exceeds the diagnostic bound.
    Size,
    /// Unsupported encoding, including an interior NUL.
    Encoding,
    /// Missing or incompatible PTX ISA.
    Version,
    /// Missing, mixed or unexpected target.
    Architecture,
    /// Pointer width is not the qualified width.
    Address,
    /// Missing, extra, renamed or duplicated kernel.
    Symbol,
    /// Unreviewed source, compiler, flag, size or field list.
    Manifest,
    /// Missing or incorrect content digest.
    Digest,
    /// A byte differs even if the same manifest was supplied.
    Content,
    /// Could not compute the independent digest.
    Tool,
}

/// A checked image contains no caller-supplied pointer or path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Image {
    digest: &'static str,
    bytes: &'static CStr,
}
impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Image")
            .field("digest", &self.digest)
            .finish_non_exhaustive()
    }
}

impl Image {
    /// Validate a frozen build directory and recompute the PTX SHA-256.
    /// No context or device is needed for this step.
    ///
    /// # Errors
    ///
    /// Reject any difference from the exact image and recipe bound at build time.
    pub fn open(root: &Path) -> Result<Self, Issue> {
        Self::open_for(root, "")
    }

    /// Open only a known member of the reviewed release, without importing any caller code.
    ///
    /// # Errors
    /// Reject unknown modules or any deviation from the embedded recipe and bytes.
    pub fn open_for(root: &Path, name: &str) -> Result<Self, Issue> {
        let bundle = release(name)?;
        use hermeneutic_schema::batch::Mode;
        if let Some(mode) = [Mode::Play, Mode::Month]
            .into_iter()
            .find(|m| m.image() == name)
        {
            for member in hermeneutic_schema::program::modules(mode) {
                Self::open_for(root, member.image())?;
            }
        }
        let root = root.join(name);
        let ptx = read(&root.join("hermeneutic_kernels.ptx"), MAX)?;
        let receipt = read(&root.join("manifest.txt"), 16 * 1024)?;
        let text = std::str::from_utf8(&receipt).map_err(|_| Issue::Encoding)?;
        let image = verify_bundle(bundle, &ptx, text)?;
        image.check_digest(&ptx)?;
        Ok(image)
    }

    #[cfg(test)]
    pub(super) fn embedded() -> Result<Self, Issue> {
        Self::embedded_for("")
    }
    pub(super) fn embedded_for(name: &str) -> Result<Self, Issue> {
        let bundle = release(name)?;
        verify_bundle(
            bundle,
            &bundle.code[..bundle.code.len() - 1],
            bundle.receipt,
        )
    }

    /// SHA-256 of the exact bytes before adding a terminal NUL.
    #[must_use]
    pub fn digest(self) -> &'static str {
        self.digest
    }

    pub(super) fn bytes(self) -> &'static CStr {
        self.bytes
    }

    fn check_digest(self, bytes: &[u8]) -> Result<(), Issue> {
        // Only the host-side diagnostic spawns this system utility. No path
        // is reopened after validation and no child runs inside the GPU worker.
        let mut child = Command::new("/usr/bin/sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Issue::Tool)?;
        let sent = child.stdin.take().ok_or(Issue::Tool)?.write_all(bytes);
        let result = child.wait_with_output().map_err(|_| Issue::Tool)?;
        if sent.is_err() || !result.status.success() {
            return Err(Issue::Tool);
        }
        if result.stdout != format!("{}  -\n", self.digest).as_bytes() {
            return Err(Issue::Digest);
        }
        Ok(())
    }
}

fn read(path: &Path, limit: usize) -> Result<Vec<u8>, Issue> {
    // Linux x86-64. Avoid blocking on FIFOs even if the path changes
    // between opening and checking the descriptor.
    const O_NONBLOCK: i32 = 0o4000;
    const O_NOFOLLOW: i32 = 0o400000;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK | O_NOFOLLOW)
        .open(path)
        .map_err(|_| Issue::File)?;
    if !file.metadata().map_err(|_| Issue::File)?.is_file() {
        return Err(Issue::File);
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Issue::File)?;
    if bytes.len() > limit {
        return Err(Issue::Size);
    }
    Ok(bytes)
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut matches = text.lines().filter_map(|l| l.strip_prefix(key));
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

fn directive(text: &str, prefix: &str, expected: &str, issue: Issue) -> Result<(), Issue> {
    let mut found = text
        .lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix(prefix));
    if found.next() != Some(expected) || found.next().is_some() {
        return Err(issue);
    }
    Ok(())
}

fn symbols(text: &str, manifest: &str) -> Result<(), Issue> {
    let mut names = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter_map(|s| s.strip_prefix(".visible .entry "))
    {
        names.push(line.split_once('(').ok_or(Issue::Symbol)?.0);
    }
    names.sort_unstable();
    let entries = field(manifest, "entries=").ok_or(Issue::Manifest)?;
    if names.is_empty() || names.join(",") != entries {
        return Err(Issue::Symbol);
    }
    Ok(())
}

fn recipe(receipt: &str, manifest: &'static str) -> Result<&'static str, Issue> {
    for (key, error) in [
        ("cpu=", Issue::Architecture),
        ("target=", Issue::Architecture),
        ("ptx=", Issue::Version),
        ("address=", Issue::Address),
        ("entries=", Issue::Symbol),
        ("sha256=", Issue::Digest),
    ] {
        if field(receipt, key) != field(manifest, key) {
            return Err(error);
        }
    }
    if receipt != manifest {
        return Err(Issue::Manifest);
    }
    field(manifest, "sha256=").ok_or(Issue::Digest)
}

#[cfg(test)]
fn verify(data: &[u8], receipt: &str) -> Result<Image, Issue> {
    verify_bundle(PRIMARY, data, receipt)
}

fn verify_bundle(bundle: Bundle, data: &[u8], receipt: &str) -> Result<Image, Issue> {
    if data.len() > MAX {
        return Err(Issue::Size);
    }
    if data.contains(&0) {
        return Err(Issue::Encoding);
    }
    let text = std::str::from_utf8(data).map_err(|_| Issue::Encoding)?;
    directive(text, ".version ", "7.8", Issue::Version)?;
    // LLVM can widen a by-value Rust aggregate despite the target flag.
    if text.contains(".b128") {
        return Err(Issue::Version);
    }
    directive(text, ".target ", "sm_89", Issue::Architecture)?;
    directive(text, ".address_size ", "64", Issue::Address)?;
    symbols(text, bundle.receipt)?;
    let digest = recipe(receipt, bundle.receipt)?;
    let bytes = CStr::from_bytes_with_nul(bundle.code).map_err(|_| Issue::Encoding)?;
    if data != bytes.to_bytes() {
        return Err(Issue::Content);
    }
    Ok(Image { digest, bytes })
}
