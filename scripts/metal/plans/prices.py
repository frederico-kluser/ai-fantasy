"""FUT-09. Private estimates, authorized terms and actual pickup payments."""
TASK = 'FUT-09'
EXAMPLE = 'check_prices'
WIDTHS = (64, 128, 256)


def calls():
    # Mind, route, goal, agenda and permit, then open, reserve and pay.
    settlement = (14, 4, 14, 14, 14, 14, 14, 14)
    compare = 2 + 2 + 4 + 6  # two origins, two bids, information, sensitivity
    history = 4 + 2  # visits and attempts, then two fixed-price bids
    learn = 5 + 6 + 5 + 1  # receipts, journal replay, retention, next bid
    limits = 7 + 6
    meal = settlement + (14,) * 4  # learn, agenda, collect and consume
    jobs = (14,) * (compare + history) + settlement + (14,) * (learn + limits)
    # Fixed policy serves both buyers. The second adaptive trial keeps the opening lot.
    jobs += meal * 3 + (14,)
    for width in WIDTHS:
        for job in jobs:
            yield job, 1, width


def reference():
    return ''.join(
        f'private width={width} bids=7/1 unknown=true notice=500\n'
        f'learn width={width} advertised=5 failed=300 paid=4 estimate=625 confidence=9000\n'
        f'control width={width} fixed=[0, 0, 2, 36, 2] adaptive=[1, 6, 1, 36, 2]\n'
        for width in WIDTHS
    ).encode()
