"""MVP-01. Private control, speech counterfactual and two delivered runs."""
from month_order import FOCUSED, FORMATION, MONTH, NEWS

TASK = 'MVP-01'
EXAMPLE = 'check_society'
WIDTHS = (64, 128, 256)


def calls():
    for width in WIDTHS:
        for job in FORMATION + MONTH + NEWS + MONTH + FOCUSED:
            yield job, 1, width


def reference():
    return ''.join(
        f'autonomy width={w} seed=98713 days=30 balances=30 news=confirmed focus=exact\n'
        for w in WIDTHS
    ).encode()
