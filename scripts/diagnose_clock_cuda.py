#!/usr/bin/env -S python3 -IB
"""Collect one cold, supervised clock series. Run from the measured checkout.

Set CARGO_TARGET_DIR and COMPUTE_SANITIZER. Arguments: tool, ordinary CUDA
collection and a new results directory. Never pass the child process directly.
"""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve()
sys.path.insert(0, str(HERE.parent))
import clock_sanitizer as review
from clock_profiles import read, require, cuda_bundle, inspection, inventory


def flags(tool):
    require(tool in review.SUMMARIES, "ferramenta desconhecida")
    extra = {
        "memcheck": ["--leak-check", "full", "--padding", "16"],
        "racecheck": ["--racecheck-report", "all", "--racecheck-num-workers", "1"],
    }
    return ["--tool", tool, "--target-processes", "all",
            "--target-processes-filter", "hc-guard", "--print-session-details",
            "--show-backtrace", "device", "--nvtx", "no", "--demangle", "no",
            "--launch-timeout", "10", *extra.get(tool, [])]


def pause(request_us):
    """Space out successive processes, without altering a running monitor."""
    if request_us >= 2_500_000:
        return 10
    if request_us >= 2_250_000:
        return 4
    return 1 if request_us >= 2_100_000 else 0.2


def sensors():
    mem = Path("/proc/meminfo").read_text().split("MemAvailable:")[1].split()[0]
    psi = Path("/proc/pressure/memory").read_text().split("full ")[1].split("total=")[1]
    return int(mem)//1024, int(psi.split()[0])


def ready():
    """Limit additional waiting before the supervisor starts. Never retry a job."""
    start = time.monotonic()
    while time.monotonic() - start < 180:
        ram, before = sensors()
        require(ram > 10752 and shutil.disk_usage(".").free > 12 << 30, "margem de RAM ou disco")
        time.sleep(0.35)
        ram, after = sensors()
        require(ram > 10752 and 0 <= after-before < 50000, "pressão de memória")
        if after-before < 1800 and ram > 16000:
            raw = subprocess.check_output(
                ["nvidia-smi", "--query-gpu=utilization.gpu,memory.used",
                 "--format=csv,noheader,nounits"], timeout=2)
            gpu, used = map(int, raw.split(b","))
            if 0 <= gpu <= 45 and 0 <= used < 800:
                return ram, after-before, gpu, used
        time.sleep(0.5)
    raise ValueError("janela de admissão indisponível")


def identities(inventory_text, worker, consumer):
    def digest(path):
        with path.open("rb") as source:
            return hashlib.file_digest(source, "sha256").hexdigest()
    a, b = digest(worker), digest(consumer)
    require(inventory_text.decode().splitlines()[-2:] == [f"worker {a}", f"consumer {b}"],
            "executáveis divergentes da coleta comum")
    return f"{b}\n{a}\n".encode()


def admit(root):
    trace = read(root/"clock.err")
    prior = re.findall(rb" request_us=(\d+) ", trace)
    request = int(prior[-1]) if prior else 0
    start = time.monotonic_ns()
    time.sleep(pause(request))
    sample = ready()
    elapsed = (time.monotonic_ns()-start)//1000
    with (root/"admission").open("a") as log:
        print(len(prior)+1, request, elapsed, *sample, file=log)
    require(len(prior) < 69, "despacho excedente")
    path = root/f"child-{len(prior)+1:02d}"
    path.touch(exist_ok=False)
    return path


def supervise(args):
    """The consumer invokes this wrapper once per dispatch with its original pipes."""
    require(len(args) == 2 and args[0] == "simulate", "perfil CUDA de referência obrigatório")
    root = Path(os.environ["HC_DIAGNOSTICS"])
    tool = read(root/"tool").decode().strip()
    worker = Path(os.environ["CARGO_TARGET_DIR"])/"release/hc-guard"
    report = admit(root)
    command = [os.environ["COMPUTE_SANITIZER"], *flags(tool), "--log-file", report, worker, *args]
    result = subprocess.run(command)
    require(result.returncode == 0, f"diagnóstico interrompido (código {result.returncode})")
    versions = tuple(zip(("CUDA version", "Display Driver version"), read(root/"versions").decode().splitlines()))
    require(len(versions) == 2, "versões ausentes")
    review.child_report(report, tool, versions)


def prepare(tool, normal, root):
    flags(tool)
    data = cuda_bundle(normal)
    ids = subprocess.check_output(["git", "rev-parse", "HEAD", "HEAD^{tree}"])
    require(ids == data["ids"] and not subprocess.check_output(["git", "status", "--porcelain"]),
            "árvore divergente da coleta comum")
    profile = inspection(data)
    inventory(data["tools"], profile[1])
    release = Path(os.environ["CARGO_TARGET_DIR"])/"release"
    worker, consumer = release/"hc-guard", release/"examples/check_clock"
    hashes = identities(data["tools"], worker, consumer)
    version = subprocess.check_output([os.environ["COMPUTE_SANITIZER"], "--version"])
    root.mkdir(mode=0o700)
    (root/"ids").write_bytes(ids)
    (root/"tool").write_text(tool+"\n")
    (root/"tools").write_bytes(version+hashes)
    versions = review.inventory(root, data["tools"], profile[0])
    (root/"versions").write_text("".join(v+"\n" for _, v in versions))
    return consumer, data


def collect(tool, normal, root):
    require(Path.cwd() not in root.resolve().parents, "use uma pasta externa")
    consumer, data = prepare(tool, normal, root)
    env = dict(os.environ, HC_DIAGNOSTICS=str(root.resolve()), CUDA_MODULE_LOADING="EAGER",
               CUDA_MODULE_DATA_LOADING="EAGER", CUDA_BINARY_LOADER_THREAD_COUNT="2")
    with (root/"clock.out").open("xb") as output, (root/"clock.err").open("xb") as trace:
        start = time.monotonic_ns()
        result = subprocess.run([consumer, HERE, "cuda-rtx-4070-laptop"],
                                env=env, stdout=output, stderr=trace)
        elapsed = (time.monotonic_ns()-start)//1000
    (root/"elapsed").write_text(f"total_us={elapsed}\n")
    (root/"status").write_text(f"{result.returncode}\n")
    require(result.returncode == 0, "série interrompida")
    require(read(root/"clock.out") == data["plain.out"], "saída divergente")
    review.reports(root, 69)
    print(tool, "69 relatórios, saída idêntica. Confira a telemetria com clock_sanitizer.py.")


if __name__ == "__main__":
    os.umask(0o077)
    try:
        if sys.argv[1:2] == ["simulate"]:
            supervise(sys.argv[1:])
        else:
            require(len(sys.argv) == 4, "uso: diagnose_clock_cuda.py FERRAMENTA RTX DESTINO")
            collect(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]))
    except (OSError, ValueError, KeyError, IndexError, subprocess.SubprocessError) as error:
        sys.exit(f"Erro: {error} — Solução: confira o perfil, os recursos e os registros da série")
