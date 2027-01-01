"""FUT-03. Each turn uses one scalar Society row."""
TASK = 'FUT-03'
EXAMPLE = 'check_listeners'
WIDTHS = (64, 128, 256)


def calls():
    # Sparse map and edge, dense crowd, door and window, attention,
    # whisper and changed pagination, four malformed inputs.
    for width in WIDTHS:
        for _ in range(4 + 3 + 6 + 1 + 3 + 4):
            yield 14, 1, width


def reference():
    return ''.join(
        f'FUT-03 width={width} sparse=14/56 dense=9900/9900 open=10 closed=4 witnesses=9 pages=3/9 fact=76\n'
        for width in WIDTHS
    ).encode()
