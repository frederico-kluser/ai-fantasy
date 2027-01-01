"""FUT-10. Appraisal, competing proposals, acoustics and scene continuation."""
TASK = 'FUT-10'
EXAMPLE = 'check_turns'
WIDTHS = (64, 128, 256)


def calls():
    spoken = 3  # proposal, audience, confirmation
    quiet = 2  # no acoustic projection
    question = 1 + 1 + 1 + spoken  # appraisal, opening, crossed owner
    distance = 3 * (1 + spoken)
    unheard = 2 * (1 + spoken) + quiet
    interrupt = 1 + 2 * spoken + 1 + 4 * spoken  # includes one valid restore
    alternatives = 1 + 6 * spoken + 2 * quiet
    unconfirmed = spoken + 2 * quiet
    crowded = 1 + spoken
    limits = 1 + 1 + 2 + 2  # overflow, opening, two bad bids, incomplete cast
    for width in WIDTHS:
        for group in (question, distance, unheard, interrupt, alternatives,
                      unconfirmed, crowded, limits):
            for _ in range(group):
                yield 14, 1, width


def reference():
    return ''.join(
        f'question width={width} speaker=17 target=0 mentioned=99 fact=76 at=448 tone=Aggressive outbid=99\n'
        f'distance width={width} near=direct middle=fragment far=absent private=90 draw=1933661086\n'
        f'resume width={width} interrupt=99 next=454 version=2 amount=70 accepted=social replay=equal\n'
        for width in WIDTHS
    ).encode()
