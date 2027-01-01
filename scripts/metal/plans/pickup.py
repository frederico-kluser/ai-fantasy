"""FUT-08. Service permissions, local collection, compensation and replay."""
TASK = 'FUT-08'
EXAMPLE = 'check_pickup'
WIDTHS = (64, 128, 256)


def calls():
    service = (14, 4, 14, 14, 14)  # appraisal, path, goal, agenda, permit
    holds = 5 + 4
    door = 3 + 1 + 12  # settlement, agenda, blocked and resumed paths
    race = 9
    credit = 7
    limits = 4 + 5
    for width in WIDTHS:
        for job in service * 3:
            yield job, 1, width
        for _ in range(holds + door + race + credit + limits):
            yield 14, 1, width


def reference():
    return ''.join(
        f'hold width={width} winner=7 cash=5/4/10 last=2 expired=121\n'
        f'door width={width} paid=3/12 custody=1 taken=1 eaten=1 hunger=6800+17\n'
        f'race width={width} refund=5/10 pickup=3/12 pending=15/0\n'
        f'credit width={width} principal=2 delivery=112 paid=300 outstanding=0\n'
        for width in WIDTHS
    ).encode()
