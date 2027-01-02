"""EXE-01. One private archive, two forks, independent process restarts."""
from plans import interrupted

TASK = 'EXE-01'
EXAMPLE = 'check_world'
WIDTHS = (64, 128, 256)
PAGE = (14,)
FORK = PAGE * (1 + 2 * 3)  # Physical fork, two biographies with one private step each.
ARRIVED = PAGE * 6  # Four physical grants and postings, notice and capabilities.
LOCKED = PAGE * 5 + (4, 14) + PAGE * 2  # Includes replanning and geometry.
FINISH = PAGE * 5 + interrupted.ROW  # Follow, authorize, clock, census.
RETRY = PAGE * 10 + interrupted.ROW  # Replan, retry grants and postings before close.


def pause(restart):
    purchase = PAGE * 3 + (14, 4, 14, 14, 14) + (14, 14, 4, 14, 14, 14)
    personal = (4, 4, 14, 14) * 2  # Start, annotation, confirm and remember.
    opened = (14, 4, 14, 14, 14)  # Catalog, issue and projected departure.
    return interrupted.market(restart) + purchase + personal + opened + PAGE * 3


def branches():
    # Two private queries, then one fork per alternative. For each answer:
    # wrong branch, revision and ID, success, duplicate, contradicting report.
    checks = PAGE * 3
    replay = PAGE * 2
    return (PAGE * 2 + FORK * 2 + checks + ARRIVED + replay + checks + LOCKED + replay
            + FINISH + RETRY + PAGE * 4)


def calls():
    direct = pause(False) + branches()
    reopened = pause(True) + branches()
    sealed = pause(True) + FORK + LOCKED + RETRY + PAGE
    for width in WIDTHS:
        for job in direct + reopened + sealed:
            code, rows = job if isinstance(job, tuple) else (job, 1)
            yield code, rows, width


def reference():
    return ''.join(
        f'world width={w} days=15 pending=1 restart=equal branches=3/4 isolated=1\n'
        f'continuation width={w} days=30 replies=arrived/door consumed=1296409/1296411 replay=equal\n'
        for w in WIDTHS
    ).encode()
