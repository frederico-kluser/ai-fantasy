"""POR-01 offline review of two check_clock runs. Never loads a driver."""
import ast
import hashlib
import json
from itertools import zip_longest
from pathlib import Path
import re
import subprocess
import sys


GIB = 1 << 30
# RIT-01 plain.out and plain.err. Keep the independent reference even if both agree.
VECTOR = "b6cd8dff5d83e7bebad0dd2558f7b122ef23ac41e5a7616370174ccd8f1b5cd7"
GEOMETRY = "168fb7759426c73a79e1f20e44c768be434cff61490a820e3203beae09afa517"
CUTS = ("contest", "pause", "arrival", "direct", "cut", "resumed", "capacity")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    require(path.is_file() and not path.is_symlink() and path.stat().st_size <= 4 << 20,
            f"arquivo ausente ou inválido ({path.name})")
    with path.open("rb") as source:
        data = source.read((4 << 20) + 1)
    require(len(data) <= 4 << 20, "arquivo excede o limite")
    return data


def sha(data):
    return hashlib.sha256(data).hexdigest()


def revision(expected, metal_ids, cuda_ids):
    require(re.fullmatch("[0-9a-f]{40}", expected), "revisão incompleta")
    require(metal_ids == cuda_ids and len(metal_ids) == 2 and metal_ids[0] == expected,
            "revisão ou árvore divergente")


# Inputs and known results of check_clock.rs, not another event resolver.
# The placeholders are the only unrecorded words. Cross-check repeated streams below.
def event(identity, actor=1, priority=1, slot=(1, 1), times=(10, 20)):
    phase, resource = slot
    start, due = times
    return (f"Event {{ id: {identity}, actor: {actor}, phase: {phase}, resource: {resource}, "
            f"priority: {priority}, start: {start}, due: {due} }}")


def known_cuts():
    high, seed, edge = (1 << 64)-1, 0x123456789abcdef0, (1 << 32)-1
    walk, later = event(high), event(2, times=(16, 30))
    first = event(2, times=(edge, edge))
    second = event(1, times=(edge, edge+1))
    pending = event(3, times=(edge+1, high))
    bids = [event(9, 3, slot=(1, 0)), event(8, 4, slot=(1, 0)),
            event(6, 2, priority=2), event(7, 2, priority=2), event(5, 3, priority=2),
            event(4), event(3, slot=(1, 2), priority=9), event(2, slot=(2, 1), priority=9),
            event(1, priority=9, times=(10, 21))]
    return [
        (21, 0, 9, [], bids, "111000111", []),
        (15, 0, 0, [walk, later], [], "", [high]),
        (20, 0, 1, [later], [walk], "1", [2]),
        (edge+1, seed, edge+2, [pending], [first, second], "11", [3]),
        (edge, seed, edge+1, [second, pending], [first], "1", [1]),
        (edge+1, seed, edge+2, [pending], [second], "1", [3]),
        (20, 0, 16, [], [event(i) for i in range(1, 17)], "1"+"0"*15, []),
    ]


def cut_words(line, fixture):
    now, seed, cursor, pending, done, grants, active = fixture
    resolved = ", ".join(
        f"Resolution {{ event: {item}, granted: {('false', 'true')[int(grant)]}, draw: @ }}"
        for item, grant in zip(done, grants)
    )
    pattern = (f"Tick {{ clock: Clock {{ now: {now}, seed: {seed}, cursor: {cursor}, "
               f"events: [{', '.join(pending)}] }}, resolved: [{resolved}], "
               f"active: {active}, next: [@, @, @, @] }}\n")
    words = numbers(re.escape(pattern), line.decode())
    require(max(words) < 1 << 32, "palavra de sorteio inválida")
    return words


def verify_streams(cuts):
    contest, pause, arrival, direct, cut, resumed, capacity = cuts
    require(pause == (1713891541, 3781805453, 3159862348, 2600524760), "prévia da pausa")
    require(contest[9:] == (2531852732, 718943162, 4068121405, 453177554), "prévia da disputa")
    require(pause[0] == arrival[0] and arrival[:2] == contest[:2] and contest[:10] == capacity[:10],
            "sorteio divergente na chave zero")
    require(direct[2:] == (2318066339, 2314244008, 2916117296, 4193889771), "prévia direta")
    require(direct[:2] == cut[:2] and direct[1:] == resumed, "sorteios divergentes na retomada")


def compare(metal, cuda):
    for index, (left, right) in enumerate(zip_longest(metal.splitlines(), cuda.splitlines()), 1):
        require(left == right, f"saída divergente na linha {index}")
    require(metal == cuda and metal.endswith(b"\n"), "saída incompleta")
    lines = metal.splitlines(keepends=True)
    original = b"".join(line for line in lines if not line.startswith(b"cut "))
    require(sha(original) == VECTOR, "vetor de RIT-01 divergente")
    cuts = [line for line in lines if line.startswith(b"cut ")]
    require(len(cuts) == 3 * len(CUTS), "cortes incompletos")
    fixtures, words = known_cuts(), []
    for i, line in enumerate(cuts):
        width, index = divmod(i, len(CUTS))
        prefix = f"cut width={(64,128,256)[width]} name={CUTS[index]} ".encode()
        require(line.startswith(prefix), "corte inválido")
        require(line.partition(b" name=")[2] == cuts[index].partition(b" name=")[2],
                f"estado divergente entre larguras em {CUTS[index]}")
        if width == 0:
            words.append(cut_words(line[len(prefix):], fixtures[index]))
    verify_streams(words)


def jobs(data):
    require(sha(data) == GEOMETRY, "dispositivo ou geometria Metal divergente")
    return [tuple(map(int, re.findall(rb"=(\d+)", line))) for line in data.splitlines()]


def margins(line):
    keys = ("verified stdout_equal dispatches rss_peak available_min margin_min device_peak "
            "live_peak delta_peak price_peak command_max_us grant5_max_us").split()
    raw = dict(item.split("=") for item in line.decode().split())
    require(list(raw) == keys and len(line.split()) == len(keys), "medição Metal incompleta")
    m = {k: int(v) for k, v in raw.items()}
    require((m["verified"], m["stdout_equal"], m["dispatches"]) == (1, 1, 69), "série Metal")
    require(0 < m["rss_peak"] <= 4*GIB and m["available_min"] > 10*GIB, "RAM Metal")
    require(0 < m["device_peak"] <= 5*GIB and m["margin_min"] >= 2*GIB, "margem Metal")
    require(m["price_peak"] == 2113536 and 1025*2048 <= m["live_peak"] <= m["price_peak"]
            and 0 <= m["delta_peak"] <= m["price_peak"], "buffers Metal")
    require(0 <= m["command_max_us"] <= 100000 and 0 < m["grant5_max_us"] < 10000000,
            "prazo Metal")
    return m


def numbers(pattern, line):
    match = re.fullmatch(pattern.replace("@", "(0|[1-9][0-9]{0,19})"), line)
    require(match, "registro fora do formato esperado")
    values = tuple(map(int, match.groups()))
    require(max(values) < 1 << 64, "medida fora de faixa")
    return values


def sample(line, index, final, stats):
    decision = ("Idle", "Admit")[index] if index < 2 else "Monitor"
    if final:
        decision = r"Retreat\(Requested\)"
    pattern = (f"at_us=@ attempt={min(index, 1)} safe=0 input=Actual decision={decision} "
               "read_us=@ ram=@ rss=@ pinned=@ vram_free=@ vram_charged=@ disk=@ "
               "full_us=@ group_us=@ oom=false")
    values = numbers(pattern + (" signal_us=@ reaped_us=@" if final else ""), line)
    at, read_us, ram, rss, pinned, free, charged, disk = values[:8]
    # hc-guard/exercise.rs PEAK starts at admission and remains due through retreat.
    reserve = (1 << 20) if index else 0
    require(0 <= at - read_us <= 250000, "leitura vencida")
    require(ram > 10*GIB + 512*reserve and 0 < rss <= 4*GIB - 512*reserve, "RAM CUDA")
    require(pinned <= min(rss, GIB//4) and disk >= 10*GIB + reserve, "RAM fixada ou disco")
    require(charged <= 5*GIB - 528*reserve, "VRAM CUDA")
    for key, value in (("ram", ram), ("vram_free", free), ("disk", disk)):
        stats[key+"_min"] = min(stats.get(key+"_min", value), value)
    for key, value in (("rss", rss), ("pinned", pinned), ("vram_charged", charged)):
        stats[key+"_peak"] = max(stats.get(key+"_peak", 0), value)
    return values


def pressure(samples):
    # Retain the reading at/before the left edge, as capacity/pressure.rs does.
    left = 0
    for i in range(1, len(samples)):
        previous, current = samples[i-1], samples[i]
        require(previous[0] <= current[1] and 0 < current[1]-previous[1] <= 250000,
                "intervalo entre leituras CUDA")
        require(i == 1 or current[0]-previous[0] <= 250000, "intervalo de supervisão CUDA")
        while left+1 < i and current[1]-samples[left+1][1] >= 250000:
            left += 1
        for counter in (8, 9):
            require(previous[counter] <= current[counter] < samples[left][counter]+50000,
                    "pressão CUDA")


def observations(lines, stats, total):
    require(3 <= len(lines) <= 64, "supervisão CUDA incompleta")
    records = [sample(line, i, i == len(lines)-1, stats) for i, line in enumerate(lines)]
    pressure(records)
    free = min(min(row[5], total-row[6]) for row in records)
    require(free >= 2576 << 20, "margem CUDA")
    signal, end = records[-1][-2:]
    require(records[-1][0] <= signal <= end and signal-records[-2][0] <= 250000
            and end-records[-2][0] <= 500000, "encerramento CUDA")
    stats["supervised_us"] = stats.get("supervised_us", 0) + end
    return records, free


def session(lines, stats, total):
    require(len(lines) >= 7, "autorização CUDA incompleta")
    records, _ = observations(lines[:-3], stats, total)
    request, measured, grant = numbers("permit=1 step=memory request_us=@ sample_us=@ grant_us=@", lines[-3])
    reply, = numbers("reply_us=@", lines[-2])
    times = [row[0] for row in records]
    require(lines[-1] == f"reservation_sample_us={measured}" and measured in times[2:-1],
            "amostra de autorização CUDA")
    index = times.index(measured)
    require(times[1] <= request <= records[index][1] and measured <= grant <= reply
            and times[-2] <= reply <= records[-1][1], "ordem de autorização CUDA")


def profile(line):
    pattern = (r"model=RTX4070Laptop cc=8\.9 api=@ nvidia=@ intel=@ total_bytes=@ "
               r"max_threads=@ block=\[@, @, @\] grid=\[@, @, @\] shared=@ warp=32 sm=@ "
               "order=stable context=none")
    fields = numbers(pattern, line)
    require(0 < fields[0] < 1 << 32 and fields[1] > 0 and fields[3] >= 2576 << 20,
            "perfil CUDA")
    require(fields[1]+fields[2] <= 128, "número de dispositivos CUDA")
    require(min(fields[4:6]) >= 256 and 0 < min(fields[6:]) and max(fields[4:]) < 1 << 32,
            "limites CUDA")
    return fields


def launch(line, job, module, stats):
    _, rows, width = job
    grid = (rows + width - 1) // width
    pattern = (f"{module} entry=hc_history_v1 grid={grid} block={width} "
               f"rows={rows} bytes={rows*2048} gpu_ns=@ wall_us=@ live=0")
    gpu, wall = numbers(pattern, line)
    require(gpu <= 100000000 and wall <= 100000, "prazo CUDA")
    stats["gpu_max_ns"] = max(stats.get("gpu_max_ns", 0), gpu)
    stats["wall_max_us"] = max(stats.get("wall_max_us", 0), wall)


def cuda(text, work, module, expected=None):
    stats, pending = {}, []
    count = 0
    for line in text.splitlines():
        if not line.startswith("model="):
            pending.append(line)
            continue
        require(count < len(work), "despacho CUDA extra")
        header, _, dispatch = line.partition(" module=")
        fields = profile(header)
        if expected is None:
            expected = fields
        require(fields == expected, "perfil divergente da inspeção CUDA")
        stats["api"] = fields[0]
        session(pending, stats, fields[3])
        launch(dispatch, work[count], module, stats)
        pending.clear()
        count += 1
    require(text.endswith("\n") and not pending and count == len(work), "série CUDA incompleta")
    return dict(stats, dispatches=count)


def controls(clock, work):
    data = read(clock/"balance.err")
    require(sha(data) == "f16e66b082bac14375900d66e478a94fe57630cb8b113fde9468f308d03f1c4a",
            "balanço Metal divergente")
    lines = read(clock/"instrumented.err").decode().splitlines()
    require(len(lines) == len(work)*3, "validação Metal incompleta")
    for i, (job, rows, width) in enumerate(work):
        entry = "history" if job == 4 else "draws"
        start, shader, device = lines[3*i:3*i+3]
        require(re.fullmatch(r"[0-9-]+ [0-9:.]+ hc-guard\[[0-9]+:[0-9]+\] Metal GPU Validation Enabled", start),
                "validação Metal inativa")
        require(shader == f"Metal shader_validation=enabled entry=hc_{entry}_v1 width={width}"
                and device == f"Metal device=Apple M1 job={job} rows={rows} width={width}",
                "pipeline Metal divergente")


def metal_grants(rows, stats):
    elapsed = 0
    for index, grant in ((0, 1), (2, 2), (4, 3), (9, 5)):
        rss, free, now = numbers(f"Metal supervisor grant={grant} rss=@ available=@ elapsed_us=@",
                                 rows[index])
        require(0 < rss <= 4*GIB and free > 10*GIB, "memória do supervisor Metal")
        require(elapsed <= now < 10000000, "prazo do supervisor Metal")
        stats["rss_peak"] = max(stats["rss_peak"], rss)
        stats["available_min"] = min(stats["available_min"], free)
        elapsed = now
    stats["grant5_max_us"] = max(stats["grant5_max_us"], elapsed)


def metal_dispatch(rows, job, stats):
    metal_grants(rows, stats)
    kind, count, _ = job
    size = 128 + 44*count if kind == 3 else 2048*count
    price = ((size+16383)//16384)*16384
    context, base, limit, maximum, pipeline, queue = numbers(
        "Metal context=@ baseline=@ recommended=@ max=@ pipeline=@ queue=@", rows[1])
    require(all(0 < n <= 512 << 20 for n in (context, base, pipeline, queue)), "contexto Metal")
    require(price <= min(maximum, 16 << 20) and base+price <= min(5*GIB, limit-2*GIB),
            "orçamento Metal")
    command, = numbers("Metal margin command_us=@", rows[5])
    require(command <= 100000, "prazo do comando Metal")
    stats["command_max_us"] = max(stats["command_max_us"], command)
    stats["price_peak"] = max(stats["price_peak"], price)
    buffer = None
    for index, phase in ((3, "upload"), (6, "complete"), (7, "download")):
        live, current, delta, margin = numbers(
            f"Metal margin phase={phase} requested={size} price={price} live=@ "
            "current=@ delta=@ margin=@ allocations=1", rows[index])
        require(size <= live <= price and buffer in (None, live), "tamanho do buffer Metal")
        require(current == base+delta and delta <= price and margin == limit-current,
                "custo de dispositivo Metal")
        buffer = live
        stats["live_peak"] = max(stats["live_peak"], live)
        stats["delta_peak"] = max(stats["delta_peak"], delta)
        stats["device_peak"] = max(stats["device_peak"], current)
        stats["margin_min"] = min(stats["margin_min"], margin)
    require(rows[8] == f"Metal margin after={base} margin={limit-base} allocations=1",
            "liberação Metal")


def readings(trace, measured):
    rows = trace.decode().splitlines()
    require(len(rows) == 69*11 and trace.endswith(b"\n"), "medição de lotes Metal")
    work = jobs(("\n".join(rows[10::11])+"\n").encode())
    stats = dict(verified=1, stdout_equal=1, dispatches=len(work), rss_peak=0,
                 available_min=1 << 64, margin_min=1 << 64, device_peak=0, live_peak=0,
                 delta_peak=0, price_peak=0, command_max_us=0, grant5_max_us=0)
    for i, job in enumerate(work):
        metal_dispatch(rows[11*i:11*i+11], job, stats)
    require(stats == measured, "sumário de medições Metal divergente")


def unique_fields(pairs):
    values = dict(pairs)
    require(len(pairs) == len(values), "chave Metal repetida")
    return values


def metal_pins():
    # Read the revision's full literal without importing the Metal build tools.
    tree = ast.parse(Path("kernels/metal/build.py").read_text())
    tables = [node.value for node in tree.body if isinstance(node, ast.Assign)
              and any(isinstance(key, ast.Name) and key.id == "LIBRARIES" for key in node.targets)]
    require(len(tables) == 1 and isinstance(tables[0], ast.Dict), "catálogo Metal inválido")
    table = tables[0]
    pairs = [(ast.literal_eval(k), ast.literal_eval(v)) for k, v in zip(table.keys, table.values)]
    pins = unique_fields(pairs)
    require({"draws", "history"} <= pins.keys(), "catálogo do relógio Metal incompleto")
    for name, digest in pairs:
        require(re.fullmatch("[a-z][a-z0-9_]*", name) and re.fullmatch("[0-9a-f]{64}", digest),
                "identidade Metal inválida")
    return pins


def metal_identities(clock, meter, log):
    manifest = read(clock/"manifest.json")
    libraries = json.loads(manifest, object_pairs_hook=unique_fields)["kernels"]
    identity = read(meter/"margins.identities").decode().splitlines()
    require(re.fullmatch("worker [0-9a-f]{64}", log[0]) and
            re.fullmatch("consumer [0-9a-f]{64}", log[1]), "executáveis Metal")
    require(re.fullmatch("worker [0-9a-f]{64}", identity[0]) and
            re.fullmatch("metered_consumer [0-9a-f]{64}", identity[1]), "sonda Metal")
    require(identity[2] == f"manifest {sha(manifest)}", "manifesto Metal")
    expected = metal_pins()
    require(isinstance(libraries, dict), "manifesto Metal inválido")
    actual = {key: value["library"] for key, value in libraries.items()}
    require(actual == expected, "bibliotecas Metal")
    records = sorted(f"{name} {digest} embedded=1" for name, digest in expected.items())
    require(sorted(identity[3:]) == records and
            sorted(line for line in log if " embedded=" in line) == records,
            "identidades Metal divergentes")


def metal(root, ids, vector):
    clock, meter = root/"clock", root/"margins-2"
    work = jobs(read(clock/"plain.err"))
    controls(clock, work)
    log = read(root/"clock.log").decode().splitlines()
    require(log[-1] == "verified=3 dispatches_each=69 clocks=63 counters=6", "coleta Metal")
    for name in ("plain", "instrumented", "balance"):
        require(read(clock/f"{name}.out") == vector, f"vetor Metal {name}")
        results = [line for line in log if line.startswith(f"{name} exit ")]
        require(len(results) == 1 and re.fullmatch(fr"{name} exit 0 total_us [1-9][0-9]*", results[0]),
                f"execução Metal {name}")
    metal_identities(clock, meter, log)
    summary = read(meter/"margins.log").splitlines()
    require(summary[0].decode() == f"revision {ids[0]} tree {ids[1]}", "revisão Metal")
    require(summary[1].decode() == f"{log[1]} plain_stdout {sha(vector)}", "consumidor Metal")
    require(read(meter/"margins.out") == vector and len(summary) == 4, "vetor medido Metal")
    require(re.fullmatch(rb"margins exit 0 total_us [1-9][0-9]*", summary[2]), "saída Metal")
    measured = margins(summary[-1])
    readings(read(meter/"margins.err"), measured)
    return work, measured


def cuda_bundle(root):
    # Only local names. A supplied checksum line never controls a file operation.
    names = ("ids tools elapsed inspect.out inspect.err plain.out plain.err plain.status "
             "incompatible.out incompatible.err incompatible.status").split()
    data = {name: read(root/name) for name in names}
    checksums = read(root/"SHA256SUMS")
    wanted = sorted(f"{sha(value)}  {name}\n".encode() for name, value in data.items())
    require(sorted(checksums.splitlines(keepends=True)) == wanted, "inventário SHA256SUMS")
    return data


def inspection(data):
    require(data["inspect.err"] == b"" and data["inspect.out"].endswith(b"\n"),
            "inspeção CUDA incompleta")
    lines = data["inspect.out"].decode().splitlines()
    header, _, minimum = lines[-1].partition(" cuda_free_min=")
    fields = profile(header)
    _, free = observations(lines[:-1], {}, fields[3])
    require(minimum == str(free), "margem da inspeção CUDA")
    return fields


def inventory(raw, devices):
    lines = raw.decode().splitlines()
    require(len(lines) >= 6 and re.fullmatch(r"Linux \S+ x86_64", lines[0]), "plataforma CUDA")
    for name, line in zip(("rustc", "cargo"), lines[1:3]):
        require(re.fullmatch(fr"{name} 1\.100\.1 \([^)]+\)", line), f"versão de {name}")
    cards = lines[3:-2]
    eligible = r"NVIDIA GeForce RTX 4070 Laptop GPU, [0-9]+(?:\.[0-9]+)+, 8\.9"
    require(sum(bool(re.fullmatch(eligible, line)) for line in cards) == 1, "inventário da RTX")
    require(devices <= len(cards) and all(re.fullmatch(r"[^,]+, [0-9.]+, [0-9.]+", line)
                                          for line in cards), "inventário de dispositivos")
    for name, row in zip(("worker", "consumer"), lines[-2:]):
        require(re.fullmatch(f"{name} [0-9a-f]{{64}}", row), f"identidade {name}")


def cuda_run(data, work):
    path = Path("kernels/probe/reviewed/history")
    module = sha(read(path/"hermeneutic_kernels.ptx"))
    require(f"sha256={module}" in read(path/"manifest.txt").decode().splitlines(), "manifesto PTX")
    require(data["plain.status"] == b"0\n", "execução CUDA")
    expected = inspection(data)
    inventory(data["tools"], expected[1])
    stats = cuda(data["plain.err"].decode(), work, module, expected)
    total, = numbers("total_us=@\n", data["elapsed"].decode())
    require(total >= max(stats["wall_max_us"], stats["supervised_us"]), "tempo CUDA")
    return dict(stats, total_us=total, history=module)


def review(commit, m1, rtx):
    ids = subprocess.check_output(["git", "rev-parse", "HEAD", "HEAD^{tree}"], text=True).splitlines()
    revision(commit, read(m1/"ids").decode().splitlines()[1:], ids)
    bundle = cuda_bundle(rtx)
    revision(commit, bundle["ids"].decode().splitlines(), ids)
    require(not subprocess.check_output(["git", "status", "--porcelain"]), "árvore alterada")
    for get in (lambda key: read(m1/key), bundle.__getitem__):
        require(get("incompatible.out") == b"" and get("incompatible.status") == b"1\n"
                and get("incompatible.err").decode() == (
                    "Erro: perfil incompatível — Solução: confira o sistema e a placa do ensaio\n"),
                "recusa de perfil incompatível ausente")
    require(not any((m1/name).is_symlink() for name in ("clock", "margins-2")),
            "subpasta Metal inválida")
    vector = read(m1/"clock/plain.out")
    compare(vector, bundle["plain.out"])
    work, measured = metal(m1, ids, vector)
    stats = cuda_run(bundle, work)
    print("revision", commit, "tree", ids[1], "vector_sha256", sha(vector))
    print("metal-apple-m1", json.dumps(measured, sort_keys=True))
    print("cuda-rtx-4070-laptop", json.dumps(stats, sort_keys=True))


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 4, "argumentos incompletos")
        review(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]))
    except (ValueError, OSError, IndexError, KeyError, TypeError, SyntaxError,
            RecursionError, subprocess.CalledProcessError) as error:
        sys.exit(f"Erro: {error} — Solução: confira a revisão Git limpa e as duas coletas de POR-01")
