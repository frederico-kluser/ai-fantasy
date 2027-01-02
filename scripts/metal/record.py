"""Seal the complete physical run. Re-read it offline and attach approved extra logs."""
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from suite import MONTH_PLANS, ROOT, TIMEOUT_SECONDS, WIDTHS, demand, month_manifest, plan, verify
from build import LIBRARIES
from collect import valid
import margins
import probe

STAGES = ('release-consumer', 'release-guard', 'probe', 'meter', 'check', 'audit', 'pairs')
MODES = ('plain', 'instrumented', 'balance')
SERVICE_PROGRAMS = ('services', 'agenda', 'appraisal', 'goals', 'pickup')
LOCAL_PROGRAMS = {
    'services': SERVICE_PROGRAMS,
    'session': SERVICE_PROGRAMS + ('session', 'delegation'),
}
FILES = {
    'probe': ['manifest.json', 'identities.txt'] + [f'{k}.{s}' for k in MODES for s in ('out', 'err')],
    'meter': ['margins.identities', 'margins.log', 'margins.out', 'margins.err'],
    'audit': ['comparison.txt', 'disabled.log', 'plain.log', 'instrumented.log',
              'status.txt', 'worker.sha256'],
    'pairs': ['status.txt', 'identities.txt'] + [f'case-{n}-{w}.log' for n in range(10) for w in WIDTHS],
}
EXTENSIONS = {'.txt', '.log', '.out', '.err', '.json', '.sha256', '.identities', '.ready', '.md'}


def safe_name(name):
    demand(re.fullmatch(r'[A-Za-z0-9_][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_][A-Za-z0-9_.-]*)*', name),
           'invalid attachment name')
    path = Path(name)
    demand(path.suffix in EXTENSIONS or path.name in ('ids', 'sources'), 'invalid attachment type')
    return name


def read(folder, name):
    path = folder / safe_name(name)
    demand(path.resolve() == path and path.is_file(), name)
    return path.read_bytes().decode()


def clean(data, name):
    data = re.sub(r'(?:/private)?/var/folders/[^/\s]+/[^/\s]+/T/[^/\s)]+', 'TEMP', data)
    data = re.sub(r'^InstalledDir: .*$', 'InstalledDir: TOOLCHAIN', data, flags=re.M)
    demand(not re.search(r'/(?:Users|private|Volumes|home|var/folders|tmp)/', data),
           'private path ' + name)
    demand(not re.search(r'(?i)(?:gh[pousr]_|github_pat_|sk-or-v\d-)[A-Za-z0-9_-]{12,}', data),
           'possible secret ' + name)
    demand(not re.search(r'(?i)(?:authorization:\s*(?:bearer|basic)|BEGIN [A-Z ]*PRIVATE KEY)', data),
           'credentials ' + name)
    demand(not re.search(r'(?i)(api[_-]?key|token|password|secret)["\x27]?\s*[=:]\s*\S', data),
           'credential ' + name)
    demand(not re.search(r'[\x00-\x08\x0b-\x1f\x7f]', data), 'control bytes ' + name)
    return '\n'.join(line.rstrip() for line in data.split('\n'))


def capture(folder):
    files = ['ids', 'sources'] + [stage + '.log' for stage in STAGES]
    for subdir, names in FILES.items():
        actual = {p.name for p in (folder / subdir).iterdir()}
        demand(actual == set(names), 'incomplete or unexpected files in ' + subdir)
        files.extend(f'{subdir}/{name}' for name in names)
    return {name: read(folder, name) for name in files}


def sha(text):
    return sha256(text.encode()).hexdigest()


def seal(logs):
    return ''.join(f'{sha(value)}  {name}\n' for name, value in logs.items())


def check_trial(logs, case, trial):
    demand(trial.startswith(logs['ids'] + logs['sources']), 'different trial')
    demand(trial.endswith(seal(logs) + 'complete=ok\n'), 'incomplete or changed logs')
    stages = re.findall(r'^([a-z-]+)=ok$', trial, flags=re.M)
    demand(stages == [*STAGES, 'complete'], 'incomplete stages')
    demand(case.summary() in logs['probe.log'].splitlines(), 'missing mode checks')
    demand(f'--example {case.example}\n' in trial, 'wrong consumer')
    if case.packaged:
        options = 'cargo build --frozen --release -p'
        client = f'release-consumer {options} hermeneutic-core --example hc_game --example {case.example}'
        worker = f'release-guard {options} hermeneutic-driver --bin hc-guard --bin hc-play'
        commands = [s for s in trial.splitlines() if s.startswith(('release-consumer ', 'release-guard '))]
        demand(commands == [client, worker], 'package build commands')


def check_society(manifest, case):
    programs = ('biography', 'recall') if case.name == 'biography_life' else (case.program,)
    for name in programs:
        demand(manifest[name]['entry'] == 'hc_society_v1', 'society entry ' + name)


def libraries(logs, case):
    data = json.loads(logs['probe/manifest.json'])
    if case.packaged or case.name in ('interrupted', 'world', 'repair', 'quality', 'calibration'):
        month_manifest(data)
    manifest = data['kernels']
    demand({k: v['library'] for k, v in manifest.items()} == LIBRARIES, 'manifest')
    if case.packaged:
        import delivery
        delivery.verify(logs, case)
    elif case.name == 'practice':
        demand(manifest['history'].get('entry') == 'hc_history_v1', 'history entry')
        for name in ('parameters', 'authored', 'biography', 'recall', 'practice'):
            demand(manifest[name].get('entry') == 'hc_society_v1', name + ' entry')
    elif case.program in ('shifts', 'households', 'bulletins'):
        programs = ('shifts', 'parameters', 'authored')
        if case.program == 'bulletins':
            programs += ('households',)
        if case.program != 'shifts':
            programs += (case.program,)
        for name in programs:
            demand(manifest[name].get('entry') == 'hc_society_v1', name + ' entry')
        for name in ('geography', 'history', 'production'):
            demand(manifest[name].get('entry') == 'hc_history_v1', name + ' entry')
    elif case.name in LOCAL_PROGRAMS:
        demand(manifest['geography'].get('entry') == 'hc_history_v1', 'geography entry')
        for name in LOCAL_PROGRAMS[case.name]:
            demand(manifest[name].get('entry') == 'hc_society_v1', name + ' entry')
    elif any(job == 14 for job, _, _ in case.jobs):
        check_society(manifest, case)
    if case.name == 'parameters':
        demand(manifest['authored']['entry'] == 'hc_society_v1', 'authored entry')
    measured = logs['meter/margins.identities'].splitlines()
    plain = logs['probe.log'].splitlines()
    balanced = logs['probe/identities.txt'].splitlines()
    for name, digest in LIBRARIES.items():
        ident = f'{name} {digest} embedded=1'
        demand(plain.count(ident) == measured.count(ident) == 1, name + ' plain or metered')
        demand(balanced.count(f'{digest} {name}.metallib') == 1, name + ' balanced')
    demand('manifest ' + sha(logs['probe/manifest.json']) in measured, 'metered manifest')
    demand('worker ' + logs['audit/worker.sha256'].strip() in plain, 'audit worker')


def duration(log, kind):
    values = re.findall('^' + kind + r' exit 0 total_us ([0-9]+)$', log, re.M)
    demand(len(values) == 1, kind + ' duration')
    demand(0 < int(values[0]) <= TIMEOUT_SECONDS * 1_000_000, kind + ' time limit')


def verify_modes(logs, case, ids):
    expected = case.expected.decode()
    for kind in MODES:
        demand(logs[f'probe/{kind}.out'] == expected, kind + ' stdout')
        probe.validate(kind, logs[f'probe/{kind}.err'], case.jobs)
        duration(logs['probe.log'], kind)
    demand(logs['meter/margins.out'] == expected, 'metered stdout')
    meter = logs['meter/margins.log']
    demand(f'revision {ids[1]} tree {ids[2]}\n' in meter and meter in logs['meter.log'], 'meter revision')
    consumer = re.findall(r'^consumer ([a-f0-9]{64})$', logs['probe.log'], re.M)
    demand(len(consumer) == 1, 'consumer identity')
    demand(f'consumer {consumer[0]} plain_stdout {sha(expected)}' in meter.splitlines(), 'reference digest')
    duration(meter, 'margins')
    stats = margins.validate(logs['probe/plain.err'], logs['meter/margins.err'])
    wanted = ' '.join(f'{k}={v}' for k, v in stats.items())
    demand('verified=1 stdout_equal=1 ' + wanted in meter.splitlines(), 'meter counters')
    demand(stats['dispatches'] == len(case.jobs), 'metered dispatches')
    print('stdout', sha(expected), wanted)


def controls(logs):
    demand(logs['audit/status.txt'] == 'disabled 1\nplain 0\ninstrumented 0\n', 'audit status')
    digest = logs['audit/comparison.txt'].strip()
    demand(digest in logs['audit.log'] and '66 pipelines instrumentados' in digest, 'audit result')
    demand('192 eventos · 45 filas · 12 sessões de supervisão' in digest, 'audit coverage')
    statuses = []
    for case in range(10):
        for width in WIDTHS:
            name = f'case-{case}-{width}.log'
            demand(valid(case, width, case % 2, logs['pairs/' + name]), name)
            statuses.append(f'{name} {case % 2}')
    demand(statuses == logs['pairs/status.txt'].splitlines(), 'device controls')
    demand('15 controles íntegros e 15 recusas confirmadas' in logs['pairs.log'], 'pairs')
    for width in WIDTHS:
        expected = f'Metal history width={width} references=50 controls=26 branch_edges=2 mixed=1025 verified'
        demand(expected in logs['check.log'].splitlines(), expected)


def attach(folder, task, ids, logs):
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target')).resolve()
    private = next((p for p in folder.parents if p.name == '.work'), folder)
    parts = [f'base={ids[0]}\nrevision={ids[1]}\ntree={ids[2]}\n']
    for name, data in logs.items():
        data = data.replace(str(folder), 'PASTA').replace(str(target), 'TARGET').replace(str(ROOT), '.')
        data = clean(data.replace(str(private), 'WORK'), name)
        parts.append(f'\n----- {name} -----\n' + data.removesuffix('\n') + '\n')
    result = ''.join(parts).encode()
    out = folder / (task + '.txt')
    with out.open('xb') as stream:
        stream.write(result)
    print(out.name, len(result), sha256(result).hexdigest())
    print('included', ' '.join(logs))


def confirm(logs, case, ids):
    libraries(logs, case)
    verify_modes(logs, case, ids)
    if case.name in MONTH_PLANS:
        import observations
        return observations.verify(logs, case)
    return None


def main(name, destination, *extras):
    folder = Path(destination).resolve()
    case = plan(name)
    logs = capture(folder)
    ids = verify(folder, case)
    if extras == ('--seal',):
        if case.packaged:
            confirm(logs, case, ids)
        print(seal(logs), end='')
        return
    trial = read(folder, 'trial.log')
    check_trial(logs, case, trial)
    confirm(logs, case, ids)
    controls(logs)
    logs['trial.log'] = trial
    for extra in extras:
        demand(extra not in logs, 'duplicate attachment')
        logs[extra] = read(folder, extra)
    attach(folder, case.task, ids, logs)


if __name__ == '__main__':
    if len(sys.argv) < 3:
        sys.exit('Erro: argumentos inválidos — Solução: informe o plano, a pasta e os anexos opcionais')
    try:
        main(*sys.argv[1:])
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f'Erro: {exc} — Solução: preserve os registros e confira a primeira divergência')
