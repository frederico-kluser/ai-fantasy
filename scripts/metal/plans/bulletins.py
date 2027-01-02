"""VIV-05. One real day, four controls and two replays from the same cut."""
TASK = 'VIV-05'
EXAMPLE = 'check_bulletins'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14,) * 3 + (4,) * 6
    day = (14, 4, 4) * 3 + (14, 14)
    news = (14,) * (1 + 4 + 2 * 3)
    for width in WIDTHS:
        for job in setup + day + news:
            yield job, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'report width={w} people=100 heard=6 fragments=6 nearby=1 silent=3\n'
        f'correction width={w} origins=1 corrected=2 retained=4 offer=5,1,5\n'
        f'queries width={w} replay=equal reads=300\n'
        for w in WIDTHS
    ).encode()
