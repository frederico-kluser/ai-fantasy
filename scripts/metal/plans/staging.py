"""FUT-15. Confirmed turns and a closed, offline presentation consumer."""
TASK = 'FUT-15'
EXAMPLE = 'check_staging'
WIDTHS = (64, 128, 256)


def calls():
    spoken = 3  # Turns proposal, Listeners, Turns confirmation
    baseline = 1 + 2 * spoken
    continuity = baseline + 3 * (baseline + 2)
    address = 1 + spoken + 1 + 2  # original and two crossed recipients
    branches = 2 * (1 + spoken + 1)
    terms = 4
    invalid = 3 + 2 + 1
    witnesses = 5 + 2
    cache = 3 + 2 + 2
    languages = 2 + 3 + 1
    silence = 1 + 2 + 1  # no acoustic projection
    for width in WIDTHS:
        for group in (continuity, address, branches, terms, invalid,
                      witnesses, cache, languages, silence):
            for _ in range(group):
                yield 14, 1, width


def reference():
    return ''.join(
        f'continuity width={width} choices=2 failure=ready next=Accept amount=90 state=equal\n'
        f'envelope width={width} subject=checked target=checked amount=checked due=checked context=checked invalid=ready\n'
        f'privacy width={width} near=tone middle=murmur far=none scopes=3 retry=same late=ready\n'
        for width in WIDTHS
    ).encode()
