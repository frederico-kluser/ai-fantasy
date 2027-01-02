"""Collect and validate a supervised scenario, shader checks and object balances."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

from suite import demand, geometry, invocation, month_manifest, plan, verify
import trace_balance as balance
from build import LIBRARIES
from margins import await_admission, run_mode

BANNER = (r"[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3} "
          r"hc-guard\[[0-9]+:[0-9]+\] Metal GPU Validation Enabled")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identities(out, target, guard, consumer):
    print("worker", digest(guard))
    print("consumer", digest(consumer))
    candidates = {}
    for path in (target/'build').rglob('manifest.json'):
        data = path.read_bytes()
        kernels = json.loads(data).get("kernels", {})
        if {k: v.get('library') for k, v in kernels.items()} == LIBRARIES:
            candidates[data] = path.parent
    demand(len(candidates) == 1, "reviewed manifest")
    raw, = candidates
    binary = guard.read_bytes()
    (out/'manifest.json').write_bytes(raw)
    for name, expected in LIBRARIES.items():
        lib = (candidates[raw]/(name+'.metallib')).read_bytes()
        demand(hashlib.sha256(lib).hexdigest() == expected, name + ' digest')
        demand(binary.count(lib) == 1, name + ' embedded')
        print(name, expected, 'embedded=1')


def validate(kind, log, jobs):
    demand(kind in ('plain', 'instrumented', 'balance'), 'unknown mode')
    demand(log.endswith('\n'), 'truncated diagnostics')
    lines = iter(log.splitlines())
    for index, (job, rows, w) in enumerate(jobs, 1):
        detail = f"{kind} dispatch {index} width={w} rows={rows}"
        if kind == 'instrumented':
            demand(re.fullmatch(BANNER, next(lines, '')), detail + ' banner')
            entry, _ = geometry(job, rows, w)
            shader = f'Metal shader_validation=enabled entry={entry} width={w}'
            demand(next(lines, '') == shader, detail + ' validation')
        expected = f'Metal device=Apple M1 job={job} rows={rows} width={w}'
        demand(next(lines, '') == expected, detail + ' device')
        if kind == 'balance':
            demand(next(lines, '') == balance.report((job, rows, w), 1), detail + ' balance')
    demand(next(lines, None) is None, "extra diagnostics")


def run(out, kind, consumer, worker, case):
    await_admission()
    flags = {k: v for k, v in os.environ.items() if not k.startswith(('HC_', 'MTL_'))}
    flags.update(MTL_SHADER_VALIDATION='0')
    if kind == 'instrumented':
        flags.update(HC_METAL_REQUIRE_VALIDATION='1', MTL_SHADER_VALIDATION='1',
                     MTL_SHADER_VALIDATION_ENABLE_ERROR_REPORTING='1',
                     MTL_SHADER_VALIDATION_REPORT_TO_STDERR='1')
    start = time.monotonic_ns()
    with (out/(kind+'.out')).open('xb') as data, (out/(kind+'.err')).open('xb') as log:
        command = invocation(case, consumer, worker)
        status = run_mode(case, kind, command, flags, (data, log, sys.stdout))
    duration = (time.monotonic_ns()-start)//1000
    print(kind, 'exit', status, 'total_us', duration, flush=True)
    balance.admit()
    demand(status == 0, kind + ' exit')
    validate(kind, (out/(kind+'.err')).read_bytes().decode(), case.jobs)
    demand((out/(kind+'.out')).read_bytes() == case.expected, kind + ' stdout')


def main():
    demand(sys.platform == "darwin" and len(sys.argv) == 3, "expected macOS, plan and directory")
    case = plan(sys.argv[1])
    folder = Path(sys.argv[2]).resolve()
    verify(folder, case)
    out = folder / 'probe'
    out.mkdir(mode=0o700)
    target = Path(os.getenv("CARGO_TARGET_DIR", "target")).resolve()/'release'
    consumer = target/'examples'/case.example
    guard = target/'hc-guard'
    identities(out, target, guard, consumer)
    if case.packaged or case.name in ('interrupted', 'world', 'repair', 'calibration'):
        month_manifest(json.loads((out/'manifest.json').read_bytes()))
    if case.packaged:
        import delivery
        for line in delivery.inspect(target, guard, target / 'hc-play', consumer.with_name('hc_game')):
            print(line)
    run(out, 'plain', consumer, guard, case)
    run(out, 'instrumented', consumer, guard, case)
    with tempfile.TemporaryDirectory() as temp:
        await_admission()
        root = Path(temp).resolve() if case.packaged else Path(temp)
        sample = balance.build(root, out)
        if case.packaged:
            import balance_pair
            await_admission()
            balance_pair.build(root, out, sample, consumer.with_name('hc_game'))
        run(out, 'balance', consumer, sample, case)
    print(case.summary())


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve os registros e confira a primeira divergência")
