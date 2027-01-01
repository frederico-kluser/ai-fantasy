"""FUT-06. Appraisals and an actual encounter with four residents."""
TASK = 'FUT-06'
EXAMPLE = 'check_appraisal'
WIDTHS = (64, 128, 256)


def calls():
    opening = (4, 4, 14) + (14,) * 3  # clock, biography, three private copies
    reactions = (14,) * 4
    plans = (4,) * 12 + (4,)  # three calls per resident and one spoken turn
    cues = (14,) * 4  # stale turn rejected before submission
    recovery = (14,) * (2 + 6)  # includes successful HCA1 replay
    practice = (14,) * (1 + 7 + 5)  # includes seven device refusals
    for width in WIDTHS:
        for job in opening + reactions:
            yield job, 1, width
        yield 4, 1, width  # occupancy
        yield 4, 4, width  # four residents in one dispatch
        for job in plans + cues + recovery + practice:
            yield job, 1, width


def reference():
    return ''.join(
        f'readings width={width} act=Refuse strength=4800 guilt=5000 anger=3600 fear=3600 source=hidden\n'
        f'cues width={width} direct=Tense below=Calm fragment=none absent=none stale=denied\n'
        f'recovery width={width} initial=8000 segment=7419 half=4500 base=1000 restored=equal corrupt=rejected\n'
        f'practice width={width} qualified=29/30 same_day=0 elapsed_86399=0 elapsed_86400=500 repeated=rejected\n'
        for width in WIDTHS
    ).encode()
