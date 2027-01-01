"""FUT-07. One MAP-02 trip per option, including unreachable destinations."""
TASK = 'FUT-07'
EXAMPLE = 'check_goals'
WIDTHS = (64, 128, 256)


def rank(count):
    return (4,) * count + (14,)


def calls():
    mind = (14,)
    step = (14, 14)  # agenda grant followed by world revalidation
    stores = mind + rank(2) * 4 + mind + rank(1) + rank(3)
    door = rank(2) + (14,) * 4 + mind + rank(2) + step + (14,) * 6
    path = rank(1) + step + mind + rank(2)
    funds = rank(1) + (step + mind + rank(1)) * 2
    network = rank(1) * 3
    limits = rank(2) + rank(0) + rank(1)
    for width in WIDTHS:
        for job in stores + door + path + funds + network + limits:
            yield job, 1, width


def reference():
    return ''.join(
        f'stores width={width} closes=700/1000 shop=12/11 finish=520/1000 utility=5780/5900 path=3,5 repeat=equal\n'
        f'door width={width} spent=300 hunger=8000+17 site=3 next=11 authorized=1180 funds=10 paused=equal\n'
        f'network width={width} outward=720 return=missing wake=2000 last_site=4 local_end=850 balance=0/2\n'
        for width in WIDTHS
    ).encode()
