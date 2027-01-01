#!/usr/bin/env -S python3 -IB
"""POR-02. Collect one CUDA route, or verify it offline in the measured checkout."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve()
sys.path.insert(0, str(HERE.parent))
import clock_profiles as clock
import clock_sanitizer as review
from diagnose_clock_cuda import flags, identities, ready, pause

read, require = clock.read, clock.require


def day(index, tick):
    work = [("clock", 1)] if tick else []
    work.append(("resident", 100))
    if index in (5, 10, 15, 23):
        work.extend([("planning", 1), ("geography", 1), ("planning", 1)] * 2)
        work.append(("encounter", 1))
        work.extend([("trade", 1)] * {10: 2, 15: 1}.get(index, 0))
        work.append(("resident", 100))
    if index in (9, 20):
        work.append(("production" if index == 9 else "trade", 1))
    return work


def plan(resume):
    """Expected sequence independent of both traces. Only daily batches have 100 rows."""
    replay = [("clock", 1)] * (15 if resume else 0)
    work = replay + [("geography", 1)]
    for index in range(1, 16):
        work.extend(day(index, not resume))
    work.extend([("geography", 1), ("planning", 1)] * 2)
    work.extend(replay)
    work.extend([("planning", 1), ("clock", 1), ("resident", 1)] * 3)
    work.extend([("planning", 1)] * 3)
    for index in range(16, 31):
        work.extend(day(index, True))
    return work


def modules(work):
    result = {}
    for name in sorted({name for name, _ in work}):
        root = Path("kernels/probe/reviewed")/name
        digest = clock.sha(read(root/"hermeneutic_kernels.ptx"))
        require(f"sha256={digest}" in read(root/"manifest.txt").decode().splitlines(),
                f"manifesto de {name}")
        result[name] = digest
    return result


def check(line, rows, width, module, stats):
    clock.launch(line, (4, rows, width), module, stats)
    require(" gpu_ns=0 " not in line and " wall_us=0 " not in line, "tempo de execução nulo")


def telemetry(trace, resume, width, images, profile):
    work, pending, count = plan(resume), [], 0
    stages = {"village15": {}, "walk": {}, "village30": {}}
    for line in trace.splitlines():
        if not line.startswith("model="):
            pending.append(line)
            continue
        require(count < len(work), "despacho excedente")
        header, _, dispatch = line.partition(" module=")
        require(clock.profile(header) == profile, "perfil CUDA divergente")
        stage = "village30" if count >= len(work)-39 else ("walk" if count >= 59 else "village15")
        stats = stages[stage]
        clock.session(pending, stats, profile[3])
        name, rows = work[count]
        check(dispatch, rows, width, images[name], stats)
        stats["dispatches"] = stats.get("dispatches", 0)+1
        pending.clear()
        count += 1
    require(trace.endswith("\n") and not pending and count == len(work), "série CUDA incompleta")
    return stages


def source(revision):
    ids = subprocess.check_output(["git", "rev-parse", "HEAD", "HEAD^{tree}"])
    require(re.fullmatch("[0-9a-f]{40}", revision) and ids.splitlines()[0] == revision.encode(),
            "revisão incorreta")
    require(not subprocess.check_output(["git", "status", "--porcelain"]), "árvore alterada")
    return ids


def binaries():
    release = Path(os.environ["CARGO_TARGET_DIR"])/"release"
    return release/"hc-guard", release/"examples/check_portable"


def tools(worker, consumer):
    commands = [["uname", "-srm"], ["rustc", "-V"], ["cargo", "-V"],
                ["nvidia-smi", "--query-gpu=name,driver_version,compute_cap", "--format=csv,noheader"]]
    data = b"".join(subprocess.check_output(cmd, timeout=10) for cmd in commands)
    for name, path in (("worker", worker), ("consumer", consumer)):
        with path.open("rb") as f:
            digest = hashlib.file_digest(f, "sha256").hexdigest()
        data += f"{name} {digest}\n".encode()
    return data


def inspect(root):
    fields = clock.inspection({k: read(root/k) for k in ("inspect.out", "inspect.err")})
    clock.inventory(read(root/"inventory"), fields[1])
    return fields


def prepare(root, ids, tool, width, resume):
    worker, consumer = binaries()
    require(tool in ("plain", *review.SUMMARIES) and width in (64, 128, 256), "modo CUDA inválido")
    require(Path.cwd() not in root.parents, "use uma pasta externa")
    root.mkdir(mode=0o700)
    (root/"ids").write_bytes(ids)
    (root/"tool").write_text(tool+"\n")
    (root/"case").write_text(f"{width} {int(resume)}\n")
    inventory = tools(worker, consumer)
    (root/"inventory").write_bytes(inventory)
    ready()
    with (root/"inspect.out").open("xb") as out, (root/"inspect.err").open("xb") as err:
        subprocess.run([worker, "inspect"], stdout=out, stderr=err, check=True)
    profile = inspect(root)
    if tool != "plain":
        version = subprocess.check_output([os.environ["COMPUTE_SANITIZER"], "--version"])
        (root/"tools").write_bytes(version + identities(inventory, worker, consumer))
        versions = review.inventory(root, inventory, profile[0])
        (root/"versions").write_text("".join(v+"\n" for _, v in versions))
    return worker, consumer


def supervise(args):
    require(len(args) == 2 and args[0] == "simulate", "profil de référence obrigatório")
    root = Path(os.environ["HC_PORTABLE"])
    tool = read(root/"tool").decode().strip()
    prior = re.findall(rb" request_us=(\d+) ", read(root/"trace"))
    resume = read(root/"case").split()[1] == b"1"
    require(len(prior) < len(plan(resume)), "despacho excedente")
    request = int(prior[-1]) if prior else 0
    time.sleep(pause(request))
    sample = ready()
    with (root/"admission").open("a") as f:
        print(len(prior)+1, request, *sample, file=f)
    report = root/f"child-{len(prior)+1:02d}"
    report.touch(exist_ok=False)
    worker, _ = binaries()
    cmd = [os.environ["COMPUTE_SANITIZER"], *flags(tool), "--log-file", report, worker, *args]
    subprocess.run(cmd, check=True)
    values = read(root/"versions").decode().splitlines()
    versions = tuple(zip(("CUDA version", "Display Driver version"), values, strict=True))
    review.child_report(report, tool, versions)


def verify(root, ids, width, tool, resume):
    require(width in (64, 128, 256) and tool in ("plain", *review.SUMMARIES), "modo inválido")
    require(read(root/"ids") == ids and read(root/"tool") == (tool+"\n").encode(), "origem CUDA")
    require(read(root/"case") == f"{width} {int(resume)}\n".encode(), "rota CUDA")
    require(read(root/"status") == b"0\n", "execução CUDA interrompida")
    expected = f"portable width={width} days=15,30 people=100 queries=400 door=locked\n"
    require(read(root/"stdout") == expected.encode(), "resultado do consumidor CUDA")
    profile, work = inspect(root), plan(resume)
    images = modules(work)
    stats = telemetry(read(root/"trace").decode(), resume, width, images, profile)
    if tool != "plain":
        versions = review.inventory(root, read(root/"inventory"), profile[0])
        review.coverage(root, tool, len(work), versions)
    elapsed, = clock.numbers("total_us=@\n", read(root/"elapsed").decode())
    require(elapsed >= sum(s["supervised_us"] for s in stats.values()), "duração CUDA")
    return dict(stages=stats, images=images, elapsed_us=elapsed, dispatches=len(work))


def collect(rev, root, width, tool, inputs):
    ids, resume = source(rev), bool(inputs)
    require(len(inputs) <= 1, "apenas uma origem")
    worker, consumer = prepare(root, ids, tool, width, resume)
    env = dict(os.environ, HC_PORTABLE=str(root))
    if tool != "plain":
        env.update(CUDA_MODULE_LOADING="EAGER", CUDA_MODULE_DATA_LOADING="EAGER",
                   CUDA_BINARY_LOADER_THREAD_COUNT="2")
    command = [consumer, worker if tool == "plain" else HERE, str(width), root/"data", *inputs]
    ready()
    with (root/"stdout").open("xb") as out, (root/"trace").open("xb") as trace:
        start = time.monotonic_ns()
        status = subprocess.run(command, env=env, stdout=out, stderr=trace).returncode
        elapsed = (time.monotonic_ns()-start)//1000
    (root/"elapsed").write_text(f"total_us={elapsed}\n")
    (root/"status").write_text(f"{status}\n")
    require(ids == source(rev), "árvore alterada")
    identities(read(root/"inventory"), worker, consumer)
    return verify(root, ids, width, tool, resume)


if __name__ == "__main__":
    os.umask(0o077)
    try:
        if sys.argv[1:2] == ["simulate"]:
            supervise(sys.argv[1:])
        else:
            require(len(sys.argv) in (5, 6), "uso: portable_cuda.py REV DESTINO LARGURA MODO [ORIGEM]")
            print(json.dumps(collect(sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]),
                                     sys.argv[4], sys.argv[5:]), sort_keys=True))
    except (OSError, ValueError, KeyError, IndexError, subprocess.SubprocessError) as error:
        sys.exit(f"Erro: {error} — Solução: confira a revisão, as margens e a série CUDA")
