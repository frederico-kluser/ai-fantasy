"""POR-01 offline checks with synthetic traces, never a physical qualification.

T1. Accept all four report forms and the numbered publication format.
T2. Reject additional diagnostics, missing coverage and unsafe inventories.
T3. Bind each series to the reviewed revision, executables, output and telemetry.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import clock_profiles as clock
import clock_profiles_test as fixtures
import clock_sanitizer as sanitizer


IDS = "1"*40 + "\n" + "2"*40 + "\n"
CLEAN = "========= ERROR SUMMARY: 0 errors\n"
RACE = "========= RACECHECK SUMMARY: 0 hazards displayed (0 errors, 0 warnings)\n"
MEMORY = (
    '========= Program hit CUDA_ERROR_NOT_FOUND (error 500) due to "named symbol not found" '
    'on CUDA API call to cuModuleGetFunction.\n========= \n'
    '========= LEAK SUMMARY: 0 bytes leaked in 0 allocations\n========= ERROR SUMMARY: 1 error\n'
)
TOOLS = ("NVIDIA (R) Compute Sanitizer\nCopyright (c) 2020-2026 NVIDIA Corporation\n"
         "Version 2026.2.0.0 (build 123) (public-release)\n" + "b"*64 + "\n" + "a"*64 + "\n")


def report(pid, summary):
    return (f"========= COMPUTE-SANITIZER\n========= Process ID:             {pid}\n"
            "========= Created:                2026-Dec-01 15:00:00\n"
            "========= System OS:              Linux (Test)\n"
            "========= OS build:               #1 SMP\n"
            "========= System CPU:             Example CPU\n"
            "========= CPU architecture:       x64\n"
            "========= Computer Name:          HOST\n"
            "========= Target application:     RELEASE/hc-guard --idle-child\n"
            "========= CUDA version:           13.3\n"
            "========= Display Driver version: 590.48.01\n========= \n" + summary)


def synthetic_series(geometry):
    data = fixtures.bundle()
    prefix = data["plain.err"].split(b" grid=1 block=64 rows=1 ")[0]
    data["plain.err"] = b"".join(
        prefix + (f" grid={(n+w-1)//w} block={w} rows={n} bytes={2048*n} "
                  "gpu_ns=7500 wall_us=12 live=0\n").encode()
        for _, n, w in clock.jobs(geometry)
    )
    data.update(ids=IDS.encode(), elapsed=b"total_us=40000\n")
    return data


class Offline(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.m1, self.rtx = self.root/"m1", self.root/"rtx"
        (self.m1/"clock").mkdir(parents=True)
        self.rtx.mkdir()
        geometry = fixtures.archived("clock/plain.err")
        data = synthetic_series(geometry)
        (self.m1/"clock/plain.err").write_bytes(geometry)
        (self.m1/"clock/plain.out").write_bytes(data["plain.out"])
        (self.m1/"ids").write_text("0"*40+"\n"+IDS)
        for name, contents in data.items():
            (self.rtx/name).write_bytes(contents)
        (self.rtx/"SHA256SUMS").write_bytes(fixtures.manifest(data))
        (self.root/"ids").write_text(IDS)
        (self.root/"status").write_text("0\n")
        (self.root/"tools").write_text(TOOLS)
        (self.root/"tool").write_text("initcheck\n")
        (self.root/"clock.out").write_bytes(data["plain.out"])
        (self.root/"clock.err").write_bytes(data["plain.err"])
        self.first = self.root/"child-ABCD0001"

    def series(self, summary=CLEAN):
        if summary == MEMORY:
            (self.root/"tool").write_text("memcheck\n")
        names = [f"child-ABCD{i:04d}" for i in range(1, 70)]
        (self.root/"order").write_text("\n".join(names)+"\n")
        for i, name in enumerate(names, 1):
            (self.root/name).write_text(report(i, summary))

    def check(self, tool="initcheck"):
        with patch("subprocess.check_output", side_effect=[IDS, b""]):
            return sanitizer.verify(tool, self.root, self.m1, self.rtx)

    def rejects(self, tool="initcheck"):
        with self.assertRaises(ValueError):
            self.check(tool)

    def test_given_complete_runs_when_reading_then_check_all_four_tools(self):
        for tool, summary in (("memcheck", MEMORY), ("racecheck", RACE),
                              ("initcheck", CLEAN), ("synccheck", CLEAN)):
            with self.subTest(tool=tool):
                (self.root/"tool").write_text(tool+"\n")
                self.series(summary)
                self.assertEqual(self.check(tool)["dispatches"], 69)

    def test_given_numbered_reports_when_reading_publication_then_accept(self):
        for i in range(1, 70):
            (self.root/f"child-{i:02d}").write_text(report("PID", CLEAN))
        self.assertEqual(self.check()["wall_max_us"], 12)

    def test_given_error_alongside_good_summary_when_reading_then_reject(self):
        self.series(MEMORY)
        for extra in ("========= Invalid read\n", MEMORY, CLEAN, "========= Target application returned an error\n"):
            with self.subTest(extra=extra):
                self.first.write_text(report(1, extra + MEMORY))
                self.rejects("memcheck")

    def test_given_modified_control_when_reading_memcheck_then_reject(self):
        self.series(MEMORY)
        for old, new in (("500", "700"), ("cuModuleGetFunction", "cuLaunchKernel"),
                         ("0 bytes", "8 bytes"), ("1 error", "2 errors"), ("--idle-child", "simulate")):
            with self.subTest(new=new):
                self.first.write_text(report(1, MEMORY).replace(old, new))
                self.rejects("memcheck")

    def test_given_unreported_warning_when_reading_racecheck_then_reject(self):
        self.series(RACE)
        self.first.write_text(report(1, RACE.replace("0 warnings", "1 warning")))
        self.rejects("racecheck")

    def test_given_unknown_detector_when_reading_clean_run_then_reject(self):
        self.series()
        self.rejects("other")

    def test_given_unsafe_or_duplicate_entry_when_reading_then_reject(self):
        self.series()
        order = self.root/"order"
        data = order.read_text()
        for name in ("../child-ABCD0001", "child-ABCD0002", "child-01/../child-ABCD0001"):
            with self.subTest(name=name):
                order.write_text(data.replace(self.first.name, name))
                self.rejects()

    def test_given_extra_report_when_reading_then_reject(self):
        self.series()
        (self.root/"child-extra").write_text(CLEAN)
        self.rejects()

    def test_given_symlink_when_reading_then_reject(self):
        self.series()
        self.first.rename(self.root/"outside")
        self.first.symlink_to(self.root/"outside")
        self.rejects()

    def test_given_duplicated_process_when_names_differ_then_reject(self):
        self.series()
        self.first.write_text(report(2, CLEAN))
        self.rejects()

    def test_given_no_detector_marker_when_summaries_match_then_reject(self):
        self.series()
        (self.root/"tool").rename(self.root/"missing")
        self.rejects()

    def test_given_wrong_detector_marker_when_summaries_match_then_reject(self):
        self.series()
        (self.root/"tool").write_text("synccheck\n")
        self.rejects()

    def test_given_wrong_runtime_or_target_when_reading_then_reject(self):
        self.series()
        for old, new in (("590.48.01", "591.48.01"), ("13.3", "13.4"),
                         ("hc-guard", "other"), ("Example CPU", "hc-guard --idle-child")):
            with self.subTest(new=new):
                self.first.write_text(report(1, CLEAN).replace(old, new))
                self.rejects()

    def test_given_another_identity_or_incomplete_run_when_reading_then_reject(self):
        self.series()
        for name, data in (("ids", IDS[::-1]), ("tools", TOOLS.replace("a"*64, "c"*64)),
                           ("clock.out", "wrong"), ("status", "1\n"), ("rtx/SHA256SUMS", ""),
                           ("m1/clock/plain.err", ""), ("order", "child-ABCD0001\n")):
            with self.subTest(name=name):
                file = self.root/name
                original = file.read_bytes()
                file.write_text(data)
                self.rejects()
                file.write_bytes(original)

    def test_given_one_wrong_launch_when_reading_then_reject_whole_series(self):
        self.series()
        trace = self.root/"clock.err"
        original = trace.read_text()
        for old, new in (("module=", "module=f"), ("live=0", "live=1"), ("sm=36", "sm=37"),
                         ("wall_us=12", "wall_us=100001"), ("gpu_ns=7500", "gpu_ns=0"),
                         ("block=64 rows", "block=32 rows"), ("oom=false", "oom=true")):
            with self.subTest(new=new):
                trace.write_text(original.replace(old, new, 1))
                self.rejects()


if __name__ == "__main__":
    unittest.main()
