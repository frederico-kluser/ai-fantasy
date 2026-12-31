"""Collect an isolated HCVM run at each boundary, with strict log oracles."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from collect import REJECTION, WIDTHS, instrumentation
from hcvm_build import build
from trace_hcvm import BANNER, counters, measured

MAXIMUM = (381300, 190649)
PAGE = 16 * 1024
GRAIN = 2 * 1024 * 1024
GIB = 1 << 30


def cases():
    for width in WIDTHS:
        for reader in (False, True):
            end = MAXIMUM[reader]
            for rows in (0, end + 1, 1, 31, 32, 33, 257, end):
                yield rows, width, reader, 0
        for fault in range(1, 7):
            yield 257, width, False, fault


def aligned(size, grain):
    return ((size + grain - 1) // grain) * grain


def sizes(rows, reader):
    facts = aligned(aligned(rows, 8) + rows * 10, 8) + 48
    return [140 + 4 * rows, facts, 16 + 4 * rows, facts, 16 + 8 * rows] + [facts] * reader


def refusal(rows, reader):
    if rows == 0:
        return REJECTION.replace("Verification", "Input")
    gap = 2097152 if reader else 4194304
    return (f"Erro: lote recusado, a fase step pede {16777216 + gap} bytes e o teto Buffers "
            f"aceita 16777216, faltam {gap} — Solução: o maior perfil admissível tem "
            f"{MAXIMUM[reader]} linhas")


def check_grants(samples):
    previous = 0
    for _, rss, available, elapsed in samples:
        if not (0 < int(rss) <= 4 * GIB and int(available) > 10 * GIB):
            return False
        if not previous <= int(elapsed) < 10000000:
            return False
        previous = int(elapsed)
    return True


def active(values, phase, reader):
    first = [0, 0, 1, 2, 2, 2]
    last = [4, 2 + reader, 2, 4, 2, 4]
    return sum(value for value, start, end in zip(values, first, last) if start <= phase <= end)


def check_order(text, reader, fault):
    expected = "GDDC GB GB GP GB GD GP GB GB "
    expected += "GB GD GP GD GP GP DG" if reader else "GD GP GP GP DG"
    expected += "DDD" if fault else "D"
    kinds = {"supervisor": "G", "context": "C", "buffer": "B", "phase": "P"}
    markers = [line.split(" ", 2)[1].split("=")[0] if line.startswith("Metal ") else ""
               for line in text.splitlines()]
    return "".join(kinds.get(marker, "D") for marker in markers) == expected.replace(" ", "")


def check_context(requested, data):
    context, base, limit, maximum, pipeline, queue = map(int, data["context"][0])
    samples = [context, base, pipeline, queue]
    if min(samples) < 1 or max(samples) > GIB // 2 or maximum < max(requested):
        return False
    ceiling = min(5 * GIB, limit - 2 * GIB)
    return all(int(phase[4]) <= ceiling for phase in data["phase"])


def check_prices(rows, reader, data):
    requested = sizes(rows, reader)
    if not check_context(requested, data):
        return False
    logical = [112] + [size - guard for size, guard in zip(requested[1:], [48, 16, 48, 16, 48])]
    allocated = []
    for size, (_, actual, used, bound) in zip(requested, data["buffer"]):
        if int(actual) != size or int(bound) != aligned(size, PAGE):
            return False
        if not size <= int(used) <= int(bound):
            return False
        allocated.append(int(used))
    baseline = int(data["context"][0][1])
    for phase, sample in enumerate(data["phase"]):
        price, live, delta, current, host, staging = map(int, sample[1:])
        if live != active(allocated, phase, reader) or current != baseline + delta:
            return False
        if price != active([aligned(n, GRAIN) for n in logical], phase, reader):
            return False
        if not max(live, delta, active([aligned(n, PAGE) for n in requested], phase, reader)) <= price <= 8 * GRAIN:
            return False
        if staging != (logical[1] if phase == 0 else 0) or staging > host:
            return False
    return True


def checked_lines(case, baseline):
    rows, width, reader, fault = case
    checks = [f"Metal shader_validation=enabled entry=hc_memory_v1 width={width}"]
    operations = [(0, 1, 10, 0), (5, 4, 18 + reader * 6, fault), (3, 3, 20, 0)]
    for op, (reads, writes, guards, error) in enumerate(operations[:2 + reader], 1):
        checks.append(f"Metal hcvm op={op} rows={rows} width={width} owners={rows} "
                      f"reads={reads * rows} writes={writes * rows} guards={guards} fault={error}")
    checks.append(f"Metal released=1 launches={2 + reader} after={baseline}")
    if fault:
        checks.extend([f"Metal hcvm rejected fault={fault} row=256 width={width}",
                       REJECTION, REJECTION.replace("Verification", "Dispatch")])
    else:
        checks.append(f"Metal device=Apple M1 job={8 + reader} rows={rows} width={width}")
    return checks


def valid(case, status, text):
    rows, _, reader, fault = case
    if case not in cases() or not text.endswith("\n"):
        return False
    if rows == 0 or rows > MAXIMUM[reader]:
        return status == 1 and text == refusal(rows, reader) + "\n"
    lines, data = counters(text)
    baseline = measured(data, reader, False)
    if baseline is None or not lines or not re.fullmatch(BANNER, lines[0]):
        return False
    if status != int(bool(fault)) or lines[1:] != checked_lines(case, baseline):
        return False
    return (check_order(text, reader, fault) and check_grants(data["supervisor"])
            and check_prices(rows, reader, data))


def preflight():
    free = subprocess.check_output(["memory_pressure", "-Q"], text=True, timeout=5)
    level = subprocess.check_output(["sysctl", "-n", "kern.memorystatus_vm_pressure_level"],
                                    text=True, timeout=5).strip()
    pct = re.search(r"System-wide memory free percentage: ([0-9]+)%", free)
    if level != "1" or not pct or int(pct[1]) < 66:
        raise ValueError("pressão de memória ou margem insuficiente")


def trial(guard, out, case):
    rows, width, reader, fault = case
    tag = f"hcvm-{rows}-{width}-{int(reader)}-{fault}"
    env = instrumentation()
    env["HC_LAB_HCVM"] = str(fault)
    args = ["metal-memory", str(rows), str(width)] + ["--reader"] * reader
    result = subprocess.run([guard, *args], env=env, cwd=guard.parent,
                            capture_output=True, text=True, timeout=15)
    (out / f"{tag}.log").write_text(result.stderr + result.stdout)
    with (out / "status.txt").open("a") as stream:
        print(tag, result.returncode, "HC_LAB_HCVM=" + str(fault), "hc-guard", *args, file=stream)
    if result.stdout or not valid(case, result.returncode, result.stderr):
        raise ValueError(tag)


def main():
    if sys.platform != "darwin" or len(sys.argv) != 2:
        raise ValueError("esperado diretório novo em macOS")
    out = Path(sys.argv[1]).resolve()
    out.mkdir(mode=0o700)
    preflight()
    with tempfile.TemporaryDirectory() as directory:
        guard = build(Path(directory), out)
        for case in cases():
            preflight()
            trial(guard, out, case)
    print("HCVM · 36 sessões íntegras, 12 recusas de admissão e 18 falhas detectadas")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve os registros e confira a primeira divergência")
