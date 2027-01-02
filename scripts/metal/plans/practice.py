"""OFC-01. Clock, private demonstrations and one serial repair station."""
TASK = 'OFC-01'
EXAMPLE = 'check_practice'
WIDTHS = (64, 128, 256)


def calls():
    # Refuse site zero, assess, populate, issue profiles. Start the book, enroll two.
    setup = (14,) * 4 + (4, 14, 14)
    observation = (4, 14, 14)  # Clock, biography, receive.
    lesson = (14, 14)  # Current recall, then authorization.
    no_tool = (14,) + lesson + (14, 14)
    mistake = (14,) + observation + lesson + no_tool + lesson + (14,) * 4
    correction = observation + lesson + (14,)
    requirements = (14,) * (1 + 2 + 2 + 1 + 2 + 2 + 1)
    delivery = (14, 14)
    pauses = (14,) * (3 + 5 + 1 + 1)
    authority = observation + lesson + (4, 14) + (14,) + lesson
    steps = setup + mistake + correction + requirements + delivery + pauses + authority
    for width in WIDTHS:
        for job in steps:
            yield job, 1, width
        yield 14, 10, width


def reference():
    return ''.join(
        f'practice width={w} dex=2000,2600,3140 seconds=0,20,40 inputs=48,47,46 first=wrong\n'
        f'repair width={w} first=denied delivery=1 seconds=340 inputs=45 duplicate=refused\n'
        f'pause width={w} short=3116 long=2420 precision_loss=18,540 resumed=2978 reads=equal\n'
        f'recall width={w} foreign=denied indirect=denied forgotten=denied bad_rows=5\n'
        f'limits width={w} episodes=65,68 overflow=denied history=checked\n'
        for w in WIDTHS
    ).encode()
