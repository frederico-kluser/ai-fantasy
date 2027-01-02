"""Seal only game components installed by the consumer, detached from the creator."""
from contextlib import contextmanager
from dataclasses import dataclass
from hashlib import sha256
import os
from pathlib import Path
import re
import stat
from tempfile import TemporaryDirectory

from suite import MONTH_PLANS, ROOT, WIDTHS, demand
from build import LIBRARIES

SOURCE = ROOT / 'crates/engine/examples/check_package'
PROGRAMS = ('agenda', 'session', 'biography', 'recall', 'shifts', 'practice',
            'households', 'repair', 'bulletins', 'quality', 'history', 'production')
MODES = ('plain', 'instrumented', 'balance', 'margins')
PARTS = {'hc-game': 0o700, 'hc-guard': 0o700, 'world.hcu': 0o600, 'LICENSE': 0o600, 'README.md': 0o600}
MAXIMUM = 128 << 20


def sha(data):
    return sha256(data).hexdigest()


def read(path, mode=None):
    meta = path.lstat()
    demand(stat.S_ISREG(meta.st_mode) and path.resolve() == path, 'file identity')
    demand(0 < meta.st_size <= MAXIMUM, 'file length')
    if mode is not None:
        demand(meta.st_uid == os.getuid() and meta.st_nlink == 1, 'private file')
        demand(stat.S_IMODE(meta.st_mode) == mode, 'file permissions')
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), 'rb') as source:
        demand(os.path.samestat(meta, os.fstat(source.fileno())), 'changed component')
        data = source.read(meta.st_size + 1)
    demand(len(data) == meta.st_size, 'truncated component')
    return data


def modules(target):
    result = {}
    for path in (target / 'build').rglob('*.metallib'):
        data = read(path)
        demand(sha(data) == LIBRARIES.get(path.stem), 'library ' + path.name)
        result[path.stem] = data
    demand(result.keys() == LIBRARIES.keys(), 'incomplete Metal build')
    return result


def executable(data):
    demand(len(data) >= 32 and data[:8] == bytes.fromhex('cffaedfe0c000001')
           and data[12:16] == bytes.fromhex('02000000'), 'arm64 Mach-O executable')


def declarations():
    return [f'delivery library {k} {LIBRARIES[k]}' for k in PROGRAMS]


def inspect(target, full, play, server):
    demand(full == target / 'hc-guard' and play == target / 'hc-play', 'worker selection')
    demand(server.name == 'hc_game' and server.parent.name == 'examples', 'game selection')
    binaries = {'worker': read(full), 'play': read(play), 'server': read(server)}
    for data in binaries.values():
        executable(data)
    for name, lib in modules(target).items():
        demand(binaries['worker'].count(lib) == 1, 'creator worker ' + name)
        demand(binaries['play'].count(lib) == int(name in PROGRAMS), 'installed worker ' + name)
        demand(lib not in binaries['server'], 'server contains library ' + name)
    demand(binaries['play'].count(b'MTLB') == len(PROGRAMS), 'unidentified game library')
    demand(b'MTLB' not in binaries['server'], 'unidentified server library')
    return [f'delivery {k} {sha(v)}' for k, v in binaries.items()] + declarations()


@dataclass(frozen=True)
class Destination:
    kind: str
    roots: tuple
    observations: Path | None = None


def private(path):
    meta = path.lstat()
    demand(path.resolve() == path and stat.S_ISDIR(meta.st_mode), 'private path')
    demand(meta.st_uid == os.getuid() and stat.S_IMODE(meta.st_mode) == 0o700, 'private directory')


def retained(flags, case):
    target = Path(flags.get('CARGO_TARGET_DIR', ''))
    demand(target.is_absolute() and target.resolve() == target and target.is_dir(), 'absolute target')
    parent = target.parent / 'delivery'
    demand(parent != ROOT and ROOT not in parent.parents, 'delivery outside the checkout')
    parent.mkdir(mode=0o700, exist_ok=True)
    private(parent)
    return parent / case.task


@contextmanager
def storage(case, kind, flags):
    demand(case.packaged and kind in MODES, 'package scope')
    with TemporaryDirectory() as temp:
        base = Path(temp).resolve()
        final = retained(flags, case) if kind == 'plain' else base / '256'
        roots = (base / '64', base / '128', final)
        for directory, suffix in zip(roots, ('_64', '_128', ''), strict=True):
            directory.mkdir(mode=0o700)
            private(directory)
            flags['HC_DELIVERY' + suffix] = str(directory)
        observations = None
        if case.name in MONTH_PLANS:
            demand(base != ROOT and ROOT not in base.parents, 'observations outside checkout')
            observations = base / 'observations'
            observations.mkdir(mode=0o700)
            private(observations)
            flags['HC_OBSERVATIONS'] = str(observations)
        yield Destination(kind, roots, observations)


def manifest(folder):
    private(folder)
    demand({p.name for p in folder.iterdir()} == PARTS.keys(), 'package inventory')
    result = {}
    for name, mode in PARTS.items():
        data = read(folder / name, mode)
        if name == 'world.hcu':
            demand(data.startswith(b'HCU1LE\r\n') and len(data) > 8, 'HCU1')
        if name in ('hc-game', 'hc-guard'):
            executable(data)
        if name in ('LICENSE', 'README.md'):
            demand(data == read(SOURCE / name), 'changed documentation')
        result[name] = (len(data), sha(data))
    return result


def rows(kind, width, files):
    return [f'package {kind} {width} A=B {name} {mode:o} {files[name][0]} {files[name][1]}'
            for name, mode in PARTS.items()]


def seal(destination):
    lines = []
    first = None
    for width, root in zip(WIDTHS, destination.roots, strict=True):
        private(root)
        demand({p.name for p in root.iterdir()} == {'A', 'B'}, 'installation pair')
        a = manifest(root / 'A')
        demand(a == manifest(root / 'B'), 'different installation')
        demand(first is None or a == first, 'different package width')
        first = a
        lines.extend(rows(destination.kind, width, a))
    return lines


def binaries(log, kind):
    lines = log.splitlines()
    actual = [line for line in lines if line.startswith('delivery ')]
    demand(actual[3:] == declarations(), 'game library set')
    ids = {}
    for key, line in zip(('worker', 'play', 'server'), actual[:3], strict=True):
        demand(re.fullmatch(f'delivery {key} [a-f0-9]{{64}}', line), 'binary identity')
        ids[key] = line.split()[-1]
    demand(len(set(ids.values())) == 3, 'distinct release binaries')
    worker = ids['worker']
    label = f'{worker} hc-guard' if kind == 'balance' else f'worker {worker}'
    demand(lines.count(label) == 1, 'different creator worker')
    return ids


def pair(lines, kind, width):
    result = {}
    for name, mode in PARTS.items():
        entry = next(lines, '')
        prefix = f'package {kind} {width} A=B {name} {mode:o}'
        demand(entry.startswith(prefix + ' '), 'missing package entry')
        size_hash = re.fullmatch(r' ([1-9][0-9]{0,8}) ([a-f0-9]{64})', entry[len(prefix):])
        demand(size_hash and int(size_hash[1]) <= MAXIMUM, 'invalid component')
        result[name] = (int(size_hash[1]), size_hash[2])
    return result


def records(log, modes):
    lines = iter(line for line in log.splitlines() if line.startswith('package '))
    result = {}
    for kind in modes:
        first, second, last = [pair(lines, kind, width) for width in WIDTHS]
        demand(first == second == last, 'different component at another width')
        result[kind] = first
    demand(next(lines, None) is None, 'unexpected package entry')
    return result


def verify(logs, case):
    demand(case.packaged, 'unexpected package')
    plain = binaries(logs['probe.log'], 'plain')
    balanced = binaries(logs['probe/identities.txt'], 'balance')
    metered = binaries(logs['meter/margins.identities'], 'margins')
    demand(plain['server'] == balanced['server'] != metered['server'], 'server variant')
    demand(len({plain['play'], balanced['play'], metered['play']}) == 3, 'worker variants')
    packages = records(logs['probe.log'], MODES[:3])
    packages.update(records(logs['meter/margins.log'], MODES[3:]))
    demand(packages['plain'] == packages['instrumented'], 'instrumented package')
    demand(read(SOURCE / 'LICENSE') == read(ROOT / 'LICENSE'), 'MIT license')
    for mode, binary in zip(MODES, (plain, plain, balanced, metered), strict=True):
        files = packages[mode]
        demand(files['hc-guard'][1] == binary['play'], 'installed game worker')
        demand(files['hc-game'][1] == binary['server'], 'installed server')
        demand(files['world.hcu'] == packages['plain']['world.hcu'], 'world identity')
        for name in ('LICENSE', 'README.md'):
            body = read(SOURCE / name)
            demand(files[name] == (len(body), sha(body)), 'installed notice')
