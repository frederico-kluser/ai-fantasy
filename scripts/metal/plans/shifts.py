"""VIV-03. A full census on each shift, with two directed legs for both home sites."""
TASK = 'VIV-03'
EXAMPLE = 'check_shifts'
WIDTHS = (64, 128, 256)


def calls():
    setup = (14,) * 3 + (4,) * 4  # parameters, populate, profiles, four routes
    paid = (14, 4, 4)  # screening, clock, production
    unpaid = (14, 4)
    control = setup + paid + unpaid + (14, 14)
    contracts = paid + unpaid + paid
    changed = paid * 2 + unpaid * 2 + (14,)
    permuted = setup + paid * 4
    unfunded = setup + unpaid
    for width in WIDTHS:
        for job in control + contracts + changed + permuted + unfunded:
            yield job, 1, width
        yield 14, 4, width


def reference():
    return ''.join(
        f'shifts width={w} people=100 applicants=46 hungry=8 cycles=1 paid=600 blocked=0\n'
        f'contracts width={w} rehired=1 failed=1 retained=1 earned=1200 debt=3\n'
        f'change width={w} permuted=equal call=90,600 trips=92 meetings=92 inputs=0 unfunded=0 next_day_hungry=100\n'
        for w in WIDTHS
    ).encode()
