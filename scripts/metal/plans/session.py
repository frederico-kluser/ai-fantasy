"""UNI-03. Reconnect the local consumer to confirmed walks and counter visits."""
TASK = 'UNI-03'
EXAMPLE = 'check_session'
WIDTHS = (64, 128, 256)


def calls():
    page = (14,)
    permit = (14, 4, 14, 14, 14)  # appraisal, quote, goal, agenda and grant
    paid = permit * 2 + page * 3  # obligations prepared by FUT-13
    issue = (4, 14, 14)  # route, delegation, agenda
    opened = page + issue + page  # catalog, issue, departure notice
    cut = page * 3  # delegation, agenda, expirations
    collect = page * 4  # walk, agenda, physical verdict, posting
    close = page * 2  # terminal notice, updated catalog
    # Direct issue, observed issue, two focus commands, two comparable walks.
    automatic = issue + opened + page * 2 + cut + collect + close + cut + collect
    witness = opened + page + collect + close + page * 2
    # New branch, two crossed replies, barrier, block, replay, conflict, child, review.
    blocked = collect + (14, 4, 14)
    delegated = opened + page * 3 + cut + blocked + close + page * 2 + collect + close + page * 4
    visit = (4, 4, 14, 14, 14, 4) + page * 9  # full UNI-02 visit
    service = page + visit + page * 4  # request, trip, three projections and catalog
    market = page * 5 + service + page + service  # stock, catalogs, unknown, replay
    for width in WIDTHS:
        for job in paid + automatic + witness + delegated + market:
            yield job, 1, width
        yield 14, 5, width


def reference():
    return ''.join(
        f'walk width={w} departure=111 pause=112 arrival=119 focus=equal witness=filtered\n'
        f'resume width={w} obstruction=1 replay=same conflict=refused crossed=refused child=arrived\n'
        f'service width={w} hidden=confirmed unknown=refused exit=10 back=34 equal=1 bad_rows=3\n'
        for w in WIDTHS
    ).encode()
