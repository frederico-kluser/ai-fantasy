"""Verify one POR-01 Compute Sanitizer series offline in the measured checkout.

Usage: python3 -B scripts/clock_sanitizer.py TOOL SERIES M1 RTX
The caller supplies the tool from the collection record. Clean initcheck and
synccheck reports are identical. Neither detector controls nor source review
can be inferred from a clean series.
"""
import json
from pathlib import Path
import re
import subprocess
import sys

if __package__:
    from . import clock_profiles as clock
else:
    import clock_profiles as clock

read, require = clock.read, clock.require


CLEAN = "========= ERROR SUMMARY: 0 errors\n"
SUMMARIES = {
    "initcheck": CLEAN,
    "synccheck": CLEAN,
    "racecheck": "========= RACECHECK SUMMARY: 0 hazards displayed (0 errors, 0 warnings)\n",
    # Link::absent deliberately looks up hc_not_exported once per context.
    "memcheck": (
        '========= Program hit CUDA_ERROR_NOT_FOUND (error 500) due to "named symbol not found" '
        'on CUDA API call to cuModuleGetFunction.\n========= \n'
        '========= LEAK SUMMARY: 0 bytes leaked in 0 allocations\n'
        '========= ERROR SUMMARY: 1 error\n'
    ),
}
SESSION = (
    ("Process ID", r"[1-9][0-9]*|PID"),
    ("Created", r"[0-9]{4}-[A-Za-z]{3}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}"),
    ("System OS", r"Linux(?: \([A-Za-z0-9 ._-]+\))?"),
    ("OS build", r"[^=\r\n]+"),
    ("System CPU", r"[^=\r\n]+"),
    ("CPU architecture", "x64"),
    ("Computer Name", r"[A-Za-z0-9_.-]+"),
    ("Target application", r"(?:RELEASE|/[A-Za-z0-9_./+-]+)/hc-guard --idle-child"),
)


def child_report(path, tool, versions):
    """Parse the entire report. A good final summary cannot erase an earlier failure."""
    raw = read(path)
    require(len(raw) <= 16384 and raw.isascii(), "relatório de processo inválido")
    require(raw.count(b"hc-guard --idle-child") == 1, "processo instrumentado ausente ou repetido")
    require(b"Target application returned an error" not in raw, "erro do processo instrumentado")
    lines = raw.decode().split("\n")
    require(lines[0] == "========= COMPUTE-SANITIZER", "cabeçalho de diagnóstico")
    fields = SESSION + tuple((key, re.escape(value)) for key, value in versions)
    require(len(lines) >= len(fields)+3, "diagnóstico truncado")
    for index, (key, pattern) in enumerate(fields, 1):
        prefix = f"========= {key}:"
        line = lines[index]
        require(line.isprintable() and re.fullmatch(prefix + " +(?:" + pattern + ")", line),
                f"campo de diagnóstico inválido ({key})")
    require("\n".join(lines[len(fields)+1:]) == "========= \n" + SUMMARIES[tool],
            f"diagnóstico inesperado de {tool} em {path.name}")
    return lines[1].split()[-1]


def reports(root, count):
    """Read mktemp names only after validation. Archives number files in dispatch order."""
    numbered = [f"child-{i:02d}" for i in range(1, count+1)]
    order = root/"order"
    names = numbered
    if order.exists() or order.is_symlink():
        records = read(order).decode().split("\n")
        require(len(records) == count+1 and records[-1] == "", "ordem incompleta")
        names = records[:-1]
        require(names == numbered or all(re.fullmatch("child-[a-zA-Z0-9]{8}", n) for n in names),
                "nome de processo inválido")
    require(len(set(names)) == count, "processo repetido")
    require({p.name for p in root.iterdir() if p.name.startswith("child-")} == set(names),
            "inventário de processos divergente")
    return names


def coverage(root, tool, count, versions):
    seen = set()
    for name in reports(root, count):
        path = root/name
        pid = child_report(path, tool, versions)
        require(path.stat().st_nlink == 1, "arquivo de diagnóstico compartilhado")
        require(pid == "PID" or pid not in seen, "identificador de processo repetido")
        seen.add(pid)


def inventory(root, tools, api):
    """Match the two instrumented executables to the ordinary RTX run."""
    lines = tools.decode().splitlines()
    worker, consumer = (s.split()[1] for s in lines[-2:])
    pattern = (r"NVIDIA \(R\) Compute Sanitizer\nCopyright \(c\) [0-9]{4}-[0-9]{4} NVIDIA Corporation\n"
               r"Version [0-9]+(?:\.[0-9]+)+ \(build [0-9]+\) \(public-release\)\n"
               f"{consumer}\n{worker}\n")
    require(re.fullmatch(pattern, read(root/"tools").decode()), "ferramenta ou executáveis divergentes")
    driver, = (s.split(", ")[1] for s in lines[3:-2] if s.startswith("NVIDIA GeForce RTX 4070 Laptop GPU, "))
    return (("CUDA version", f"{api//1000}.{api%1000//10}"), ("Display Driver version", driver))


def references(root, m1, rtx):
    ids = subprocess.check_output(["git", "rev-parse", "HEAD", "HEAD^{tree}"], text=True).splitlines()
    clock.revision(ids[0], read(m1/"ids").decode().splitlines()[1:], ids)
    bundle = clock.cuda_bundle(rtx)
    clock.revision(ids[0], bundle["ids"].decode().splitlines(), ids)
    require(read(root/"ids") == bundle["ids"], "revisão de diagnóstico divergente")
    require(not subprocess.check_output(["git", "status", "--porcelain"]), "árvore alterada")
    clock.compare(read(m1/"clock/plain.out"), bundle["plain.out"])
    require(read(root/"clock.out") == bundle["plain.out"], "saída instrumentada divergente")
    work = clock.jobs(read(m1/"clock/plain.err"))
    normal = clock.cuda_run(bundle, work)
    return bundle, work, normal["clock_ptx"]


def verify(tool: str, root: Path, m1: Path, rtx: Path):
    """Return verified CUDA statistics for exactly one complete series."""
    require(tool in SUMMARIES, "ferramenta desconhecida")
    for folder in (root, m1, rtx, m1/"clock"):
        require(folder.is_dir() and not folder.is_symlink(), "pasta de coleta inválida")
    require(read(root/"status") == b"0\n", "execução instrumentada interrompida")
    marker = root/"tool"
    require(read(marker) == (tool+"\n").encode(), "ferramenta divergente")
    bundle, work, module = references(root, m1, rtx)
    trace = read(root/"clock.err").decode()
    stats = clock.cuda(trace, work, module, clock.inspection(bundle))
    require(" gpu_ns=0 " not in trace and " wall_us=0 " not in trace, "tempo de lançamento nulo")
    versions = inventory(root, bundle["tools"], stats["api"])
    coverage(root, tool, len(work), versions)
    return dict(stats, tool=tool, clock_ptx=module, vector_sha256=clock.sha(bundle["plain.out"]))


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 5, "uso: clock_sanitizer.py FERRAMENTA SÉRIE M1 RTX")
        print(json.dumps(verify(sys.argv[1], *map(Path, sys.argv[2:])), sort_keys=True))
    except (ValueError, OSError, IndexError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Erro: {error} — Solução: confira a revisão limpa, os perfis e os diagnósticos")
