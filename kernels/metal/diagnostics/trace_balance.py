"""Verify Metal FFI identities in a private worker with the production supervisor."""
from dataclasses import dataclass
from pathlib import Path
import hashlib
import os
import re
import subprocess
import sys
import tempfile

from balance_bind import isolate
from collect import REJECTION, REPO, WIDTHS, command

TAKES = (1, 2, 3, 4, 5, 2, 6, 2, 7, 2, 8, 2, 9, 2, 10)
PASSES = (0, 2, 2, 1, 2, 0, 0, 0, 1, 1, 1)
FAULTS = {
    "omit": "live", "twice": "identity", "identity": "identity", "pool": "lifo",
    "dispatch": "api", "end": "commit", "submit": "completion", "completion": "inflight",
}


@dataclass(frozen=True)
class Plan:
    pools: int = 1
    copied: int = 1
    length: int = 0
    blit: int = 0
    retain: int = 0
    empty: int = 0
    discarded: int = 0


def report(cmd, compute, plan=Plan()):
    job, rows, width = cmd
    held = job == 7
    commands = compute + plan.blit + plan.empty
    submitted = commands - plan.empty - plan.discarded
    queues = commands - plan.retain + int(plan.retain > 0)
    counts = dict(pool=plan.pools, device=1, data=1, library=1, function=1, pipeline=1,
                  queue=queues, retain=plan.retain, bytes=plan.copied, length=plan.length,
                  command=commands, compute=compute, blit=plan.blit)
    live = {"pool", "device", "pipeline", "bytes"} if held else set()
    delta = " ".join(f"{k}={n}/{n - int(k in live)}" for k, n in counts.items())
    return (f"Metal balance job={job} rows={rows} width={width} held={str(held).lower()} "
            f"{delta} submitted={submitted} completed={submitted} empty={plan.empty} "
            f"discarded={plan.discarded} open={len(live)}")


def history():
    records = []
    for w in WIDTHS:
        records.extend([
            report((1, 1025, w), 1),
            report((2, 257, w), 3, Plan(copied=7, blit=7)),
            report((5, 1, w), 47, Plan(pools=48, discarded=1)),
            report((7, 47, w), 47, Plan(pools=48)),
            report((5, 1, w), 48, Plan(pools=49, discarded=1)),
            report((5, 1, w), 64, Plan(pools=65)),
        ])
        for case in TAKES:
            records.append(report((6, case, w), PASSES[case], Plan(copied=int(case != 5))))
        records.append(report((3, 1025, w), 1))
    return records


def reader(width, enabled=True):
    passes = 2 + int(enabled)
    plan = Plan(pools=2 + passes, copied=0, length=3 + passes, empty=1)
    return report((8 + int(enabled), 257, width), passes, plan)


def arena(width):
    plan = Plan(pools=10004, copied=6, length=3, blit=7, retain=10002)
    return report((10, 1, width), 10002, plan)


def pressure(text):
    def stable(line):
        return re.sub(r" (grant|ack|max|stop|exit)_us=[0-9]+", "", line)
    def rows(data):
        return [stable(s) for s in data.splitlines() if s.startswith("Metal pressure ")]
    reference = (REPO / "docs/evaluation/2026-12-30-vrm-07-sim.txt").read_text()
    if len(rows(text)) != 12 or rows(text) != rows(reference):
        raise ValueError("supervisor pressure matrix")


def check(expected, text):
    actual = [s for s in text.splitlines() if s.startswith("Metal balance ")]
    if actual != expected:
        raise ValueError("resource balances")


def admit():
    output = subprocess.check_output(["sysctl", "-n", "kern.memorystatus_level",
                                      "kern.memorystatus_vm_pressure_level"], text=True)
    free, pressure_level = map(int, output.split())
    print(f"free={free} pressure={pressure_level}", flush=True)
    if free < 66 or pressure_level != 1:
        raise ValueError("memory pressure")


def check_images(executable, images, pins):
    digests = {name: hashlib.sha256(data).hexdigest() for name, data in images}
    if not pins or digests != pins or len(images) != len(pins):
        raise ValueError("reviewed Metal libraries")
    if any(executable.count(data) != 1 for _, data in images):
        raise ValueError("embedded Metal libraries")


def build(root, out):
    admit()
    isolate(root)
    command(root, "cargo", "build", "--target-dir", "target", "--release", "--frozen",
            "--jobs", "1", "-p", "hermeneutic-driver", "--bin", "hc-guard")
    guard = root / "target/release/hc-guard"
    libraries = sorted((root / "target/release/build").rglob("*.metallib"))
    sys.path.insert(0, str(REPO / "kernels/metal"))
    from build import LIBRARIES
    check_images(guard.read_bytes(), [(f.stem, f.read_bytes()) for f in libraries], LIBRARIES)
    with (out / "identities.txt").open("x") as log:
        for path in [guard, *libraries]:
            print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name, file=log)
    return guard


def machine(tag, text, expected):
    def devices(data):
        return [s for s in data.splitlines() if s.startswith(("Metal device=", "Metal HCPR device="))]
    if tag == "history":
        pressure(text)
        reference = (REPO / "docs/evaluation/2026-12-30-vrm-07-sim.txt").read_text()
        start = reference.index("Metal device=Apple M1 job=1 rows=1025 width=64\n")
        end = reference.index("Metal device=Apple M1 job=3 rows=4 width=64\n")
        wanted = devices(reference[start:end])
    elif tag == "partial":
        grants = re.findall(r"^Metal supervisor grant=([0-9]+) ", text, re.MULTILINE)
        if grants != ["1", "2", "3", "5"]:
            raise ValueError("partial reservation grants")
        wanted = []
    else:
        wanted = ["Metal device=Apple M1 " + " ".join(expected[0].split()[2:5])]
    if devices(text) != wanted:
        raise ValueError(f"unexpected device {tag}")


def diagnostics(tag):
    if tag == "partial":
        return ["Metal balance partial=2"], [], "Allocation"
    if tag in FAULTS:
        message = f"Metal balance fault={tag} rejected={FAULTS[tag]}"
        return [], [message], "Verification"
    return [], [], None


def validate(tag, call, expected):
    machine(tag, call.stderr, expected)
    before, after, reason = diagnostics(tag)
    if call.stdout or call.returncode != int(reason is not None):
        raise ValueError(f"unexpected process result {tag}")
    errors = [line for line in call.stderr.splitlines() if line.startswith("Erro:")]
    wanted = []
    if reason:
        wanted = [REJECTION.replace("Verification", reason), REJECTION.replace("Verification", "Dispatch")]
    if errors != wanted:
        raise ValueError(f"unexpected diagnostics {tag}")
    check(before + expected + after, call.stderr)


def trial(guard, out, tag, args, expected):
    admit()
    env = {k: v for k, v in os.environ.items() if not k.startswith(("MTL_", "HC_METAL_", "HC_BALANCE_"))}
    env["HC_METAL_ARENA_TRANSFERS"] = "1"
    if tag in FAULTS:
        env["HC_BALANCE_FAULT"] = tag
    if tag == "partial":
        env["HC_BALANCE_PARTIAL"] = "1"
    call = subprocess.run([guard, *args], env=env, text=True, cwd=guard.parent,
                          capture_output=True, timeout=120 if tag == "history" else 15)
    (out / f"{tag}.log").write_text(call.stderr + call.stdout)
    with (out / "status.txt").open("a") as log:
        print(tag, call.returncode, "hc-guard", *args, file=log)
    validate(tag, call, expected)
    print(f"validated={tag} exit={call.returncode}", flush=True)


def suite(guard, out):
    trial(guard, out, "history", ["metal"], history())
    for width in WIDTHS:
        basic = ["metal-memory", "257", str(width)]
        trial(guard, out, f"step-{width}", basic, [reader(width, False)])
        trial(guard, out, f"reader-{width}", basic + ["--reader"], [reader(width)])
        trial(guard, out, f"arena-{width}", ["metal-arenas", str(width)], [arena(width)])
    args = ["metal-memory", "257", "64", "--reader"]
    incomplete = report((9, 257, 64), 0, Plan(pools=2, copied=0, length=2, empty=1))
    trial(guard, out, "partial", args, [incomplete])
    for fault in FAULTS:
        trial(guard, out, fault, args, [reader(64)])
    trial(guard, out, "restored", args, [reader(64)])
    admit()
    print("balance=ok closed=82 held=3 partial=1 injected=8")


def main():
    if sys.platform != "darwin" or len(sys.argv) != 2:
        raise ValueError("esperado um diretório novo no macOS")
    out = Path(sys.argv[1]).resolve()
    out.mkdir(mode=0o700)
    with tempfile.TemporaryDirectory() as scratch:
        suite(build(Path(scratch), out), out)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve os registros e confira a primeira divergência")
