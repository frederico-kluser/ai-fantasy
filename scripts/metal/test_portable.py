"""POR-02 offline tests. No build, GPU, hardware probe or remote connection.

T1. Compare the export order with the matching stages of recorded JOG-03.
T2. Replay the import order, reject an extra dispatch and invalid transfers.
T3. Check metering by phase, resident queries, independent admission and errors.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import portable as p

ARCHIVE = Path("docs/evaluation/poc/JOG-03.txt").read_text()
PHASES = ("phase,ns\nvillage15,100\nwalk_pause,50\nwalk_close,20\nvillage30,80\n"
          "total15,100\ntotal30,180\ntotal,300000000\n")
QUERIES = "day,mode,reader,lookup_ns,elapsed_ns\n" + "".join(
    f"{day},{mode},{reader},3,{4 if mode == 'fast' else 1000004}\n"
    for day in (15, 30) for mode in ("fast", "slow") for reader in range(100)
)


def archived(kind, operation):
    # First width of JOG-03. Preserve the exact order of the door-locked branch.
    name = "meter/margins.err" if kind == "margins" else "probe/"+kind+".err"
    lines = ARCHIVE.split(f"----- {name} -----\n")[1].splitlines(keepends=True)
    stride = {"plain": 1, "instrumented": 3, "balance": 2, "margins": 11}[kind]
    prefix = [(98, 157), (296, 303)] if operation == "export" else [(303, 384)]
    return "".join("".join(lines[a*stride:b*stride]) for a, b in prefix + [(384, 393), (157, 196)])


MACHINE = {"machine": "Darwin arm64", "cpu": "Apple M1", "ram": "17179869184",
           "metal": p.METAL_VERSION, "rust": p.RUST_VERSION, "cargo": "cargo 1.100.1 (test)",
           "system": "macOS", "xcode": "Xcode 27"}


def synthetic_identities(root):
    manifest = p.encode(dict(rustc=p.RUST_VERSION, metal=p.METAL_VERSION,
                             kernels={k: dict(library=v) for k, v in p.LIBRARIES.items()}))
    (root/"manifest.json").write_bytes(manifest)
    (root/"ids").write_text("a"*40+"\n"+"b"*40+"\n")
    (root/"machine.json").write_bytes(p.encode(MACHINE))
    embedded = "".join(f"{k} {v} embedded=1\n" for k, v in p.LIBRARIES.items())
    normal = "worker "+"a"*64+"\nconsumer "+"b"*64+"\n"
    (root/"probe.log").write_text(normal+embedded)
    sample = "worker "+"c"*64+"\nmetered_consumer "+"d"*64+"\nmanifest "+p.sha256(manifest).hexdigest()+"\n"
    (root/"margins.identities").write_text(sample+embedded)
    images = "".join(f"{v} {k}.metallib\n" for k, v in p.LIBRARIES.items())
    (root/"identities.txt").write_text("e"*64+" hc-guard\n"+images)


def synthetic_attempt(root, mode, width, operation):
    target = root/f"{mode}-{width}"/operation
    target.mkdir(parents=True)
    out = f"portable width={width} days=15,30 people=100 queries=400 door=locked\n"
    target.with_suffix(".out").write_text(out)
    trace = archived(mode, operation).replace("width=64", f"width={width}")
    target.with_suffix(".err").write_text(trace)
    row = '["2027-01-01T12:00:00+00:00", 72, 1, true, 12884901888, 53687091200]\n'
    target.with_suffix(".log").write_text(row+"[0, 400000000]\n"+row)
    (target/"phases.csv").write_text(PHASES)
    (target/"queries.csv").write_text(QUERIES)
    for name in p.OUTPUTS:
        data = (root/"rtx"/name).read_bytes() if name in p.INPUTS else name.encode()
        (target/name).write_bytes(data)


def synthetic_collection(root):
    synthetic_identities(root)
    (root/"rtx").mkdir()
    (root/"rtx/cut.hcf").write_bytes(b"HCF1LE\r\n\x0f\0\0\0HCJ1LE\r\n")
    key = b"".join(i.to_bytes(8, "little") for i in (2, 15, 32))
    (root/"rtx/walk.hcw").write_bytes(b"HCW1LE\r\n"+key)
    for mode, width in p.MODES:
        for op in p.OPERATIONS:
            synthetic_attempt(root, mode, width, op)
    (root/"summary.json").write_bytes(p.encode(p.summary(root)))
    (root/"SHA256SUMS").write_bytes(p.checksums(root))


class Portable(unittest.TestCase):
    def test_given_market_export_when_validating_then_accept_matching_jobs(self):
        trace = archived("instrumented", "export")
        self.assertEqual(p.diagnostics("instrumented", "export", 64, trace)["dispatches"], 114)

    def test_given_market_import_when_validating_then_require_different_prefix(self):
        trace = archived("balance", "import")
        self.assertEqual(p.diagnostics("balance", "import", 64, trace)["dispatches"], 129)

    def test_given_import_when_swapping_batches_then_reject(self):
        trace = archived("plain", "import")
        self.assertRaises(ValueError, p.diagnostics, "plain", "import", 64, trace.replace("rows=100", "rows=1", 1))

    def test_given_different_width_when_validating_then_reject(self):
        self.assertRaises(ValueError, p.diagnostics, "plain", "export", 256, archived("plain", "export"))

    def test_given_extra_diagnostics_when_validating_then_reject(self):
        trace = archived("margins", "import")
        self.assertRaises(ValueError, p.diagnostics, "margins", "import", 64, trace + "error\n")

    def test_given_metered_import_when_accounting_then_split_walk_and_month(self):
        stats = p.diagnostics("margins", "import", 64, archived("margins", "import"))
        self.assertEqual(stats["total15"]["dispatches"], 59)
        self.assertEqual(stats["total30"]["dispatches"], 98)
        self.assertEqual(stats["walk"]["dispatches"], 31)
        self.assertEqual(stats["total30"]["price_peak"], 212992)

    def test_given_late_command_when_measuring_then_reject(self):
        raw = archived("margins", "export")
        trace = raw.replace("command_us=", "command_us=100001", 1)
        self.assertRaises(ValueError, p.diagnostics, "margins", "export", 64, trace)

    def test_given_queries_when_comparing_then_separate_scales_and_consumers(self):
        result = p.timings(PHASES, QUERIES)
        self.assertEqual(result["phases"]["total30"], 180)
        self.assertEqual(result["queries"]["15-fast"]["lookup_ns"]["p95"], 3)
        self.assertEqual(result["queries"]["30-slow"]["elapsed_ns"]["p95"], 1000004)

    def test_given_repeat_or_missing_query_when_checking_then_reject(self):
        self.assertRaises(ValueError, p.timings, PHASES, QUERIES.replace("fast,1,", "fast,0,", 1))
        self.assertRaises(ValueError, p.timings, PHASES, QUERIES[:-1])

    def test_given_incoherent_duration_when_checking_then_reject(self):
        self.assertRaises(ValueError, p.timings, PHASES.replace("180", "181"), QUERIES)
        self.assertRaises(ValueError, p.timings, PHASES, QUERIES.replace(",3,4\n", ",5,4\n", 1))

    def test_given_missing_power_or_pressure_when_checking_then_stop(self):
        p.capacity(66, 1, True, 12 << 30, 50 << 30)
        self.assertRaises(ValueError, p.capacity, 66, 1, False, 12 << 30, 50 << 30)
        self.assertRaises(ValueError, p.capacity, 65, 1, True, 12 << 30, 50 << 30)
        self.assertRaises(ValueError, p.capacity, 66, 2, True, 12 << 30, 50 << 30)
        self.assertRaises(ValueError, p.capacity, 66, 1, True, 10 << 30, 50 << 30)

    def test_given_full_internal_volume_when_an_external_drive_is_free_then_stop(self):
        self.assertRaises(ValueError, p.capacity, 72, 1, True, 500 << 30, (50 << 30)-1)

    def test_given_sub_tick_lookups_when_measured_then_keep_zeros(self):
        logs = QUERIES.replace(",3,4\n", ",0,0\n")
        timing = p.timings(PHASES, logs)["queries"]["15-fast"]
        self.assertEqual(timing["lookup_ns"]["zeros"], 100)
        self.assertEqual(timing["elapsed_ns"]["p95"], 0)

    @patch("portable.output")
    def test_given_apfs_kib_when_measuring_then_use_available_bytes(self, run):
        run.return_value = "Filesystem 1024-blocks Used Available Capacity Mounted on\n" + (
            "/dev/disk0 148000000 90000000 52428800 60% /System/Volumes/Data\n")
        self.assertEqual(p.internal_disk(), 50 << 30)

    def test_given_a_symlink_when_loading_a_cut_then_reject(self):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root/"other").write_bytes(b"data")
            (root/"cut.hcf").symlink_to(root/"other")
            self.assertRaises(ValueError, p.read, root/"cut.hcf")

    def test_given_unrelated_input_when_importing_then_fail_before_launch(self):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root/"cut.hcf").write_bytes(b"HCW1LE\r\n")
            self.assertRaises(ValueError, p.transfer, root)

    def test_given_even_series_when_reporting_then_take_nearest_rank(self):
        summary = p.series(list(range(100, 0, -1)))
        self.assertEqual((summary["p50"], summary["p95"], summary["maximum"]), (50, 95, 100))

    def test_given_two_compilers_when_recording_then_reject_build_drift(self):
        p.validate_machine(MACHINE)
        self.assertRaises(ValueError, p.validate_machine, dict(MACHINE, rust="rustc 1.99.0"))

    @patch("portable.git", return_value="b"*40+"\n")
    def test_given_sealed_matrix_when_transcript_changes_then_reject_even_after_rehash(self, git):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            synthetic_collection(root)
            self.assertEqual(len(p.verify(root)["runs"]), 6)
            (root/"plain-256/import/day15.txt").write_text("inconsistent")
            (root/"SHA256SUMS").write_bytes(p.checksums(root))
            self.assertRaisesRegex(ValueError, "simulation outputs", p.verify, root)

    def test_given_partial_inputs_when_reviewing_then_refuse_missing_files(self):
        with TemporaryDirectory() as directory:
            self.assertRaises(ValueError, p.verify, Path(directory).resolve())

    def test_given_published_bundle_when_changed_then_reject_before_external_reads(self):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root/"SHA256SUMS").write_text("a"*64 + "  ../unsafe\n")
            self.assertRaises(ValueError, p.verify, root)

    @patch("portable.subprocess.Popen")
    def test_given_timeout_when_waiting_then_reap_entire_group(self, popen):
        child = popen.return_value.__enter__.return_value
        child.pid = 321
        child.wait.side_effect = p.subprocess.TimeoutExpired("check_portable", 450)
        with patch("portable.os.killpg") as kill:
            self.assertRaises(p.subprocess.TimeoutExpired, p.launch, [], {}, None, None)
            kill.assert_called_once_with(321, p.signal.SIGKILL)


if __name__ == "__main__":
    unittest.main()
