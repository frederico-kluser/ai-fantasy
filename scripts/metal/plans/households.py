"""VIV-04. One formation, two months and extra branches of the fifteenth day."""
TASK = 'VIV-04'
EXAMPLE = 'check_households'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14,) * 3 + (4,) * 6
    day = (14, 4, 4) * 3 + (14, 14)
    # Replay the blocked ticket, dispute before payment, then collect on day 16.
    branch = (14,) * 3 + day
    for width in WIDTHS:
        for job in setup + day * 15 + branch + day * 45:
            yield job, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'market width={w} days=30 homes=25 people=100 shifts=90 produced=1440 remaining=2656\n'
        f'compare width={w} periods=750 bids=different scarcity=observed installments=partial\n'
        f'pickup width={w} day=15 blocked=held disputed=released retry=free balances=equal\n'
        for w in WIDTHS
    ).encode()
