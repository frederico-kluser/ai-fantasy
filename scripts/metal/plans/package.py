"""EXE-02. One formation and seven independent three-day histories."""
TASK = 'EXE-02'
EXAMPLE = 'check_package'
WIDTHS = (64, 128, 256)


def calls():
    formation = (14,) * 3 + (4,) * 6
    reserve = (14, 4, 4) * 3 + (14,)
    # Catalog and position, then the first journey, appointment and meetings.
    pause = (14,) * 2 + reserve + (14,) * 3
    paid = (14, 14, 4, 4) + (14,) * 17
    day = reserve + (14,) * 9
    history = pause + paid + day * 2
    # Internal control and intervention, A and B for both, B after a committed effect.
    for width in WIDTHS:
        for job in formation + history * 7:
            yield job, 1, width


def reference():
    return ''.join(
        f'package width={w} seed=98711 days=3 installations=2 histories=7 payments=1 '
        'arrival=confirmed blocked=retry replay=exact\n' for w in WIDTHS
    ).encode()
