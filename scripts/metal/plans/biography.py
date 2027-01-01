"""Physical FUT-02 calls. The subprocess inherits the supervisor's log."""
TASK = 'FUT-02'
EXAMPLE = 'check_biography'
WIDTHS = (64, 128, 256)


def calls():
    opening = (4,) + (4, 14) * 5 + (14,) * 8
    news = (4, 14) + (14,) * 6
    branches = (14,) * (2 + 12)
    child = (4,) * 5 + (14, 14, 4, 14)
    resumed = (4, 14) * 2 + (14,) * 7
    for width in WIDTHS:
        for job in opening + news + branches + child + resumed:
            yield job, 1, width


def reference():
    return ''.join(
        f'roles width={width} worker=7 employer=8 bakery=55 hire=12 once=true reverse=0 boundary=42 future_cause=rejected\n'
        f'news width={width} reader=9 day7=1 day8=2 salary=hidden employer=hidden stranger=0\n'
        f'branches width={width} day=5 pages=3 pending=99 scope=verified future=hidden replay=equal child=true\n'
        for width in WIDTHS
    ).encode()
