"""MVP-01. Capture private counters and bind each cut to its installed world."""
from itertools import chain
from struct import pack
import re

from suite import MONTH_PLANS, WIDTHS, demand
from delivery import MODES, private, read, sha


SHARED = ('midnight', 'pending', 'arrival')
LAST = {'autonomy': 'autonomy', 'continuation': 'blocked'}
LIMIT = 16 << 20
SAVE = b'HCU1LE\r\n' + pack('<Q', 0x4558453032000002)
IDENTIFIER = r'[a-z][a-z0-9_]*'


def cuts(case):
    demand(case.name in MONTH_PLANS and case.packaged, 'observation plan')
    return (*SHARED, LAST[case.name])


def metric(line):
    name, *fields = line.split(' ')
    demand(fields and re.fullmatch(IDENTIFIER, name), 'observation name')
    keys = []
    for field in fields:
        key, separator, value = field.partition('=')
        demand(separator and re.fullmatch(IDENTIFIER, key), 'observation key')
        demand(re.fullmatch(r'[+-]?[0-9]+', value), 'observation value')
        keys.append(key)
    demand(len(set(keys)) == len(keys), 'duplicate observation key')
    return tuple(keys) if name == 'time' else line


def checkpoint(path, world):
    data = read(path, 0o600)
    demand(32 + len(world) < len(data) <= LIMIT and data.startswith(SAVE), 'HCU1 save')
    demand(data[16:24] == world[16:24], 'save rules')
    demand(data[24:32] == pack('<II', 1, len(world)) and data.startswith(world, 32), 'save origin')
    return len(data), sha(data)


def measurements(path):
    body = read(path, 0o600)
    demand(body.isascii() and body.endswith(b'\n'), 'ASCII observation file')
    return body[:-1].decode().split('\n')


def capture(case, destination, kind):
    directory = destination.observations
    private(directory)
    expected = {f'{w}-{key}.hcu' for w in WIDTHS for key in cuts(case)}
    expected.update(f'{w}.txt' for w in WIDTHS)
    demand({p.name for p in directory.iterdir()} == expected, 'observation inventory')
    lines = []
    for width, root in zip(WIDTHS, destination.roots, strict=True):
        tag = f'{case.name} {kind} {width}'
        world = read(root / 'A/world.hcu', 0o600)
        for key in cuts(case):
            size, digest = checkpoint(directory / f'{width}-{key}.hcu', world)
            lines.append(f'checkpoint {tag} {key} {size} {digest}')
        for row in measurements(directory / f'{width}.txt'):
            lines.append(f'observation {tag} {row}')
    compare(case, lines, (kind,))
    return lines


def identities(rows, case, tag):
    result = {}
    for key in cuts(case):
        prefix = f'checkpoint {tag} {key} '
        match = re.fullmatch(re.escape(prefix) + r'([1-9][0-9]{0,7}) ([a-f0-9]{64})', next(rows, ''))
        demand(match and 32 < int(match[1]) <= LIMIT, 'checkpoint ' + key)
        result[key] = int(match[1]), match[2]
    demand(len({digest for _, digest in result.values()}) == len(result), 'repeated checkpoint')
    return result


def counters(rows, tag, first):
    prefix = f'observation {tag} '
    metrics = []
    while first.startswith(prefix):
        metrics.append(metric(first[len(prefix):]))
        first = next(rows, '')
    demand(any(isinstance(m, tuple) for m in metrics), 'missing timings')
    demand(any(isinstance(m, str) for m in metrics), 'missing outcomes')
    return metrics, first


def compare(case, lines, modes):
    rows = iter(lines)
    pending = next(rows, '')
    reference = None
    for mode in modes:
        for width in WIDTHS:
            tag = f'{case.name} {mode} {width}'
            values = identities(chain((pending,), rows), case, tag)
            measures, pending = counters(rows, tag, next(rows, ''))
            current = values, measures
            demand(reference is None or reference == current, 'changed observations ' + tag)
            reference = current
    demand(not pending, 'extra month observations')
    return reference


def verify(logs, case):
    results = []
    for name, modes in [('probe.log', MODES[:3]), ('meter/margins.log', MODES[3:])]:
        selected = [s for s in logs[name].splitlines() if s.startswith(('checkpoint', 'observation'))]
        results.append(compare(case, selected, modes))
    demand(results[0] == results[1], 'changed meter observations')
    return results[0][0]
