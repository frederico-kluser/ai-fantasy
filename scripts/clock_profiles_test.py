"""POR-01 offline regression cases. No driver, network or physical load."""
import json
import unittest
from tempfile import TemporaryDirectory
from pathlib import Path
from unittest.mock import patch

import clock_profiles as clock


def archived(name):
    annex = Path("docs/evaluation/poc/RIT-01.txt").read_bytes()
    return annex.split(f"----- {name} -----\n".encode())[1].split(b"\n----- ")[0]


# Metal pins of RIT-01 at f0d99681effc0f1a104997a15ec445cd8d34d0db.
# Do not infer them from the records under test or the current checkout.
RIT_LIBRARIES = {
    "village": "9b2ea42e27c01f49c550b6e749c2bdc56af3db613d09c867dcd7725af3967d46",
    "advance": "eb280ff86a9495c93afb7979947bac5ffd2e446d2009305eab60e2f1e7ed9bbf",
    "dispatch": "0ced53a469a6602dd5d33b009fbb460b055742694069f41c47d4101a3be23c05",
    "memory": "3d6568edd68c33e016f0b2f84509ddccb18f428e0b2168c1664f6216f898e50e",
    "draws": "62fc22ac3b138538a9abdef4e9ebd671c7d6389ae25316402c8e88a0356616b6",
    "history": "c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9",
}


def build_source(libraries):
    return "LIBRARIES = " + json.dumps(libraries)


def archived_metal():
    ids = archived("ids").decode().splitlines()[1:]
    with patch.object(Path, "read_text", return_value=build_source(RIT_LIBRARIES)):
        return clock.metal(Path("."), ids, archived("clock/plain.out"))


def check_libraries(source, reported, omit=None):
    entries = {"resident": "hc_history_v1"}
    kernels = {name: {"library": digest, "entry": entries.get(name, f"hc_{name}_v1")}
               for name, digest in reported.items()}
    manifest = json.dumps({"kernels": kernels}).encode()
    records = [f"{name} {digest} embedded=1" for name, digest in reported.items()]
    log = [f"worker {'a'*64}", f"consumer {'b'*64}"]
    meter = [f"worker {'c'*64}", f"metered_consumer {'d'*64}", f"manifest {clock.sha(manifest)}"]
    log.extend(records[:-1] if omit == "clock" else records)
    meter.extend(records[:-1] if omit == "meter" else records)
    files = {Path("clock/manifest.json"): manifest,
             Path("meter/margins.identities"): "\n".join(meter).encode()}
    with patch.object(Path, "read_text", return_value=source), \
            patch("clock_profiles.read", side_effect=files.__getitem__):
        clock.metal_identities(Path("clock"), Path("meter"), log)


class LibraryChecks(unittest.TestCase):
    def test_given_two_libraries_with_one_entry_when_both_embedded_then_accept(self):
        pins = dict(RIT_LIBRARIES, history="f"*64, resident="e"*64)
        check_libraries(build_source(pins), pins)

    def test_given_matching_incomplete_reports_when_reviewing_then_reject(self):
        pins = dict(RIT_LIBRARIES, resident="e"*64)
        with self.assertRaises(ValueError):
            check_libraries(build_source(pins), RIT_LIBRARIES)

    def test_given_matching_wrong_hashes_when_reviewing_then_reject(self):
        pins = dict(RIT_LIBRARIES, history="f"*64)
        with self.assertRaises(ValueError):
            check_libraries(build_source(pins), RIT_LIBRARIES)

    def test_given_a_missing_embedding_when_reviewing_either_executable_then_reject(self):
        for mode in ("clock", "meter"):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                check_libraries(build_source(RIT_LIBRARIES), RIT_LIBRARIES, omit=mode)

    def test_given_empty_pins_when_every_report_is_empty_then_reject(self):
        with self.assertRaises(ValueError):
            check_libraries(build_source({}), {})

    def test_given_unreadable_seventh_pin_when_only_six_match_then_reject(self):
        source = build_source(dict(RIT_LIBRARIES, resident="missing"))
        with self.assertRaises(ValueError):
            check_libraries(source, RIT_LIBRARIES)

    def test_given_duplicate_source_name_when_both_hashes_match_then_reject(self):
        source = build_source(RIT_LIBRARIES)[:-1] + ', "history": "' + RIT_LIBRARIES["history"] + '"}'
        with self.assertRaises(ValueError):
            check_libraries(source, RIT_LIBRARIES)


def event(identity, start=10, due=20, **bid):
    actor, phase = bid.get("actor", 1), bid.get("phase", 1)
    resource, priority = bid.get("resource", 1), bid.get("priority", 1)
    return (f"Event {{ id: {identity}, actor: {actor}, phase: {phase}, resource: {resource}, "
            f"priority: {priority}, start: {start}, due: {due} }}")


def resolved(item, draw, granted=True):
    return f"Resolution {{ event: {item}, granted: {str(granted).lower()}, draw: {draw} }}"


def synthetic_cuts():
    # Only framing tests. Unrecorded draw words are synthetic, never GPU evidence.
    zero = [1713891541, 3781805453, 3159862348, 2600524760]
    contest = [2531852732, 718943162, 4068121405, 453177554]
    direct = [2318066339, 2314244008, 2916117296, 4193889771]
    seed, boundary = 0x123456789abcdef0, 4294967295
    high = 18446744073709551615
    walk, later = event(high), event(2, 16, 30)
    first = resolved(event(2, boundary, boundary), 33)
    second = resolved(event(1, boundary, boundary+1), 44)
    pending = event(3, boundary+1, high)
    bids = [event(9, actor=3, resource=0), event(8, actor=4, resource=0),
            event(6, actor=2, priority=2), event(7, actor=2, priority=2),
            event(5, actor=3, priority=2), event(4), event(3, resource=2, priority=9),
            event(2, phase=2, priority=9), event(1, due=21, priority=9)]
    draws = [zero[0], 1, 2, 3, 4, 5, 6, 7, 8, contest[0], 10, 11, 12, 13, 14, 15]
    return [
        ("contest", 21, 0, 9, [], [resolved(b, draws[i], i not in (3,4,5))
                                   for i,b in enumerate(bids)], [], contest),
        ("pause", 15, 0, 0, [walk, later], [], [high], zero),
        ("arrival", 20, 0, 1, [later], [resolved(walk, zero[0])], [2], [1, 2, 3, 4]),
        ("direct", boundary+1, seed, boundary+2, [pending], [first, second], [3], direct),
        ("cut", boundary, seed, boundary+1, [event(1,boundary,boundary+1), pending],
         [first], [1], [44, 2, 3, 4]),
        ("resumed", boundary+1, seed, boundary+2, [pending], [second], [3], direct),
        ("capacity", 20, 0, 16, [], [resolved(event(i+1), d, i == 0)
                                    for i,d in enumerate(draws)], [], [5, 6, 7, 8]),
    ]


def vector():
    return archived("clock/plain.out") + b"".join(
        (f"cut width={width} name={name} Tick {{ clock: Clock {{ now: {now}, seed: {seed}, "
         f"cursor: {cursor}, events: [{', '.join(pending)}] }}, resolved: [{', '.join(done)}], "
         f"active: {active}, next: {preview} }}\n").encode()
        for width in (64, 128, 256)
        for name, now, seed, cursor, pending, done, active, preview in synthetic_cuts()
    )


def cuda_trace():
    header = ("model=RTX4070Laptop cc=8.9 api=13030 nvidia=1 intel=1 total_bytes=8214937600 "
              "max_threads=1024 block=[1024, 1024, 64] grid=[2147483647, 65535, 65535] "
              "shared=49152 warp=32 sm=36 order=stable context=none")
    samples = [
        f"at_us={t} attempt={int(t != 100)} safe=0 input=Actual decision={decision} "
        f"read_us={t-5} ram=17214849024 rss=21209088 pinned=0 vram_free=7000000000 "
        "vram_charged=1000000000 disk=278336380928 full_us=0 group_us=0 oom=false"
        for t, decision in [(100,"Idle"), (200,"Admit"), (300,"Monitor"), (400,"Retreat(Requested)")]
    ]
    samples[-1] += " signal_us=402 reaped_us=450"
    return "\n".join(samples + [
        "permit=1 step=memory request_us=280 sample_us=300 grant_us=302",
        "reply_us=375", "reservation_sample_us=300",
        f"{header} module={'0' * 64} entry=hc_history_v1 grid=1 block=64 rows=1 "
        "bytes=2048 gpu_ns=7500 wall_us=12 live=0", ""
    ])


def inventory():
    return ("Linux 6.17 x86_64\nrustc 1.100.1 (20ddd0171 2026-11-25)\n"
            "cargo 1.100.1 (222222222 2026-11-25)\n"
            "NVIDIA GeForce RTX 4070 Laptop GPU, 590.48.01, 8.9\n"
            f"worker {'a'*64}\nconsumer {'b'*64}\n").encode()


def bundle():
    trace = cuda_trace()
    module = clock.sha(Path("kernels/probe/reviewed/clock/hermeneutic_kernels.ptx").read_bytes())
    profile = trace.splitlines()[-1].split(" module=")[0]
    inspect = "\n".join(trace.splitlines()[:4]) + f"\n{profile} cuda_free_min=7000000000\n"
    return {"tools": inventory(), "ids": b"test\n", "elapsed": b"total_us=1000\n",
            "inspect.out": inspect.encode(), "inspect.err": b"",
            "plain.out": vector(), "plain.status": b"0\n",
            "plain.err": trace.replace("0"*64, module).encode(),
            "incompatible.out": b"", "incompatible.status": b"1\n",
            "incompatible.err": b"for checksum tests only\n"}


def manifest(data):
    return b"".join(f"{clock.sha(value)}  {key}\n".encode() for key, value in data.items())


class CrossChecks(unittest.TestCase):
    def test_given_two_empty_cuts_when_comparing_then_reject(self):
        empty = vector().replace(b"active: [18446744073709551615]", b"active: []")
        with self.assertRaises(ValueError):
            clock.compare(empty, empty)

    def test_given_identical_wrong_rollover_when_comparing_then_reject(self):
        altered = vector().replace(b"cursor: 4294967296,", b"cursor: 3,")
        with self.assertRaises(ValueError):
            clock.compare(altered, altered)

    def test_given_matching_wrong_draw_when_comparing_then_require_the_prior_preview(self):
        altered = vector().replace(b"draw: 44 }", b"draw: 45 }")
        with self.assertRaises(ValueError):
            clock.compare(altered, altered)

    def test_given_malformed_event_when_both_agree_then_reject(self):
        altered = vector().replace(b"actor: 2,", b"actor: absent,")
        with self.assertRaises(ValueError):
            clock.compare(altered, altered)

    def test_given_full_history_digest_when_attesting_clock_then_reject(self):
        data = bundle()
        full = Path("kernels/probe/reviewed/history/hermeneutic_kernels.ptx")
        data["plain.err"] = cuda_trace().replace("0"*64, clock.sha(full.read_bytes())).encode()
        with self.assertRaises(ValueError):
            clock.cuda_run(data, [(4, 1, 64)])

    def test_given_real_rtx_profile_when_read_then_accept_archived_inspection(self):
        report = Path("docs/evaluation/2026-12-22-rig-08-gpu.txt").read_text()
        trace = report.split("Run vector-0-64 exit 0 wall_us 1075911\n")[1].split("diagnostic=")[0]
        data = bundle()
        data["inspect.out"] = trace.encode()
        self.assertEqual(clock.cuda_run(data, [(4, 1, 64)])["dispatches"], 1)

    def test_given_changed_or_unsafe_inventory_when_reading_then_reject(self):
        data = bundle()
        with TemporaryDirectory() as destination:
            root = Path(destination)
            for key, value in data.items():
                (root/key).write_bytes(value)
            sums = root/"SHA256SUMS"
            sums.write_bytes(manifest(data))
            self.assertEqual(clock.cuda_bundle(root), data)
            line = manifest(data).splitlines(keepends=True)[0]
            for wrong in (manifest(data)+line, manifest(data).replace(b"  tools", b"  ../tools"),
                          manifest(data).replace(line, b"")):
                sums.write_bytes(wrong)
                with self.assertRaises(ValueError):
                    clock.cuda_bundle(root)
            sums.write_bytes(manifest(data))
            (root/"elapsed").write_text("total_us=999\n")
            with self.assertRaises(ValueError):
                clock.cuda_bundle(root)

    def test_given_mismatched_inspection_when_crossing_then_reject(self):
        data = bundle()
        for key, old, new in [
            ("inspect.out", b"api=13030", b"api=13031"),
            ("inspect.out", b"cuda_free_min=7000000000", b"cuda_free_min=7000000001"),
            ("inspect.err", b"", b"failed"),
            ("tools", b"worker ", b"consumer " + b"c"*64 + b"\nworker "),
            ("tools", b"Linux", b"Darwin"),
            ("elapsed", b"1000", b"30"),
        ]:
            with self.subTest(key=key, new=new), self.assertRaises(ValueError):
                changed = dict(data)
                changed[key] = data[key].replace(old, new)
                clock.cuda_run(changed, [(4,1,64)])

    def test_given_contradictory_rtx_when_launching_twice_then_reject(self):
        logs = cuda_trace() + cuda_trace().replace("sm=36", "sm=37")
        with self.assertRaises(ValueError):
            clock.cuda(logs, [(4,1,64)]*2, "0"*64)

    def test_given_false_healthy_cuda_samples_when_measured_then_reject(self):
        for old, new in [
            ("read_us=295", "read_us=150"),
            ("request_us=280", "request_us=299"),
            ("group_us=0", "group_us=1"),
            ("ram=17214849024", "ram=11000000000"),
            ("vram_free=7000000000", "vram_free=2300000000"),
        ]:
            changed = cuda_trace().replace(old, new, 1 if old == "group_us=0" else -1)
            with self.subTest(new=new), self.assertRaises(ValueError):
                clock.cuda(changed, [(4, 1, 64)], "0"*64)

    def test_given_burst_when_monitoring_then_refuse_at_the_pressure_limit(self):
        for counter in ("full_us", "group_us"):
            rows = cuda_trace().splitlines(keepends=True)
            tail = "".join(rows[2:]).replace(counter+"=0", counter+"=49999")
            trace = "".join(rows[:2]) + tail
            clock.cuda(trace, [(4, 1, 64)], "0"*64)
            with self.assertRaises(ValueError):
                clock.cuda(trace.replace("=49999", "=50000"), [(4, 1, 64)], "0"*64)

    @patch("clock_profiles.read")
    def test_given_duplicate_metal_identity_when_reviewing_then_reject(self, read):
        def changed(path):
            data = archived(str(path))
            if path.name == "margins.identities":
                return data + data.splitlines(keepends=True)[-1]
            return data
        read.side_effect = changed
        with self.assertRaises(ValueError):
            archived_metal()

    @patch("clock_profiles.read")
    def test_given_conflicting_metal_exits_when_reviewing_then_reject(self, read):
        def changed(path):
            data = archived(str(path))
            return data.replace(b"plain exit 0", b"plain exit 1 total_us 1\nplain exit 0")
        read.side_effect = changed
        with self.assertRaises(ValueError):
            archived_metal()

    @patch("clock_profiles.read")
    def test_given_ambiguous_manifest_when_reviewing_then_reject(self, read):
        def changed(path):
            data = archived(str(path))
            if path.name == "manifest.json":
                return corrupt
            return data.replace(clock.sha(original).encode(), clock.sha(corrupt).encode())
        original = archived("clock/manifest.json")
        corrupt = original.replace(b'"library":', b'"library": "missing", "library":', 1)
        read.side_effect = changed
        with self.assertRaises(ValueError):
            archived_metal()

    def test_given_request_during_previous_read_when_permit_uses_next_read_then_accept(self):
        rows = cuda_trace().splitlines(keepends=True)
        previous = rows[2].replace("at_us=300", "at_us=290").replace("read_us=295", "read_us=260")
        rows.insert(2, previous)
        clock.cuda("".join(rows), [(4, 1, 64)], "0"*64)

    def test_given_late_idle_decision_when_both_samples_are_fresh_then_accept(self):
        rows = cuda_trace().splitlines(keepends=True)
        samples = [rows[0], rows[1].replace("at_us=200", "at_us=250110")
                                   .replace("read_us=195", "read_us=250090"),
                   rows[3].replace("at_us=400", "at_us=250200").replace("read_us=395", "read_us=250195")
                          .replace("signal_us=402", "signal_us=250202")
                          .replace("reaped_us=450", "reaped_us=250250")]
        clock.observations([line.strip() for line in samples], {}, 8214937600)

    def test_given_all_rit_geometries_when_using_synthetic_cuda_then_count_every_dispatch(self):
        work = clock.jobs(archived("clock/plain.err"))
        logs = "".join(cuda_trace().replace("grid=1 block=64 rows=1 bytes=2048",
                                           f"grid={(n+w-1)//w} block={w} rows={n} bytes={n*2048}")
                       for _, n, w in work)
        stats = clock.cuda(logs, work, "0"*64)
        self.assertEqual((stats["dispatches"], stats["supervised_us"]), (69, 69*450))

    def test_given_local_corruption_in_metal_when_peaks_match_then_reject(self):
        trace = archived("margins-2/margins.err")
        measured = clock.margins(archived("margins-2/margins.log").splitlines()[-1])
        for old, new in [
            (b"after=393216", b"after=393217"),
            (b"allocations=1", b"allocations=2"),
            (b"requested=2048", b"requested=2049"),
            (b"live=2048", b"live=2049"),
            (b"delta=0", b"delta=1"),
            (b"grant=2", b"grant=2 unknown=0"),
        ]:
            self.assertIn(old, trace)
            with self.subTest(new=new), self.assertRaises(ValueError):
                clock.readings(trace.replace(old, new, 1), measured)


class ClockProfiles(unittest.TestCase):
    def test_given_same_revision_when_one_cut_changes_then_report_first_line(self):
        altered = vector().replace(b"now: 15", b"now: 14", 1)
        with self.assertRaisesRegex(ValueError, "linha"):
            clock.compare(vector(), altered)

    def test_given_matching_truncated_vectors_when_comparing_then_refuse(self):
        with self.assertRaises(ValueError):
            clock.compare(vector()[:-2], vector()[:-2])

    def test_given_changed_refusal_when_both_agree_then_still_require_reference(self):
        altered = vector().replace(b"Duplicate", b"Time")
        with self.assertRaises(ValueError):
            clock.compare(altered, altered)

    def test_given_frozen_vectors_and_same_cuts_when_comparing_then_accept(self):
        clock.compare(vector(), vector())

    def test_given_missing_clock_data_when_comparing_two_copies_then_refuse(self):
        invalid = vector().replace(b"cursor: 0, ", b"")
        with self.assertRaises(ValueError):
            clock.compare(invalid, invalid)

    def test_given_m1_reference_when_reading_then_require_all_69_dispatches(self):
        self.assertEqual(len(clock.jobs(archived("clock/plain.err"))), 69)
        with self.assertRaises(ValueError):
            clock.jobs(archived("clock/plain.err").replace(b"Apple M1", b"Apple M2"))

    @patch("clock_profiles.read", side_effect=lambda path: archived(str(path)))
    def test_given_rit_measurements_when_checking_then_read_the_original_schema(self, _):
        work, stats = archived_metal()
        self.assertEqual(work[2], (3, 10, 64))
        self.assertEqual(stats["dispatches"], 69)

    @patch("clock_profiles.read")
    def test_given_false_m1_summary_when_checking_brute_readings_then_refuse(self, read):
        def changed(path):
            data = archived(str(path))
            return data.replace(b"available=11413875589", b"available=10000000000")
        read.side_effect = changed
        with self.assertRaises(ValueError):
            archived_metal()

    def test_given_m1_control_when_pressure_is_high_then_refuse(self):
        line = archived("margins-2/margins.log").splitlines()[-1]
        self.assertEqual(clock.margins(line)["live_peak"], 2113536)
        with self.assertRaises(ValueError):
            clock.margins(line.replace(b"11413875589", b"10737418240"))

    def test_given_local_nvidia_when_qualifying_then_refuse(self):
        with self.assertRaises(ValueError):
            clock.cuda(cuda_trace().replace("RTX4070Laptop", "local-nvidia acceptance=false"),
                       [(4, 1, 64)], "0" * 64)

    def test_given_real_schema_when_one_cuda_batch_is_closed_then_measure(self):
        report = clock.cuda(cuda_trace(), [(4, 1, 64)], "0" * 64)
        self.assertEqual(report["gpu_max_ns"], 7500)
        self.assertEqual(report["vram_free_min"], 7000000000)

    def test_given_leak_when_collecting_then_reject(self):
        with self.assertRaises(ValueError):
            clock.cuda(cuda_trace().replace("live=0", "live=1"), [(4, 1, 64)], "0" * 64)

    def test_given_gpu_overspend_when_timing_then_reject(self):
        with self.assertRaises(ValueError):
            clock.cuda(cuda_trace().replace("wall_us=12", "wall_us=100001"), [(4, 1, 64)], "0" * 64)

    def test_given_revision_swap_when_comparing_then_refuse(self):
        with self.assertRaises(ValueError):
            clock.revision("a" * 40, ["b" * 40, "c" * 40], ["a" * 40, "c" * 40])


if __name__ == "__main__":
    unittest.main()
