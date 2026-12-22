//! Compare resolved Cargo graphs with reviewed target-specific inventories.

use std::path::Path;
use std::process::Command;

struct Inventory {
    manifest: &'static str,
    target: &'static str,
    expected: &'static str,
}

const HOST: Inventory = Inventory {
    manifest: "Cargo.toml",
    target: "x86_64-unknown-linux-gnu",
    expected: include_str!("../inventory/host.txt"),
};

const DEVICE: Inventory = Inventory {
    manifest: "kernels/Cargo.toml",
    target: "nvptx64-nvidia-cuda",
    expected: include_str!("../inventory/device.txt"),
};

/// First discrepancy in a resolved graph.
#[derive(Debug)]
pub struct Mismatch {
    /// Target under inspection.
    pub target: &'static str,
    /// One-based line of the changed edge.
    pub line: usize,
}

/// Check the entire inventory, including the labels on build and development edges.
pub fn verify(target: &'static str, expected: &str, actual: &str) -> Result<(), Mismatch> {
    if !expected.trim().is_empty() && expected == actual {
        return Ok(());
    }
    let same = expected
        .split('\n')
        .zip(actual.split('\n'))
        .take_while(|(left, right)| left == right)
        .count();
    Err(Mismatch {
        target,
        line: same + 1,
    })
}

fn resolve(root: &Path, manifest: &str, target: &str) -> Result<String, String> {
    let result = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["tree", "--manifest-path", manifest, "--target", target])
        .args(["--workspace", "--all-features", "--frozen", "--no-dedupe"])
        .args(["--charset", "ascii", "--color", "never"])
        .args([
            "--edges",
            "normal,build,dev",
            "-f",
            "{p} | {l} | features=[{f}]",
        ])
        .output()
        .map_err(|err| format!("Cargo indisponível para {target} ({err})"))?;
    if !result.status.success() || !result.stderr.is_empty() {
        return Err(format!(
            "resolução de {manifest} para {target} incompleta ou com avisos"
        ));
    }
    let text = String::from_utf8(result.stdout)
        .map_err(|_| format!("inventário de {target} fora de UTF-8"))?;
    let prefix = format!("({}/", root.display());
    Ok(text.replace(&prefix, "(./"))
}

fn check(root: &Path, plan: &Inventory, target: &'static str) -> Result<String, String> {
    let inventory = resolve(root, plan.manifest, target)?;
    verify(target, plan.expected, &inventory).map_err(|diff| {
        format!(
            "{} diverge em {}, linha {}",
            plan.manifest, diff.target, diff.line
        )
    })?;
    Ok(format!("{} [{target}]\n{inventory}", plan.manifest))
}

/// Inspect the selected targets and the union of every platform-specific edge.
/// Return output only after all four inventories have passed.
pub fn audit(root: &Path) -> Result<String, String> {
    let mut report = String::new();
    for plan in [HOST, DEVICE] {
        report.push_str(&check(root, &plan, plan.target)?);
        report.push_str(&check(root, &plan, "all")?);
    }
    Ok(report)
}
