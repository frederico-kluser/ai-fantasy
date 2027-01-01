"""FUT-12. Actual speech, hearing, support, private credit and replay."""

TASK = 'FUT-12'
EXAMPLE = 'check_rumors'
WIDTHS = (64, 128, 256)


def calls():
    # Reconstruct a private cut with zero, one or two assessment changes.
    empty, one, two = 2, 3, 4
    direct = empty + one
    say = 1 + 3 + 1  # open, propose/hear/commit and bind the account
    ring = direct + 2 * empty + 3 * (say + one)
    withdrawal = 2 * direct + empty + 3 * say + 3 * one + 2
    before = direct + 2 * empty + 1 + say + 3 * one  # book and reopen
    after = say + 1 + 2 * two + empty + one + two  # absence, two paths, cuts
    masks = 2 * (empty + say + one)
    dispute = 2 * direct + 2 * empty + 5 * say + 5 * one + two
    limits = direct + 4 * say + empty + 2
    crossed = empty + 1 + one + say + 1
    for width in WIDTHS:
        for group in (ring, withdrawal, before, after, masks, dispute,
                      limits, crossed):
            for _ in range(group):
                yield 14, 1, width


def reference():
    return ''.join(
        f'ring width={width} first=6400 second=5120 origins=1 own=10000\n'
        f'withdraw width={width} combined=12800 remaining=6400 sources=1\n'
        f'change width={width} before=-3200 after=-2300 away=-3200 cash=10\n'
        for width in WIDTHS
    ).encode()
