"""FUT-11. Real agreement, sale, deadline, amendment and private judgments."""
TASK = 'FUT-11'
EXAMPLE = 'check_loans'
WIDTHS = (64, 128, 256)


def calls():
    scene = 1 + 2 * 3  # open, request and acceptance
    service = (14, 4, 14, 14, 14)  # appraisal, route, goal, grant, permit
    issue = 1 + scene + 2 + 4 + 3  # expense, promise, sale, handoff checks
    late = 8
    renewal = scene + 5
    futures = 7
    private = 7 + 6
    limits = 7
    for width in WIDTHS:
        yield 14, 1, width  # opening lot
        for job in service:
            yield job, 1, width
        for _ in range(issue + late + renewal + futures + private + limits):
            yield 14, 1, width


def reference():
    return ''.join(
        f'promise width={width} heard=0 delivered=112 debt=5 right=5 cash=2/10/8\n'
        f'partial width={width} left=3 late=301 paid=302 replay=equal cash=0/15/5\n'
        f'private width={width} legacy=-5000 revised=-2300 delta=900 neighbor=-3200 unpaid=5\n'
        for width in WIDTHS
    ).encode()
