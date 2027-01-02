"""MVP-01. Two direct futures and two independent installed replays."""
from month_order import AFTER, FOCUSED, FORMATION, PENDING

TASK = 'MVP-01'
EXAMPLE = 'check_society'
WIDTHS = (64, 128, 256)


def calls():
    for width in WIDTHS:
        for job in FORMATION + PENDING + AFTER * 2 + FOCUSED * 2:
            yield job, 1, width


def reference():
    return ''.join(
        f'continuation width={w} seed=98713 days=30 branches=2 pending=exact replay=exact\n'
        for w in WIDTHS
    ).encode()
