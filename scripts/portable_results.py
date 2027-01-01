"""POR-02. Compare the two sealed routes offline at the tested revision."""
import json
from pathlib import Path
import sys

import portable_cuda as cuda

sys.path.insert(0, str(Path(__file__).resolve().parent/"metal"))
import portable as metal

read, require, sha = cuda.read, cuda.require, cuda.clock.sha
# Recorded JOG-03 transport. Same public consumer, Rust 1.100.1.
FILES = {
    "cut.hcf": "d39f81b9ee23b7c0a1fc58359ac543163a97cc196f706219187cb0fde8da8aa7",
    "walk.hcw": "80153cddd432017e33e82f7cb58508a08c2ee566ae453f7a5862002618a4fb5a",
    "month.hcf": "5dfee12e81e82abd041188b1ee0062c61cebba152da5d8bd367d922e14041f20",
    "closed.hcw": "29bbb2fe9db1f8783a5c90c83ea9c8265b561e1718a2883dabde331437506f86",
    "day15.txt": "effda6acc2862cc952bdf8f03171db86976b0a6a7012d307717a42d65aac9487",
    "day30.txt": "8fc2d5b80f3e846db198d0f6f7284540cc70efccebf510e8d581faa46e84a9fe",
}


def compare(first, second):
    for name in FILES:
        require(read(first/name) == read(second/name), f"divergência em {name}")


def routes():
    for width in (64, 128, 256):
        yield "plain", width
    for tool in cuda.review.SUMMARIES:
        yield tool, 128


def series(root, ids, case, reference, inventory):
    tool, width, op = case
    require(read(root/"inventory") == inventory, "ambiente CUDA divergente")
    stats = cuda.verify(root, ids, width, tool, op == "import")
    data = root/"data"
    compare(reference, data)
    stats.update(metal.timings(read(data/"phases.csv").decode(), read(data/"queries.csv").decode()))
    require(stats["phases"]["total"] <= stats["elapsed_us"]*1000 + 999, "relógio do processo")
    return stats


def cross(revision, m1, rtx):
    ids = cuda.source(revision)
    require(read(m1/"ids") == ids, "revisão divergente")
    report = metal.verify(m1)
    require(report["hashes"] == FILES, "saída Metal divergente da gravação")
    reference = rtx/"plain-128/export/data"
    compare(m1/"plain-64/export", reference)
    for name in metal.INPUTS:
        require(read(reference/name) == read(m1/"rtx"/name), "transferência CUDA para Metal")
        require(read(m1/"plain-64/export"/name) == read(rtx/"m1"/name), "transferência Metal para CUDA")
    inventory = read(reference.parent/"inventory")
    runs = {}
    for tool, width in routes():
        case = f"{tool}-{width}"
        runs[case] = {op: series(rtx/case/op, ids, (tool, width, op), reference, inventory)
                      for op in metal.OPERATIONS}
    return dict(revision=revision, tree=report["tree"], hashes=FILES, metal=report["runs"], cuda=runs)


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 4, "uso: portable_results.py REV METAL CUDA")
        print(json.dumps(cross(sys.argv[1], *(Path(x).resolve() for x in sys.argv[2:])), sort_keys=True))
    except (OSError, ValueError, KeyError, IndexError, RuntimeError) as error:
        sys.exit(f"Erro: {error} — Solução: confira a árvore, as transferências e os relatórios")
