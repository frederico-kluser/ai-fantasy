"""VIV-01. One retained market, two real forks and an independent restart."""
from plans import futures

TASK = 'VIV-01'
EXAMPLE = 'check_futures'
WIDTHS = (64, 128, 256)
ROW = ((14, 100),)


def market(restart):
    start = futures.found(100) + (14,)
    story = futures.social(True, True)
    # Reopening verifies the census before replaying the social receipts.
    return start + (ROW + story if restart else story + ROW)


def pause(restart):
    purchase = (14,) * 3 + (14, 4, 14, 14, 14) + (14, 14, 4, 14, 14, 14)
    issue = (4, 14, 14)
    query = () if restart else (14,)
    return purchase + issue + query + (14,) * 6 + query


def forks():
    split_and_lock = (14,) * 3
    duplicate_and_conflicts = (14,) * 3
    collected = (14,) * 4 + duplicate_and_conflicts
    obstructed = (14,) * 5 + (4, 14) + duplicate_and_conflicts
    follow = (14,) * 7
    repeated_report_and_follow = (14,) * 4
    return split_and_lock + collected + obstructed + follow + repeated_report_and_follow


def month():
    # Handoff, optional collection and meal (agenda and ledger), final clock, census.
    return (14, 14) + ROW + (14,) * 6 + ROW


def calls():
    for width in WIDTHS:
        for restart in (False, True):
            for job in market(restart) + pause(restart) + forks() + month():
                code, rows = job if isinstance(job, tuple) else (job, 1)
                yield code, rows, width


def reference():
    lines = []
    for width in WIDTHS:
        lines.extend([
            f'pickup width={width} pause=1296407 arrival=1296408 follow=1296409 branches=3/4 restart=equal',
            f'month width={width} days=30 retry=1296410 eaten=1296409/1296411 cash=2/18 '
            'daily=equal absent=98 histories=distinct',
        ])
    return ('\n'.join(lines) + '\n').encode()
