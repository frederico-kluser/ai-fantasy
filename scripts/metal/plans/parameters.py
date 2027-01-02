"""CAL-01. The authorization and parameter programs each use one HCS1 row."""
TASK = 'CAL-01'
EXAMPLE = 'check_parameters'
WIDTHS = (64, 128, 256)


def calls():
    # Each assessment checks the fixed profile and the selected workshop.
    catalog_and_designs = 1 + 5 + 7
    need_previews = 3 + 3 + 2 + 4
    # Six design/populate/profile sequences. A short map stops after populate.
    formation = 6 * 3 + 2
    for width in WIDTHS:
        for _ in range(catalog_and_designs + need_previews + formation):
            yield 14, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'parameters width={w} equivalent=true cycles=24,24,48,3 rejected=7 zero_site=refused\n'
        f'needs width={w} wait=59 meal=60 repair=300 unchanged=3 hunger=300 wear=0\n'
        f'village width={w} people=100 fixed=2 plot=38 tools=20 openings=4 hires=0 shortage=40 replay=equal\n'
        for w in WIDTHS
    ).encode()
