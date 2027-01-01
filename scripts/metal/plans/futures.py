"""Frozen FUT-16 profiles. Each operation owns one contiguous worker trace."""
TASK = 'FUT-16'
EXAMPLE = 'check_futures'
WIDTHS = (64, 128, 256)
AUTO = ((11, False), (29, True), (47, True), (91, True))
SCALE = ((100, False, 30, 12), (300, False, 30, 37),
         (100, True, 30, 100), (100, False, 15, 12))


def social(keep, report):
    sale = (14, 14, 4) + (14,) * 16
    register = (4, 14, 14, 14)
    visit = (4,) * 4 + (14, 4)
    shift = visit + (4, 14) if keep else (14, 4) + visit
    deadline = (14, 14)
    witness = (32 if keep else 34) if report else 2
    answer = 14 if report else 13
    return sale + register + shift + deadline + (14,) * (witness + answer)


def group(name, entries, n=0, days=0, density='na'):
    jobs = tuple((x, 1) if isinstance(x, int) else x for x in entries)
    count = n * days
    size = 96 + 100 * count if count and name == 'scale' else 0
    return (name, len(jobs), n, days, density, count, size), jobs


def found(n):
    return (4, 4, 4, (14, n))


def controlled(keep):
    facts = social(keep, True)
    row = ((14, 100),)
    replay = found(100) + (14,) + row
    yield group('setup', (14,) + facts + row * 2)
    yield group('restore', replay)
    yield group('advance', row, 100, 15, 'dispersed')
    yield group('restart', replay + facts + row)


def door():
    yield group('setup', (14,) * 3 + (14, 4, 14, 14, 14) +
                (14, 14, 4, 14, 14, 14) + (4, 14, 14))
    yield group('query', (14,))
    yield group('pause', (14,) * 3)
    yield group('pause', (14,) * 3)
    yield group('query', (14,))
    yield group('resume', (4,) + (14,) * 8)
    yield group('setup', (14,))
    yield group('physical', (14,) * 4)
    yield group('physical', (14,) * 5 + (4, 14))
    yield group('physical', (14,))
    yield group('setup', (14,) * 7)


def sequence():
    yield group('setup', found(100))
    yield from controlled(False)
    yield group('setup', found(100))
    yield from controlled(True)
    yield group('setup', ((14, 100),))
    yield from door()
    for _, keep in AUTO:
        yield group('setup', found(100) + (14,) + social(keep, False) + ((14, 100),))
    for n, fair, days, _ in SCALE:
        yield group('scale', found(n) + (14, (14, n)), n, days,
                    'fair' if fair else 'dispersed')


def costs():
    for _ in WIDTHS:
        for spec, _jobs in sequence():
            yield spec


def calls():
    for width in WIDTHS:
        for _, jobs in sequence():
            for code, n in jobs:
                yield code, n, width


def reference():
    rows = []
    for w in WIDTHS:
        rows.extend([
            f'history width={w} day3=equal before=432099 first=432100 salary=0/5 debt=5/0',
            f'request width={w} quote=5/5 assessment=-3200/-1000 answer=Refuse/Ask tone=1/1 listeners=2/2',
            f'continue width={w} direct=split+permuted+reopened day=30 private=equal others_daily=97',
            f'door width={w} paid=3 lock=1296408 follow=1296409 deficit_change=1200/0 custody=0/1',
        ])
        for seed, keep in AUTO:
            rows.append(f'auto width={w} seed={seed} dismissal={int(not keep)} report=0 refusal=0')
        for n, fair, days, crowd in SCALE:
            rows.append(f'scale width={w} n={n} fair={str(fair).lower()} days={days} crowd={crowd} '
                        f'events={n * days} bytes={96 + 100 * n * days}')
    return ('\n'.join(rows) + '\n').encode()
