"""VIV-02. Two HCL1 generations and their common prefix, with a supervised child."""
TASK = 'VIV-02'
EXAMPLE = 'check_biography_life'
WIDTHS = (64, 128, 256)


def change(entries):
    # One clock advance, one biography confirmation, then the private actions.
    return (4, 14) + (14,) * entries


def calls():
    before = (4,) + change(16) * 3 + change(15) + change(1) + (14,)
    after = change(1) + change(3) + change(1)
    queries = (14,) * (4 + 2 + 4 + 1)
    repeated = (14,) + (14, 14) * 10
    # Fork once, restore five cuts and 64 private inputs, then compare prefix and site.
    fork = (14,) * (1 + 5 + 64 + 3) + change(1) + (14,) * 3
    refused = (4,) + change(1)
    # Replay the nine clock records, confirm HCB1, restore eight cuts and 69 inputs.
    child = (4,) * 9 + (14,) * (1 + 8 + 69) + change(1) + (14,)
    # The same child reopens branch two (seven clocks, six cuts and 65 inputs)
    # and confirms the common prefix and the two sites in five queries.
    other = (4,) * 7 + (14,) * (1 + 6 + 65 + 5)
    resumed = change(1)
    for width in WIDTHS:
        for job in before + after + queries + repeated + fork + refused + child + other + resumed:
            yield job, 1, width


def reference():
    return ''.join(
        f'history width={w} facts=68 receipts=68 episodes=68 pages=63+5,64+4 edge=64>65\n'
        f'recall width={w} episode=64 audit=74 source=hidden reads=10 next=equal\n'
        f'fork width={w} prefix=64 sites=42,77 excess=refused recovery=equal child=true reopened=2\n'
        for w in WIDTHS
    ).encode()
