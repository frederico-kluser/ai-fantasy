"""UNI-01. Five settlements, six incompatible designs and one mixed batch."""
TASK = 'UNI-01'
EXAMPLE = 'check_authored'
WIDTHS = (64, 128, 256)


def calls():
    for width in WIDTHS:
        for _ in range(11):
            yield 14, 1, width
        yield 14, 7, width


def reference():
    return ''.join(
        f'village width={width} people=100 fixed=2 generated=98 homes=72 plot=28 stock=60 deficit=40 surplus=10 cap=128\n'
        f'refused width={width} beds=1 disconnected=2 overbooked=1 food=both excess=1 invalid_rows=5\n'
        for width in WIDTHS
    ).encode()
