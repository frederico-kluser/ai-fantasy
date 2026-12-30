"""Run the five controlled failures in a private copy of the Metal driver."""
from pathlib import Path
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
REJECTION = "Erro: falha Metal (Verification) — Solução: confira a GPU, os limites e a compilação local"
WIDTHS = (64, 128, 256)


def valid(case, width, status, log):
    if width not in WIDTHS or case not in range(10) or status != case % 2:
        return False
    code = (1 << (case // 2)) if case % 2 else 0
    expected = [
        f"Metal shader_validation=enabled entry=hc_dispatch_v1 width={width}",
        f"Metal device=Apple M1 job=1 rows=257 width={width}",
        f"Metal diagnostic case={case} result={code} width={width}",
    ]
    if code:
        expected.append(REJECTION)
    first, _, tail = log.partition("\n")
    banner = (r"[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3} "
              r"hc-guard\[[0-9]+:[0-9]+\] Metal GPU Validation Enabled")
    return re.fullmatch(banner, first) is not None and tail == "\n".join(expected) + "\n"


def change(file, old, new):
    text = file.read_text()
    if text.count(old) != 1:
        raise ValueError(f"origem de teste incompatível em {file.name}")
    file.write_text(text.replace(old, new))


def copy_sources(root):
    for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
        shutil.copy(REPO / name, root)
    for name in [".cargo", "crates", "kernels", "xtask"]:
        shutil.copytree(REPO / name, root / name,
                        ignore=shutil.ignore_patterns("target", "__pycache__"))


def isolate(root):
    copy_sources(root)
    driver = root / "crates/driver/src"
    metal = driver / "device/metal"
    trials = root / "kernels/metal/diagnostics"
    shutil.copy(trials / "frame.rs", metal / "frame.rs")
    change(metal / "worker.rs", "1 => (dispatch(rows, width)?, vec![]),",
           "1 if rows == 257 => run_diagnostic(rows, width)?,\n        1 => (dispatch(rows, width)?, vec![]),")
    with (metal / "worker.rs").open("a") as target:
        target.write((trials / "worker.rs.in").read_text())
    with (metal / "supervisor.rs").open("a") as target:
        target.write((trials / "supervisor.rs.in").read_text())
    change(metal / "mod.rs", "pub use supervisor::{check,", "pub use supervisor::{diagnose, check,")
    change(driver / "bin/hc-guard/main.rs", """[64, 128, 256]
                    .into_iter()
                    .try_for_each(|width| metal::check(&path, width))""", "metal::diagnose(&path)")
    return metal


def command(root, *args):
    subprocess.run(args, cwd=root, check=True, timeout=180)


def prepare(root, out):
    metal = isolate(root)
    shader = root / "kernels/metal/diagnostics/checks.metal"
    library = metal / "checks.metallib"
    command(root, "xcrun", "metal", "-Werror", "-c", str(shader), "-o", "checks.air")
    command(root, "xcrun", "metallib", "checks.air", "-o", str(library))
    command(root, "xcrun", "metal-validate", "--app-store", str(library))
    command(root, "cargo", "build", "--target-dir", "target", "--release", "--frozen",
            "-p", "hermeneutic-driver", "--bin", "hc-guard")
    guard = root / "target/release/hc-guard"
    if guard.read_bytes().count(library.read_bytes()) != 1:
        raise ValueError("biblioteca ausente ou duplicada no executor")
    with (out / "identities.txt").open("x") as stream:
        for file in [shader, library, guard]:
            print(hashlib.sha256(file.read_bytes()).hexdigest(), file.name, file=stream)
    return guard


def instrumentation():
    env = {k: v for k, v in os.environ.items() if not k.startswith("MTL_SHADER_VALIDATION")}
    env.update(HC_METAL_REQUIRE_VALIDATION="1", MTL_SHADER_VALIDATION="1",
               MTL_SHADER_VALIDATION_ENABLE_ERROR_REPORTING="1",
               MTL_SHADER_VALIDATION_REPORT_TO_STDERR="1",
               HC_CONTROL_CASE="", HC_CONTROL_WIDTH="")
    return env


def trial(guard, out, case, width):
    env = instrumentation()
    env.update(HC_CONTROL_CASE=str(case), HC_CONTROL_WIDTH=str(width))
    result = subprocess.run([guard, "metal"], env=env, capture_output=True,
                            cwd=guard.parent, text=True, timeout=15)
    file = out / f"case-{case}-{width}.log"
    file.write_text(result.stderr + result.stdout)
    with (out / "status.txt").open("a") as stream:
        print(file.name, result.returncode, file=stream)
    if result.stdout or not valid(case, width, result.returncode, result.stderr):
        raise ValueError(f"saída inesperada em {file.name}")


def main():
    if sys.platform != "darwin" or len(sys.argv) != 2:
        raise ValueError("esperado um diretório novo no macOS")
    out = Path(sys.argv[1]).resolve()
    out.mkdir(mode=0o700)
    with tempfile.TemporaryDirectory() as scratch:
        guard = prepare(Path(scratch), out)
        for case in range(10):
            for width in WIDTHS:
                trial(guard, out, case, width)
    print("Metal · 15 controles íntegros e 15 recusas confirmadas")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: confira os controles e preserve os registros")
