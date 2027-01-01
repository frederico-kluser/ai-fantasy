"""UNI-02. One service and a return with or without a visible counter."""
TASK = 'UNI-02'
EXAMPLE = 'check_services'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14, 14)  # Open a lot and advance it to departure.
    schedule = (4, 4, 14)  # Directed paths, then the timed service.
    arrival = (14, 14)  # Arrival and appraisal.
    permit = (4, 14, 14, 14)  # Local quote, rank, grant, execute.
    purchase = (14,) * 6  # Reserve, pay, grant, take, return, close lot.
    visit = schedule + arrival + permit + purchase
    # A duplicate stops before dispatch. Disconnection fails on the return path.
    errors = schedule + (4, 4) + schedule * 2
    for width in WIDTHS:
        for job in setup + visit * 6 + errors + setup + visit:
            yield job, 1, width
        yield 14, 5, width


def reference():
    return ''.join(
        f'service width={width} market=34 workshop=36 reverse=required access=checked\n'
        f'closure width={width} wait=6 return=38 cost=2 inventory=1 duplicate=refused\n'
        f'paid width={width} stopped=27 wait=4 back=38 receipts=equal\n'
        f'visibility width={width} same=3 crossings=home meetings=equal bad_rows=3\n'
        for width in WIDTHS
    ).encode()
