"""CAL-02. Screen both budgets once, seal three months and isolate initial food."""
TASK = 'CAL-02'
EXAMPLE = 'check_calibration'
WIDTHS = (64, 128, 256)


def calls():
    assessment = (14,) * 4
    formation = (14,) * 3 + (4,) * 6
    reserve = (14, 4, 4) * 3 + (14,)
    lessons = (14, 14, 4, 4, 14) + (14,) * 10
    conversation = (14,) * 4
    opening = formation + reserve + lessons + conversation
    # Food and selection, then repair and inspection or two idle capacity readings.
    ordinary = reserve + (14,) * 5 + conversation
    month = opening + ordinary * 29
    for width in WIDTHS:
        for job in assessment + month * 3 + opening:
            yield job, 1, width


def reference():
    lines = []
    for w in WIDTHS:
        lines.append(f'budget width={w} cash=43200,1000000 attempts=2 payroll=720,16666 full=stock,stock '
                     'accepted=1000000 full_meals=exhausted')
        for seed in (98631, 98639, 98641):
            lines.append(f'calibration width={w} seed={seed} days=30 shifts=90 balances=30 '
                         'first=payment validation=passed')
        lines.append(f'contrast width={w} seed=98641 day=1 missing=40 home=25')
    return ('\n'.join(lines) + '\n').encode()
