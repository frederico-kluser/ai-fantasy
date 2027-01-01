"""FUT-04. Each decision uses four directed trips and one serial clock."""
TASK = 'FUT-04'
EXAMPLE = 'check_routines'
WIDTHS = (64, 128, 256)


def calls():
    maps = (4,) * 5
    credit = (4,) * 6  # clock, resident, meal (three calls), sale
    register = (14, 14)  # invalid kin, then the two actual relatives
    visit = (4,) * 4 + (14, 4)
    shift = visit + (4,)  # includes settlement, even on refusal
    prefix = shift * 2 + (14,)  # missing input, successful shift, retroactive end
    branches = (14, 4) + visit + shift
    for width in WIDTHS:
        for job in maps + credit + register + prefix + visit * 3 + branches:
            yield job, 1, width


def reference():
    return ''.join(
        f'maps width={width} population=100 food=60 deficit=40 missing_beds=1 horizon=86400 generated=ready\n'
        f'pay width={width} worker=7 paid=240 made=1 inputs=3 missing=refused retroactive=refused cash=250/490 debt=300\n'
        f'visits width={width} event=3 search=77 work=42 lost_peer=2 at=367350 hunger=home late=search company=alone draws=equal\n'
        for width in WIDTHS
    ).encode()
