"""OFC-02. One formation, one class, five appointments and a journal read."""
TASK = 'OFC-02'
EXAMPLE = 'check_repair'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14,) * 3 + (4,) * 6
    reserve = (14, 4, 4) * 3 + (14,)
    close = (14, 14)  # Close households, then screen the repair counter.
    school = reserve + close + (4, 4, 14) + (14,) * 10
    light = reserve + close + (14,)
    controls = reserve + close + (close + (14, 14)) * 3
    later = reserve + close + (14,)
    for width in WIDTHS:
        for job in setup + school + light + controls + later:
            yield job, 1, width
        yield 14, 2, width
        yield 14, 2, width
        for job in later + reserve + close + (14, 14):
            yield job, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'use width={w} requests=1,2 seconds=300,600 net=6,14 alternative=declined\n'
        f'rivals width={w} price=10,7 wait=600,300 hidden=unchanged split=1,1\n'
        f'practice width={w} labels=2,0 next=equal days=4 deliveries=0,2,1,2\n'
        for w in WIDTHS
    ).encode()
