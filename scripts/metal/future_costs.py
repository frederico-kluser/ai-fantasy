"""Offline FUT-16 reader. Bind timed operations to the four qualified passes."""
from collections import defaultdict
from contextlib import redirect_stdout
from dataclasses import dataclass
from importlib.util import module_from_spec, spec_from_file_location
from io import StringIO
from pathlib import Path
import re
from statistics import median
import sys

from suite import HERE, demand, geometry, plan
import margins
import record

LABEL = r'[A-Za-z0-9_][A-Za-z0-9_.-]{0,63}'
FIELDS = 'FUT dispatch_ns=@ gate_ns=@ copy_ns=@ send_ns=@ read_ns=@'
COSTS = ('Supervisor', 'Admissão exclusiva', 'Cópia do pedido', 'Envio', 'Recepção')


@dataclass
class Run:
    spec: tuple
    elapsed: int
    dispatches: list
    memory: dict
    width: int | None

    def durations(self):
        return tuple(map(sum, zip(*self.dispatches))) if self.dispatches else (0,) * len(COSTS)


def distribution(values):
    """First occurrence, N after first, median and nearest-rank p95."""
    tail = sorted(values[1:])
    if not tail:
        return values[0], 0, None, None
    return values[0], len(tail), median(tail), tail[(95 * len(tail) - 1) // 100]


def rates(spec, elapsed):
    _, _, _, days, _, events, size = spec
    seconds = elapsed / 10**9
    return (days * 86400 / seconds if days else None,
            events / seconds if events or days else None,
            size / events if events and size else None)


def segments(jobs, groups):
    position = 0
    for spec in groups:
        name, count, people, days, density, events, size = spec
        demand(re.fullmatch(LABEL, name) and re.fullmatch(LABEL, density), 'operation label')
        fields = count, people, days, events, size
        demand(all(type(x) is int and x >= 0 for x in fields), 'negative or noninteger count')
        demand(name != 'setup' or count > 0, 'empty setup')
        block = jobs[position:position + count]
        demand(len(block) == count, 'insufficient dispatches')
        demand(len({w for _, _, w in block}) <= 1, 'operation crosses widths')
        yield tuple(spec), block
        position += count
    demand(position == len(jobs), 'unclaimed dispatches')


def schedule(case):
    demand((case.task, case.example) == ('FUT-16', 'check_futures'), 'expected FUT-16')
    source = spec_from_file_location('futures', HERE/'plans/futures.py')
    module = module_from_spec(source)
    source.loader.exec_module(module)
    groups = tuple(module.costs())
    list(segments(case.jobs, groups))
    return groups


def device(job):
    code, rows, width = job
    return f'Metal device=Apple M1 job={code} rows={rows} width={width}'


def memory(jobs, lines):
    if not jobs:
        return {}
    bodies = []
    estimates = []
    for job in jobs:
        # Capture a whole log record. The original margin checker below still
        # verifies every phase including release and the HCS1 readback grant.
        for line in lines:
            bodies.append(line)
            if line.startswith('Metal device='):
                break
    expected = '\n'.join(map(device, jobs))
    text = '\n'.join(bodies) + '\n'
    stats = margins.validate(expected, text)
    prices = r'phase=upload requested=\d+ price=(\d+) live=\d+ current=(\d+) delta=(\d+) '
    for price, current, delta in re.findall(prices, text):
        estimates.append(int(current) - int(delta) + int(price))
    demand(len(estimates) == len(jobs), 'allocation count')
    stats['estimate'] = max(estimates)
    stats['requested'] = sum(geometry(*job)[1] for job in jobs)
    stats['rows'] = sum(rows for _, rows, _ in jobs)
    return stats


def dispatch(lines, job):
    demand(next(lines, '') == device(job), 'timed dispatch differs from plan')
    sample = margins.match(FIELDS, next(lines, ''))
    demand(0 < sample[0] and sum(sample[1:]) <= sample[0], 'supervisor intervals')
    return sample


def operation(spec, jobs, lines, journal):
    name = spec[0]
    if name != 'setup':
        demand(next(lines, '') == 'FUT begin=' + name, 'operation start ' + name)
    samples = [dispatch(lines, job) for job in jobs]
    elapsed = sum(s[0] for s in samples)
    if name != 'setup':
        stop = re.fullmatch(r'FUT end=([A-Za-z0-9_.-]+) elapsed_ns=([0-9]+)', next(lines, ''))
        demand(stop and stop[1] == name, 'operation end ' + name)
        demand(int(stop[2]) >= elapsed, 'shorter than supervisor ' + name)
        elapsed = int(stop[2])
    demand(elapsed > 0, 'empty interval')
    return Run(spec, elapsed, samples, memory(jobs, journal), jobs[0][2] if jobs else None)


def analyze(jobs, groups, trace, journal, total):
    demand(trace.endswith('\n') and journal.endswith('\n'), 'truncated evidence')
    lines = iter(trace.splitlines())
    meter = iter(journal.splitlines())
    results = []
    for index, (spec, block) in enumerate(segments(jobs, groups), 1):
        try:
            results.append(operation(spec, block, lines, meter))
        except ValueError as exc:
            raise ValueError(f'operation {index} {spec[0]} ({spec[1]} dispatches), {exc}') from exc
    demand(next(lines, None) is None and next(meter, None) is None, 'extra records')
    demand(results and sum(r.elapsed for r in results) <= total, 'operation sum exceeds process')
    return results


def seal(total, identities, output, trace):
    return (f'timing exit 0 total_ns {total}\n'
            f'identities {record.sha(identities)}\nstdout {record.sha(output)}\n'
            f'stderr {record.sha(trace)}\n')


def verify_seal(data, identities, output, trace):
    match = re.match(r'timing exit 0 total_ns ([1-9][0-9]*)\n', data)
    demand(match, 'timing duration')
    elapsed = int(match[1])
    demand(data == seal(elapsed, identities, output, trace), 'inconsistent timing files')
    return elapsed


def reference(folder, case):
    logs = record.capture(folder)
    trial = record.read(folder, 'trial.log')
    record.check_trial(logs, case, trial)
    record.libraries(logs, case)
    record.controls(logs)
    with redirect_stdout(StringIO()):
        record.verify_modes(logs, case, logs['ids'].splitlines())
    return logs


def digest(path):
    return record.sha(path.read_bytes().decode())


def identity(logs, timed_consumer):
    demand(re.fullmatch('[0-9a-f]{64}', timed_consumer), 'diagnostic consumer identity')
    original, = re.findall(r'^consumer ([0-9a-f]{64})$', logs['probe.log'], re.M)
    worker = logs['audit/worker.sha256'].strip()
    sources = [HERE/'future_costs.py', HERE/'measure_futures.py', HERE/'plans/futures.py']
    prefix = ''.join(f'{s.name} {digest(s)}\n' for s in sources)
    return (prefix + f'ids {record.sha(logs["ids"])}\ninputs {record.sha(record.seal(logs))}\n'
            f'worker {worker}\nconsumer {original}\ntimed_consumer {timed_consumer}\n')


def process(folder, case, logs):
    root = folder / 'costs'
    demand(root.resolve() == root, 'symlinked diagnostic')
    ids = record.read(root, 'identities.txt')
    binary, = re.findall(r'^timed_consumer ([0-9a-f]{64})$', ids, re.M)
    demand(ids == identity(logs, binary), 'wrong revision or original binaries')
    output = record.read(root, 'timing.out')
    trace = record.read(root, 'timing.err')
    demand(output.encode() == case.expected, 'timed consumer output')
    total = verify_seal(record.read(root, 'run.log'), ids, output, trace)
    results = analyze(case.jobs, schedule(case), trace, logs['meter/margins.err'], total)
    return render(results, total)


def number(value):
    if value is None:
        return '—'
    if isinstance(value, int):
        return str(value)
    return f'{value:.3f}'.rstrip('0').rstrip('.').replace('.', ',')


def row(*fields):
    return '| ' + ' | '.join(v if isinstance(v, str) else number(v) for v in fields) + ' |'


def table(columns, records):
    return '\n'.join([row(*columns), row(*['---'] * len(columns)), *records])


def latency(groups):
    records = []
    for label, runs in groups.items():
        dist = distribution([r.elapsed for r in runs])
        records.append(row(label, len(runs), *dist))
    return table(['Operação', 'N', 'Primeira', 'N restante', 'Mediana', 'p95'], records)


def dispatches(results):
    samples = [d for result in results for d in result.dispatches]
    records = [row(label, *distribution(values)) for label, values in zip(COSTS, zip(*samples))]
    return table(['Intervalo', 'Primeiro', 'N restante', 'Mediana', 'p95'], records)


def grouped_costs(groups):
    rows = []
    for label, runs in groups.items():
        durations = [r.durations() for r in runs]
        totals = tuple(map(sum, zip(*durations)))
        count = sum(len(r.dispatches) for r in runs)
        rows.append(row(label, count, *totals))
    return table(['Operação', 'Despachos', *COSTS], rows)


def allocations(groups):
    rows = []
    labels = ['Operação', 'Alocações', 'Linhas', 'Pedido total', 'Reserva', 'Vivo',
              'Base + reserva', 'Dispositivo', 'Variação', 'Margem', 'RSS']
    peaks = ('price_peak', 'live_peak', 'estimate', 'device_peak', 'delta_peak')
    for label, runs in groups.items():
        meters = [r.memory for r in runs if r.memory]
        if not meters:
            continue
        counts = [sum(m[k] for m in meters) for k in ('dispatches', 'rows', 'requested')]
        high = [max(m[k] for m in meters) for k in peaks]
        rows.append(row(label, *counts, *high, min(m['margin_min'] for m in meters),
                        max(m['rss_peak'] for m in meters)))
    return table(labels, rows)


def baseline(results):
    sizes = {}
    for run in results:
        name, _, people, days, density, _, size = run.spec
        if people > 0 and days > 0 and size > 0:
            key = name, people, density, run.width
            if key not in sizes or days < sizes[key][0]:
                sizes[key] = days, size
    return sizes


def scales(results):
    sizes = baseline(results)
    records = []
    for sample in results:
        if not any(sample.spec[i] for i in (3, 5, 6)):
            continue
        name, _, people, days, density, events, size = sample.spec
        start, initial = sizes.get((name, people, density, sample.width), (0, 0))
        growth = size - initial if size and initial and days > start else None
        records.append(row(name, sample.width, people, days, density, sample.elapsed, events, size,
                           growth,
                           *rates(sample.spec, sample.elapsed)))
    return table(['Amostra', 'Largura', 'Pessoas', 'Dias', 'Concentração', 'ns', 'Eventos',
                  'Arquivo', 'Crescimento',
                  's simulados/s', 'Eventos/s', 'B/evento'], records)


def render(results, total):
    groups = defaultdict(list)
    for run in results:
        name, _, people, days, density, _, _ = run.spec
        label = f'{name} ({people}, {days}, {density})'
        groups[label].append(run)
    return f"""## Custo local dos futuros

O processo diagnóstico levou {total} ns. Os intervalos abaixo estão em nanossegundos. Cada grupo reúne as larguras na ordem do plano e identifica população, dias e concentração. A primeira observação fica separada. A mediana e o p95 por posto superior usam as demais. Um traço indica ausência de amostra aplicável.

### Operações do consumidor

{latency(groups)}

Os intervalos abrangem a chamada completa. Para `setup`, somente a soma dos despachos foi medida. A abertura do processo filho integra a retomada. O custo da instrumentação faz parte das amostras.

### Intervalos de cada despacho

{dispatches(results)}

### Somas por grupo

{grouped_costs(groups)}

O supervisor inclui o processo do executor até o retorno. A admissão mede o acesso ao bloqueio exclusivo sem espera. A cópia mede o empacotamento no host. Envio e recepção incluem esperas nos canais. A fila interna do Metal e o custo isolado de cópia na GPU permanecem desconhecidos.

### Memória unificada em bytes

{allocations(groups)}

A passagem de margens registrou uma alocação por despacho e a volta à base. Pedido total é volume acumulado. Reserva, buffer vivo, base mais reserva, uso do dispositivo, variação e RSS são máximos por grupo. A margem é o menor valor observado. Os sensores amostram as etapas do protocolo.

### Escala em ordem de execução

{scales(results)}

Arquivo e crescimento estão em bytes. O crescimento compara a menor duração positiva da mesma operação, largura, população e concentração. As taxas usam o tempo da própria operação completa. Os eventos e os tamanhos pertencem à receita conferida pelo consumidor."""


def main():
    demand(len(sys.argv) == 2, 'expected a qualification directory')
    folder = Path(sys.argv[1]).resolve()
    case = plan('futures')
    print(process(folder, case, reference(folder, case)))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError) as exc:
        sys.exit(f'Erro: {exc} — Solução: confira a revisão e as duas coletas completas')
