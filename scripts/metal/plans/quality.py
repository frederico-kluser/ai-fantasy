"""OFC-03. Change training, material and information on separate branches."""
TASK = 'OFC-03'
EXAMPLE = 'check_quality'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14,) * 3 + (4,) * 6
    reserve = (14, 4, 4) * 3 + (14,)
    school = (14, 14, 4, 4, 14) + (14,) * 10
    delivery = (14,) * 5
    day = reserve + delivery
    # Two classes, one first repair per branch and an alternative material.
    opening = setup + reserve + school * 2 + day + delivery + day
    # Follow both controls through failure and rework on days three and four.
    wear = day * 4
    # One common cut, then three slots with or without the first utterance.
    speech = (14,) * 7
    # Normal, limited budget, long wait, refusal. Then the uninformed branch.
    choice = reserve + delivery * 3 + (14,) * 3 + (14,) * 4 + day
    # The other customer now speaks. The first customer returns for rework.
    return_visit = (14,) * 4 + day
    for width in WIDTHS:
        for job in opening + wear + speech + choice + return_visit:
            yield job, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'choice width={w} informed=trust silent=price capped=budget delayed=wait empty=refused\n'
        f'quality width={w} training=isolated material=isolated histories=3 rework=paid seconds=300\n'
        f'news width={w} source=one correction=linked unrelated=unchanged directions=2 unserved=no_fact\n'
        for w in WIDTHS
    ).encode()
