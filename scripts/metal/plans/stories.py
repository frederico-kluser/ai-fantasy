"""FUT-14. Indexed histories, financed sale, reports and hearing-bound replies."""

TASK = 'FUT-14'
EXAMPLE = 'check_stories'
WIDTHS = (64, 128, 256)


def calls():
    job = (4, 14)
    biography = (4, 4, 14, 4, 14)
    sale = (14, 14, 4) + (14,) * 19
    report = 2 + 3 + 4 + 1  # original projection, observation, capture, binding
    first = 2 + report + 3
    answer = 4 + 3 + 3  # request, credited evidence at cut, answer
    second = report + 4
    queries = 2 * (5 + 8 + 4 + 9) + 2  # two rejected index queries
    later = 4 + 4 + 3  # two changes by the end of the week
    history = job + biography * 2 + sale
    private = (14,) * (first + answer + second + queries + later)
    for width in WIDTHS:
        for entry in history + private:
            yield entry, 1, width


def reference():
    return ''.join(
        f'cause width={width} heard=310 reply=322 delta=-1200 cited=1 uncited=0\n'
        f'privacy width={width} employment=8 authorized=4 buyer=2 stranger=0 private=equal\n'
        f'contest width={width} first=310 second=330 versions=2 truth=unresolved\n'
        f'debt width={width} delivered=5 partial=3 paid=0 deadline=300 overdue=301\n'
        for width in WIDTHS
    ).encode()
