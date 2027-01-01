"""Collect POR-02 on the M1. Verify its sealed directory offline on either host."""
from contextlib import redirect_stdout
from datetime import datetime, timezone
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

from suite import ROOT, WIDTHS, demand, git
from build import LIBRARIES, METAL_VERSION, RUST_VERSION
import margins
import probe
import trace_balance as balance

MODES = tuple(("plain", w) for w in WIDTHS) + (
    ("instrumented", 64), ("balance", 64), ("margins", 64),
)
OPERATIONS = ("export", "import")
INPUTS = ("cut.hcf", "walk.hcw")
OUTPUTS = INPUTS + ("month.hcf", "closed.hcw", "day15.txt", "day30.txt")
PHASES = ("village15", "walk_pause", "walk_close", "village30", "total15", "total30", "total")
GROUPS = tuple((day, mode) for day in (15, 30) for mode in ("fast", "slow"))
EXAMPLE = "check_portable"


def days(first, last, clock=True):
    """JOG-03 plan. HCF1 replays every clock receipt before occupation."""
    for day in range(first, last+1):
        if clock:
            yield 1
        yield 100
        if day in (5, 10, 15, 23):
            yield from [1] * (7 + {10: 2, 15: 1}.get(day, 0))
            yield 100
        elif day in (9, 20):
            yield 1


def batches(operation, width):
    demand(operation in OPERATIONS and width in WIDTHS, "invalid operation or width")
    if operation == "export":
        prefix = [1, *days(1, 15)]
        pause = 7
    else:
        prefix = [1]*16 + list(days(1, 15, False))
        pause = 22
    rows = prefix + [1]*(pause+9) + list(days(16, 30))
    return [(4, n, width) for n in rows]


def diagnostics(mode, operation, width, trace):
    jobs = batches(operation, width)
    if mode != "margins":
        probe.validate(mode, trace, jobs)
        return dict(dispatches=len(jobs))
    reference = [f"Metal device=Apple M1 job=4 rows={n} width={w}\n" for _, n, w in jobs]
    stats = margins.validate("".join(reference), trace)
    # Each measured History dispatch emits exactly eleven lines. Isolate the
    # 59 jobs of the first cut and 39 more of the unmodified continuation.
    rows = trace.splitlines(keepends=True)
    first, last = 59, len(jobs)-39
    demand(len(rows) == len(jobs)*11, "incomplete margins")
    groups = {"total15": range(first), "walk": range(first, last),
              "total30": [*range(first), *range(last, len(jobs))]}
    for name, indexes in groups.items():
        devices = "".join(reference[i] for i in indexes)
        samples = "".join("".join(rows[11*i:11*i+11]) for i in indexes)
        stats[name] = margins.validate(devices, samples)
    return stats


def series(values):
    ordered = sorted(values)
    demand(len(ordered) == 100, "incomplete query series")
    return dict(n=100, first=values[0], mean=sum(values)/100, p50=ordered[49],
                p95=ordered[94], maximum=ordered[-1], zeros=ordered.count(0))


def query_group(lines, day, mode):
    lookup, elapsed = [], []
    for reader in range(100):
        prefix = f"{day},{mode},{reader},"
        row = re.fullmatch(prefix + r"([0-9]+),([0-9]+)\n", next(lines, ""))
        demand(row, "invalid query " + prefix)
        direct, total = map(int, row.groups())
        demand(0 <= direct <= total < 1 << 64, "query time")
        lookup.append(direct)
        elapsed.append(total)
    return dict(lookup_ns=series(lookup), elapsed_ns=series(elapsed)), sum(elapsed)


def timings(phases, queries):
    lines = iter(phases.splitlines(keepends=True))
    demand(next(lines, "") == "phase,ns\n", "phase header")
    durations = {}
    for name in PHASES:
        row = re.fullmatch(name + r",([1-9][0-9]*)\n", next(lines, ""))
        demand(row, "missing phase " + name)
        durations[name] = int(row.group(1))
    demand(next(lines, None) is None, "extra phase")
    lines = iter(queries.splitlines(keepends=True))
    demand(next(lines, "") == "day,mode,reader,lookup_ns,elapsed_ns\n", "query header")
    groups, cost = {}, 0
    for day, mode in GROUPS:
        groups[f"{day}-{mode}"], elapsed = query_group(lines, day, mode)
        cost += elapsed
    demand(next(lines, None) is None, "extra query")
    start, pause, close, finish, cut, month, total = durations.values()
    demand(cut == start and month == start+finish, "scale totals")
    demand(month+pause+close+cost <= total < 1 << 64, "elapsed time")
    return dict(phases=durations, queries=groups)


def read(path):
    demand(path.is_file() and path.resolve() == path, f"invalid file {path.name}")
    limit = (32 if path.name in ("day15.txt", "day30.txt") else 4) << 20
    demand(0 < path.stat().st_size <= limit, f"invalid length {path.name}")
    with path.open("rb") as stream:
        raw = stream.read(limit+1)
    demand(0 < len(raw) <= limit, f"changed length {path.name}")
    return raw


def transfer(folder):
    """Copy only the two bounded inputs. The consumer replays them on the GPU."""
    cut = read(folder/"cut.hcf")
    demand(len(cut) <= 377920 and cut.startswith(b"HCF1LE\r\n\x0f\0\0\0HCJ1LE\r\n"), "HCF1")
    walk = read(folder/"walk.hcw")
    key = b"".join(n.to_bytes(8, "little") for n in (2, 15, 32))
    demand(len(walk) <= 769112 and walk.startswith(b"HCW1LE\r\n"+key), "HCW1")
    return dict(zip(INPUTS, (cut, walk)))


def capacity(level, pressure, ac, disk, internal):
    demand(ac is True, "AC power required")
    demand(66 <= level <= 100 and pressure == 1, "memory pressure")
    # Retain 10 GiB even with another GiB of evidence and temporary files.
    demand(disk >= 11 << 30, "disk margin")
    demand(internal >= 50 << 30, "internal disk margin")


def launch(command, flags, stdout, stderr):
    with subprocess.Popen(command, env=flags, stdout=stdout, stderr=stderr,
                          start_new_session=True) as child:
        try:
            return child.wait(timeout=450)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise


def output(*command):
    return subprocess.check_output(command, text=True, stderr=subprocess.STDOUT, timeout=30).strip()


def validate_machine(info):
    demand(info["machine"] == "Darwin arm64" and info["cpu"] == "Apple M1", "M1 required")
    demand(info["ram"] == str(16 << 30), "unified memory")
    demand(info["metal"] == METAL_VERSION and info["rust"] == RUST_VERSION, "compiler version")
    demand(info["cargo"].startswith("cargo 1.100.1 (") and info["system"] and info["xcode"],
           "toolchain")


def machine():
    info = dict(machine=output("uname", "-sm"), cpu=output("sysctl", "-n", "machdep.cpu.brand_string"),
                ram=output("sysctl", "-n", "hw.memsize"), system=output("sw_vers"),
                xcode=output("xcodebuild", "-version"), rust=output("rustc", "-V"),
                cargo=output("cargo", "-V"), metal=output("xcrun", "metal", "--version").splitlines()[0])
    validate_machine(info)
    return info


def internal_disk():
    mount = "/System/Volumes/Data"
    result = output("df", "-Pk", mount).splitlines()[-1].split()
    demand(result[-1] == mount and result[3].isdigit(), "internal disk sensor")
    return int(result[3])*1024


def snapshot(folder):
    ac = "AC Power" in output("pmset", "-g", "batt").splitlines()[0]
    disk = min(shutil.disk_usage(path).free for path in (folder, os.environ.get("TMPDIR", "/tmp")))
    internal = internal_disk()
    readings = output("sysctl", "-n", "kern.memorystatus_level", "kern.memorystatus_vm_pressure_level")
    level, pressure = map(int, readings.split())
    return [level, pressure, ac, disk, internal]


def flags(mode):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("HC_", "MTL_"))}
    env.update(MTL_SHADER_VALIDATION="0")
    if mode == "instrumented":
        env.update(HC_METAL_REQUIRE_VALIDATION="1", MTL_SHADER_VALIDATION="1",
                   MTL_SHADER_VALIDATION_ENABLE_ERROR_REPORTING="1",
                   MTL_SHADER_VALIDATION_REPORT_TO_STDERR="1")
    return env


def stamp():
    return datetime.now(timezone.utc).isoformat(timespec="microseconds")


def encode(value):
    return (json.dumps(value, sort_keys=True, indent=2)+"\n").encode()


def execute(folder, pair, mode, width, operation):
    """One consumer per direction. Keep logs even on incomplete attempts."""
    target = folder/operation
    command = [*pair, str(width), target]
    if operation == "import":
        command.append(folder.parent/"rtx")
    print(stamp(), folder.name, operation, flush=True)
    margins.await_admission()
    with target.with_suffix(".log").open("x") as log:
        before = snapshot(folder)
        print(json.dumps([stamp(), *before]), file=log, flush=True)
        capacity(*before)
        with target.with_suffix(".out").open("xb") as out, target.with_suffix(".err").open("xb") as err:
            start = time.monotonic_ns()
            code = launch(command, flags(mode), out, err)
            elapsed = time.monotonic_ns()-start
        print(json.dumps([code, elapsed]), file=log, flush=True)
        after = snapshot(folder)
        print(json.dumps([stamp(), *after]), file=log)
        capacity(*after)
        demand(code == 0, "consumer failed")


def measured_time(path):
    first, result, last = map(json.loads, read(path).decode().splitlines())
    code, duration = result
    demand(code == 0 and type(duration) is int and duration > 0, "consumer status or timing")
    for record in (first, last):
        capacity(*record[1:])
        demand(datetime.fromisoformat(record[0]).tzinfo == timezone.utc, "UTC clock")
    return duration


def stable(folder):
    demand(not folder.is_symlink() and folder.is_dir(), "missing output")
    expected = set(OUTPUTS) | {"phases.csv", "queries.csv"}
    demand({f.name for f in folder.iterdir()} == expected, "unexpected output inventory")
    hashes = {name: sha256(read(folder/name)).hexdigest() for name in OUTPUTS}
    demand(hashes["closed.hcw"] != hashes["walk.hcw"], "walk not resolved")
    demand(hashes["cut.hcf"] != hashes["month.hcf"], "month not advanced")
    demand(hashes["day15.txt"] != hashes["day30.txt"], "no new history")
    return hashes


def review(root, mode, width, operation, reference):
    target = root/f"{mode}-{width}"/operation
    elapsed = measured_time(target.with_suffix(".log"))
    expected = f"portable width={width} days=15,30 people=100 queries=400 door=locked\n"
    demand(read(target.with_suffix(".out")) == expected.encode(), "consumer output")
    trace = read(target.with_suffix(".err")).decode()
    stats = diagnostics(mode, operation, width, trace)
    demand(stable(target) == reference, "different simulation outputs")
    times = timings(read(target/"phases.csv").decode(), read(target/"queries.csv").decode())
    demand(times["phases"]["total"] <= elapsed, "inconsistent wall time")
    return dict(times, metal=stats, process_ns=elapsed)


def compare_inputs(root):
    reference = root/"plain-64/export"
    demand(transfer(root/"rtx") == transfer(reference), "checkpoint mismatch with RTX")
    return stable(reference)


def pair_runs(root, mode, width, pair):
    folder = root/f"{mode}-{width}"
    folder.mkdir()
    for operation in OPERATIONS:
        execute(folder, pair, mode, width, operation)
        info = review(root, mode, width, operation, compare_inputs(root))
        print(stamp(), operation, "verified", info["metal"]["dispatches"], flush=True)


def matrix(root, release):
    guard, consumer = release/"hc-guard", release/"examples"/EXAMPLE
    with (root/"probe.log").open("x") as log, redirect_stdout(log):
        probe.identities(root, release, guard, consumer)
    for mode, width in MODES[:4]:
        pair_runs(root, mode, width, (consumer, guard))
    # Reuse each disposable binary for both directions. All builds take place
    # outside the reviewed tree, under the same gates as the Metal suite.
    with TemporaryDirectory() as scratch:
        margins.await_admission()
        capacity(*snapshot(root))
        balanced = balance.build(Path(scratch), root)
        pair_runs(root, "balance", 64, (consumer, balanced))
    with TemporaryDirectory() as scratch:
        capacity(*snapshot(root))
        metered = margins.binaries(Path(scratch), root, read(root/"manifest.json"), EXAMPLE)
        pair_runs(root, "margins", 64, metered)
    logs = read(root/"probe.log").decode().splitlines()
    demand(logs[:2] == ["worker "+probe.digest(guard), "consumer "+probe.digest(consumer)],
           "modified release binaries")


def identities(root):
    raw = read(root/"manifest.json")
    manifest = json.loads(raw)
    demand(manifest["rustc"] == RUST_VERSION and manifest["metal"] == METAL_VERSION,
           "manifest tools")
    pins = {k: v["library"] for k, v in manifest["kernels"].items()}
    demand(pins == LIBRARIES, "Metal libraries")
    plain = read(root/"probe.log").decode().splitlines()
    meter = read(root/"margins.identities").decode().splitlines()
    balanced = read(root/"identities.txt").decode().splitlines()
    for log, label in ((plain, "consumer"), (meter, "metered_consumer")):
        demand(re.fullmatch("worker [a-f0-9]{64}", log[0]), "worker identity")
        demand(re.fullmatch(label + " [a-f0-9]{64}", log[1]), label)
    demand(meter[2] == "manifest "+sha256(raw).hexdigest(), "meter manifest")
    expected = [f"{k} {v} embedded=1" for k, v in LIBRARIES.items()]
    demand(plain[2:] == meter[3:] == expected, "embedded libraries")
    demand(re.fullmatch(r"[a-f0-9]{64} hc-guard", balanced[0]), "balanced worker")
    libraries = [f"{v} {k}.metallib" for k, v in LIBRARIES.items()]
    demand(sorted(balanced[1:]) == sorted(libraries), "balanced libraries")


def files():
    yield from ("ids", "machine.json", "manifest.json", "probe.log", "identities.txt",
                "margins.identities", "rtx/cut.hcf", "rtx/walk.hcw", "summary.json")
    for mode, width in MODES:
        for action in OPERATIONS:
            target = f"{mode}-{width}/{action}"
            for suffix in (".log", ".out", ".err"):
                yield target+suffix
            for name in (*OUTPUTS, "phases.csv", "queries.csv"):
                yield f"{target}/{name}"


def checksums(root):
    # The incoming checksum file is never used as a list of paths.
    return "".join(f"{sha256(read(root/name)).hexdigest()}  {name}\n" for name in files()).encode()


def summary(root):
    revision, tree = read(root/"ids").decode().splitlines()
    demand(re.fullmatch("[a-f0-9]{40}", revision), "technical revision")
    demand(git("rev-parse", revision+"^{tree}") == tree+"\n", "technical tree")
    validate_machine(json.loads(read(root/"machine.json")))
    identities(root)
    reference = compare_inputs(root)
    runs = {}
    for mode, width in MODES:
        key = f"{mode}-{width}"
        runs[key] = {op: review(root, mode, width, op, reference) for op in OPERATIONS}
    return dict(profile="metal-apple-m1", revision=revision, tree=tree, hashes=reference, runs=runs)


def verify(root):
    demand(read(root/"SHA256SUMS") == checksums(root), "changed evidence")
    result = summary(root)
    demand(read(root/"summary.json") == encode(result), "incorrect summary")
    return result


def checkout(revision):
    demand(re.fullmatch("[0-9a-f]{40}", revision), "expected full revision")
    ids = git("rev-parse", "HEAD", "HEAD^{tree}")
    demand(ids.splitlines()[0] == revision and not git("status", "--porcelain"),
           "wrong or modified checkout")
    return ids


def collect(revision, source, root):
    demand(sys.platform == "darwin" and Path.cwd() == ROOT, "run at repository root on macOS")
    demand(ROOT not in root.parents and root != ROOT, "evidence inside checkout")
    ids = checkout(revision)
    host = machine()
    payload = transfer(source)
    root.mkdir(mode=0o700)
    (root/"ids").write_text(ids)
    (root/"machine.json").write_bytes(encode(host))
    (root/"rtx").mkdir(mode=0o700)
    for name, data in payload.items():
        (root/"rtx"/name).write_bytes(data)
    release = Path(os.getenv("CARGO_TARGET_DIR", "target")).resolve()/"release"
    capacity(*snapshot(root))
    matrix(root, release)
    demand(checkout(revision) == ids, "changed checkout")
    demand(transfer(source) == payload, "changed source")
    (root/"summary.json").write_bytes(encode(summary(root)))
    (root/"SHA256SUMS").write_bytes(checksums(root))


def main(args):
    os.umask(0o077)
    os.environ.update(CARGO_NET_OFFLINE="true", CARGO_BUILD_JOBS="1", RUSTUP_AUTO_INSTALL="0",
                      GIT_OPTIONAL_LOCKS="0", GIT_NO_LAZY_FETCH="1", GIT_TERMINAL_PROMPT="0")
    if len(args) == 2 and args[0] == "--verify":
        root = Path(args[1]).resolve()
    else:
        demand(len(args) == 3, "uso: portable.py REV ENTRADA SAÍDA ou portable.py --verify SAÍDA")
        revision, source, path = args
        demand(not Path(path).is_symlink(), "unsafe destination")
        root = Path(path).resolve()
        collect(revision, Path(source).resolve(), root)
    result = verify(root)
    print("verified", result["profile"], result["revision"], "SHA256SUMS", probe.digest(root/"SHA256SUMS"))


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (ValueError, IndexError, TypeError, KeyError, OSError, subprocess.SubprocessError) as error:
        sys.exit(f"Erro: {error} — Solução: preserve a pasta e confira o primeiro desvio")
