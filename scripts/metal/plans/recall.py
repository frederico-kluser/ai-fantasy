"""FUT-05 reader and control, including the refused device calls."""
TASK = 'FUT-05'
EXAMPLE = 'check_recall'
WIDTHS = (64, 128, 256)


def calls():
    village = (4,) + (4, 14, 14) * 2
    ranking = (14,) * (4 + 3 + 1)
    readings = (14, 14) * 10
    next_action = (4, 14) * 2 + (14, 14)
    retelling = (14,) * 3 + (4, 14) + (14,) * 6
    for width in WIDTHS:
        for job in village * 2 + ranking + readings + next_action + retelling:
            yield job, 1, width


def reference():
    return ''.join(
        f'rank width={width} debt=7900 breakfast=2300 reversed=7300/2900 hidden_name=true\n'
        f'read width={width} inspections=10 pending=88 draws=equal memory=equal next=Refuse\n'
        f'retell width={width} source=hidden repetitions=2 duplicate=rejected hidden_cues=ignored\n'
        for width in WIDTHS
    ).encode()
