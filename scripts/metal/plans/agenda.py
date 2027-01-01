"""FUT-01 physical sequence. Check every submission, including refusals."""
TASK = 'FUT-01'
EXAMPLE = 'check_agenda'
WIDTHS = (64, 128, 256)


def calls():
    for width in WIDTHS:
        for _ in range(51):
            yield 4, 1, width
            yield 14, 1, width
        for _ in range(3 + 4 + 4):
            yield 14, 1, width
        for rows in (1, 31, 32, 33, 1025):
            yield 14, rows, width


def reference():
    return ''.join(
        f'FUT-01 width={width} comparisons=51 pages=4 winner=16 replacement=17 fee=7 retry=5 max_rows=1025\n'
        for width in WIDTHS
    ).encode()
