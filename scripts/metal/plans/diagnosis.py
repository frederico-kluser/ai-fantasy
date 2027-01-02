"""VIV-07. Three independent villages and one interval replay per village."""
TASK = 'VIV-07'
EXAMPLE = 'check_diagnosis'
WIDTHS = (64, 128, 256)
SEEDS = (7001, 7003, 7013)


def calls():
    setup = (14,) * 3 + (4,) * 6
    day = (14, 4, 4) * 3 + (14, 14)
    for width in WIDTHS:
        for _ in SEEDS:
            for job in setup + day * 31:
                yield job, 1, width


def reference():
    return ''.join(
        f'diagnosis width={w} seed={s} days=30 accounts=equal first=16 payment=+1 recovered=equal\n'
        for w in WIDTHS for s in SEEDS
    ).encode()
