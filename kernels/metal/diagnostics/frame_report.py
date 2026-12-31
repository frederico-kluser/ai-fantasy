"""Strict chronology and frozen wire bytes for the isolated frame diagnostics."""
from functools import lru_cache
import re

from collect import REPO, REJECTION, WIDTHS
from trace_hcvm import BANNER

GIB = 1 << 30
# Independently freeze the summary counts, including repeated writes to selectors.
HCPR = """
16:4 16:4 23:13 16:17 20:5 27:13 20:15 16:17 20:5 20:5 21:15 16:17 20:5 20:5 27:15 16:17
20:5 20:5 25:15 16:17 20:5 20:5 19:3 28:15 16:17 20:5 20:5 19:15 16:17 20:5 20:5 28:3
28:15 16:17 20:5 27:13 20:5 28:3 28:8 13:2 23:13 16:4 18:17 18:2 20:5 20:5 28:3 28:8
23:13 26:13 26:13 27:13 20:2 14:4 21:2 26:13 14:2 14:4 19:17 18:2 18:2 18:4 20:15 23:13
""".split()


@lru_cache(None)
def reference(width, case):
    probe = "06" if case else "05"
    path = REPO / f"docs/evaluation/2026-12-31-vrm-{probe}-gpu.txt"
    lines = path.read_text().splitlines()
    prefix = (f"Metal capacity frames width={width} case={case} hex=" if case
              else f"Metal publication frames width={width} hex=")
    k = next(i for i, line in enumerate(lines) if line.startswith(prefix))
    return (lines[k-1:k], lines[k]) if case else (lines[k-66:k-1], lines[k])


def demand(ok):
    if not ok:
        raise ValueError("unexpected measurement")


class Record:
    def __init__(self, width, case, log):
        self.lines = iter(log.splitlines())
        self.width = width
        self.case = case
        self.prefix = f"width={width} case={case}"
        self.previous = 0

    def take(self, text):
        demand(next(self.lines) == text)

    def numbers(self, regex):
        match = re.fullmatch(regex.replace("@", "([0-9]+)"), next(self.lines))
        demand(match)
        return tuple(map(int, match.groups()))

    def grant(self, stage):
        rss, free, us = self.numbers(f"Metal supervisor grant={stage} rss=@ available=@ elapsed_us=@")
        demand(0 < rss <= 4 * GIB and free > 10 * GIB and self.previous <= us < 10_000_000)
        self.previous = us

    def begin(self):
        self.take(f"Metal shader_validation=enabled entry=hc_memory_v1 width={self.width}")
        values = self.numbers("Metal context=@ baseline=@ recommended=@ max=@ pipeline=@ queue=@")
        ctx, self.base, self.limit, maximum, pipe, queue = values
        demand(all(0 < v <= GIB // 2 for v in (ctx, self.base, pipe, queue)))
        demand(maximum >= 16384 and self.limit >= self.base + 2 * GIB)

    def hcpr_sample(self, event):
        live, now, margin = self.numbers(
            f"Metal hcpr sample={event} width={self.width} live=@ current=@ margin=@ allocations=1")
        self.charge(live, now, margin, now - self.base)

    def charge(self, live, now, margin, delta):
        if self.case == 5:
            demand(live == delta == 0)
        else:
            demand(3760 <= live <= 16384 and 0 <= delta <= 16384)
        demand(now == self.base + delta and now <= 5 * GIB)
        demand(margin == self.limit - now and margin >= 2 * GIB)

    def hcq6_sample(self, phase):
        allocations = int(self.case != 5)
        values = self.numbers(f"Metal hcq6 phase={phase} {self.prefix} live=@ current=@ delta=@ "
                              f"margin=@ allocations={allocations} price={16384 * allocations}")
        live, now, delta, margin = values
        self.charge(live, now, margin, delta)

    def release(self, probe, fields, allocations):
        self.take(f"Metal {probe} after={self.base} {fields} "
                  f"margin={self.limit-self.base} allocations={allocations}")

    def frame(self, step, counts, signal):
        reads, writes = counts.split(':')
        words = 128 if self.case else 64
        self.take(f"Metal access words={words} width={self.width} step={step} "
                  f"reads={reads} writes={writes} signal={signal}")

    def capacity(self, signal):
        self.grant(2)
        self.hcq6_sample('reserve')
        if self.case not in (5, 6, 7):
            self.grant(15)
            self.frame(1, '20:8', 0)
            self.hcq6_sample('count')
        if self.case in (1, 2, 4):
            self.grant(16)
            self.frame(2, {1: '128:64', 2: '128:65', 4: '128:66'}[self.case], signal)
            self.hcq6_sample('emit')
        else:
            self.hcq6_sample('refused')
        self.release('hcq6', self.prefix, int(self.case != 5))
        self.grant(5)
        self.take(f"Metal device=Apple M1 job=6 case={self.case} width={self.width}")
        lines, wire = reference(self.width, self.case)
        self.take(lines[0])
        self.take(wire)

    def publication(self, signal):
        width = self.width
        self.take(f"Metal HCPR device=Apple M1 width={width} held=false")
        self.hcpr_sample(0)
        for event, counts in enumerate(HCPR, 1):
            self.frame(event, counts, signal if event == 64 else 0)
            self.hcpr_sample(event)
        self.release("hcpr", f"width={width}", 1)
        self.take(f"Metal device=Apple M1 job=5 rows=1 width={width}")
        grant, ack, gap, end = self.numbers(
            f"Metal pressure width={width} case=0 reason=- sent=64 confirmed=64 pending=0 "
            "root=2 revision=3 denied=0 grant_us=@ ack_us=@ max_us=@ stop_us=- exit_us=@ killed=false")
        demand(0 <= grant <= ack <= end < 10_000_000 and gap <= 100_000)
        events, wire = reference(width, 0)
        for line in events:
            self.take(line)
        samples, rss, free, first, last, peak = self.numbers(
            f"Metal hcpr supervisor width={width} case=0 held=false samples=@ rss_peak=@ "
            f"available_min=@ first_us=@ last_us=@ max_gap_us=@ exit_us={end}")
        demand(samples >= 67 and 0 < rss <= 4 * GIB and free > 10 * GIB)
        demand(first <= last <= end and peak <= 250_000)
        self.take(wire)


def validate(width, case, fault, status, log):
    demand(width in WIDTHS and case in range(11) and fault in range(6))
    demand(not fault or case in (0, 4))
    demand(status == int(fault != 0) and log.endswith('\n'))
    lines = log.splitlines()
    # The worker's Metal banner may precede or follow grant 1.
    banner = int(case != 0 and lines[0].startswith("Metal supervisor grant=1 "))
    demand(re.fullmatch(BANNER, lines.pop(banner)))
    record = Record(width, case, '\n'.join(lines))
    if case:
        record.grant(1)
    record.begin()
    if case:
        record.capacity(fault)
    else:
        record.publication(fault)
    record.take(f"Metal access receipt={fault}")
    if fault:
        record.take(REJECTION)
    demand(next(record.lines, None) is None)


def valid(width, case, fault, status, log):
    try:
        validate(width, case, fault, status, log)
        return True
    except (ValueError, IndexError, StopIteration):
        return False
