"""FUT-13. Paid pickup, conditional cuts, delegated reports and child branches."""
TASK = 'FUT-13'
EXAMPLE = 'check_delegation'
WIDTHS = (64, 128, 256)


def calls():
    row = (14,)
    permit = (14, 4, 14, 14, 14)  # appraisal, route, goal, agenda and grant
    paid = permit * 2 + row * 3
    issue = (4, 14, 14)  # route, delegation and initial agenda
    cut = row * 3  # delegation, agenda and expirations
    collect = row * 4  # attempt, agenda, physical verdict and posting
    blocked = collect + (14, 4, 14)  # fresh assessment, route and wait
    retry = row * 4
    filtered = row * 2 + cut * 2
    engine = issue * 2 + filtered + row + collect * 2 + row + row * 4
    paused = issue + cut * 2
    restored = paused + row * 2 + paused
    replay = paused + blocked + retry + row
    obstacle = restored + blocked + row * 2 + retry + replay
    branches = issue + row * 4 + issue + row * 2 + blocked + collect
    delays = issue + row * 4 + collect + blocked
    conflict = issue + blocked + issue + cut + row
    invalid = (4, 14) * 2 + issue + row + blocked
    for width in WIDTHS:
        for job in paid + engine + obstacle + branches + delays + conflict + invalid:
            yield job, 1, width


def reference():
    return ''.join(
        f'engine width={width} arrived=119 observer=equal cursor=12 consumed=1 hunger=6800+17\n'
        f'blocked width={width} condition=115 barrier=119 repeat=same retry=120 custody=1 hunger=8000+17\n'
        f'branches width={width} original=5:80:400 child=8:81:400 crossed=rejected left=taken right=door\n'
        f'late width={width} through=123 expired=121 returned=130 cursor=13 custody=1\n'
        for width in WIDTHS
    ).encode()
