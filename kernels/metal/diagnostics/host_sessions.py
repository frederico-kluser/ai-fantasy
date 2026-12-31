"""Verify the complete, uninstrumented metal-memory protocol after heap checks."""
import re

from collect import WIDTHS
from trace_bounds import GIB, GRAIN, MAXIMUM, PAGE, active, aligned, refusal


def require(ok):
    if not ok:
        raise ValueError("invalid HCVM session")


class Session:
    def __init__(self, lines, rows, width, reader):
        self.lines = iter(lines)
        self.reader = reader
        self.device = f"Metal device=Apple M1 job={8 + reader} rows={rows} width={width}"
        self.clock = 0
        facts = aligned(aligned(rows, 8) + 10 * rows, 8)
        self.sizes = [112, facts, 4 * rows, facts, 8 * rows] + [facts] * reader
        self.reserved = [aligned(value, GRAIN) for value in self.sizes]
        self.live = []
        page = aligned(facts, PAGE)
        self.host = [page, 0, 0, 0, 2 * (PAGE + (1 + reader) * page)]

    def fields(self, pattern):
        match = re.fullmatch(pattern.replace("@", "(0|[1-9][0-9]{0,19})"), next(self.lines))
        require(match)
        return tuple(map(int, match.groups()))

    def grant(self, stage):
        rss, available, now = self.fields(
            f"Metal supervisor grant={stage} rss=@ available=@ elapsed_us=@")
        require(0 < rss <= 4 * GIB and available > 10 * GIB)
        require(self.clock <= now < 10_000_000)
        self.clock = now

    def begin(self):
        self.grant(1)
        context, self.base, limit, maximum, pipe, queue = self.fields(
            "Metal context=@ baseline=@ recommended=@ max=@ pipeline=@ queue=@")
        self.ceiling = min(5 * GIB, limit - 2 * GIB)
        peak = sum(self.reserved)
        require(peak <= min(8 * GRAIN, maximum) and self.base + peak <= self.ceiling)
        require(all(0 < n <= GIB // 2 for n in (context, self.base, pipe, queue)))

    def buffer(self, stage, name):
        self.grant(stage)
        i = len(self.live)
        size, price = self.sizes[i], self.reserved[i]
        used, = self.fields(f"Metal buffer={name} requested={size} allocated=@ reserved={price}")
        require(size <= used <= price)
        self.live.append(used)

    def phase(self, index, name):
        self.grant(90 + index)
        price = active(self.reserved, index, self.reader)
        used = active(self.live, index, self.reader)
        staging = self.sizes[1] if index == 0 else 0
        delta, now = self.fields(
            f"Metal phase={name} price={price} live={used} delta=@ current=@ "
            f"host_price={self.host[index]} staging={staging}")
        require(max(delta, used) <= price and self.base + delta == now <= self.ceiling)

    def verify(self):
        self.begin()
        self.buffer(2, "root")
        self.buffer(3, "published")
        self.phase(0, "upload")
        self.buffer(4, "index")
        self.grant(6)
        self.phase(1, "index")
        self.buffer(7, "next")
        self.buffer(8, "scratch")
        if self.reader:
            self.buffer(9, "queue")
        self.grant(10)
        self.phase(2, "step")
        if self.reader:
            self.grant(11)
        self.phase(3, "publish")
        self.phase(4, "download")
        require(next(self.lines) == f"Metal released=1 launches={2 + self.reader} after={self.base}")
        self.grant(5)
        require(next(self.lines) == self.device and next(self.lines, None) is None)


def memory(lines, status, rows, width, reader):
    """Accept only a complete successful session or its exact preflight refusal."""
    if width not in WIDTHS or reader not in (False, True) or not 0 <= rows <= MAXIMUM[reader] + 1:
        return False
    if rows == 0 or rows > MAXIMUM[reader]:
        return status == 1 and lines == [refusal(rows, reader)]
    if status != 0:
        return False
    try:
        Session(lines, rows, width, reader).verify()
        return True
    except (StopIteration, TypeError, ValueError):
        return False
