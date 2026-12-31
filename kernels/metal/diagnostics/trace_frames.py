"""Supervised HCPR/HCQ6 reads and writes. All modified sources are temporary."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from collect import WIDTHS, command, instrumentation
from frame_lab import AIR, IR, LIB, SOURCE, isolate
from frame_report import validate

CASES = (1, 2, 3, 4, 5, 2, 6, 2, 7, 2, 8, 2, 9, 2, 10)


def build(root, out):
    isolate(root)
    command(root, 'cargo', 'build', '--target-dir', 'target', '--release', '--frozen',
            '-p', 'hermeneutic-driver', '--bin', 'hc-guard')
    target = root / "target/release"
    guard = target / "hc-guard"
    files = list((target / "build").rglob("memory.metallib"))
    if len(files) != 1:
        raise ValueError('identidade da biblioteca de memória')
    manifest = files[0].with_name("manifest.json").read_bytes()
    data = json.loads(manifest)
    expected = dict(entry="hc_memory_v1", llvm=IR, air_input=AIR, library=LIB)
    if data["sources"]["kernels/memory/mod.rs"] != SOURCE or data["kernels"]["memory"] != expected:
        raise ValueError("manifesto de medição")
    binary = guard.read_bytes()
    library = files[0].read_bytes()
    if hashlib.sha256(library).hexdigest() != LIB or binary.count(library) != 1:
        raise ValueError('biblioteca ausente ou duplicada no executor')
    (out / 'manifest.json').write_bytes(manifest)
    (out / 'worker.sha256').write_text(hashlib.sha256(binary).hexdigest()+'\n')
    return guard


def ready():
    free = subprocess.check_output(['memory_pressure', '-Q'], text=True, timeout=5)
    level = subprocess.check_output(['sysctl', '-n', 'kern.memorystatus_vm_pressure_level'],
                                    text=True, timeout=5)
    if int(free.split()[-1].removesuffix('%')) < 66 or level.strip() != "1":
        raise ValueError("pressão de memória antes do ensaio")


def trial(guard, out, tag, request):
    width, case, fault = request
    env = instrumentation()
    env.update(HC_FRAME_WIDTH=str(width), HC_FRAME_CASE=str(case), HC_FRAME_FAULT=str(fault),
               HC_METAL_PUBLICATION_TRACE="1", HC_METAL_CAPACITY_TRACE="1")
    ready()
    result = subprocess.run([guard, "metal"], env=env, cwd=guard.parent,
                            text=True, capture_output=True, timeout=15)
    (out / f"{tag}.log").write_text(result.stderr + result.stdout)
    with (out / "status.txt").open("a") as stream:
        print(tag, result.returncode, file=stream)
    if result.stdout:
        raise ValueError(f"{tag}: saída inesperada")
    try:
        validate(width, case, fault, result.returncode, result.stderr)
    except (ValueError, IndexError, StopIteration) as exc:
        raise ValueError(f"{tag}: medição incompleta ou divergente") from exc


def main():
    if sys.platform != "darwin" or len(sys.argv) not in (2, 3):
        raise ValueError("informe uma pasta nova no Mac")
    mode = sys.argv[2] if len(sys.argv) == 3 else "all"
    if mode not in ("all", "--pilot", "--build-only"):
        raise ValueError("opção inválida")
    os.environ["CARGO_BUILD_JOBS"] = "1"
    out = Path(sys.argv[1]).resolve()
    out.mkdir(mode=0o700)
    ready()
    with tempfile.TemporaryDirectory() as work:
        guard = build(Path(work), out)
        if mode == "--build-only":
            return
        for width in WIDTHS if mode == "all" else [64]:
            cases = (0, *CASES) if mode == "all" else (0, 4)
            for i, case in enumerate(cases):
                trial(guard, out, f"pass-{width}-{i}-{case}", (width, case, 0))
            for case in (0, 4):
                for fault in range(1, 6):
                    trial(guard, out, f"fail-{width}-{case}-{fault}", (width, case, fault))
    print("HCPR/HCQ6 · 48 íntegros e 30 recusas específicas" if mode == "all"
          else "Piloto HCPR/HCQ6 · 2 íntegros e 10 recusas específicas")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve os registros e confira a primeira divergência")
