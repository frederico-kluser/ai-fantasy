"""Offline checks of the Rust to AIR bridge and its artifact boundary."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import bridge
import build

HERE = Path(__file__).resolve().parent


def compile_in(output):
    return subprocess.run(
        [sys.executable, HERE / "build.py", output],
        text=True, capture_output=True, check=False,
    )


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class IntegrityTests(unittest.TestCase):
    def test_given_quality_when_staging_then_bind_the_local_counter(self):
        source = "kernels/src/society/quality.rs"
        self.assertEqual(build.PROGRAMS["quality"][0], 26)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "quality.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    @patch.dict(build.PROGRAMS, {"quality": (26, 0, ""), "repair": (24, 0, "")})
    def test_given_quality_when_lowering_then_keep_unsigned_minimum_and_operands(self):
        hint = "range(i32 0, 10001) "
        first = "i32 @llvm.umin.i32(i32 %rated, i32 10000)"
        second = "i32 @llvm.umin.i32(i32 10000, i32 %observed)"
        calls = hint + first + "\n" + hint + second
        air = bridge.society_ir(calls, "quality")
        self.assertIn(first + "\n" + second, air)
        self.assertNotIn(hint, air)
        self.assertIn(calls, bridge.society_ir(calls, "repair"))

    @patch.dict(build.PROGRAMS, {"quality": (26, 0, "")})
    def test_given_other_hints_when_lowering_quality_then_leave_them_intact(self):
        text = ("range(i32 0, 10000) i32 @llvm.umin.i32(i32 %x, i32 9999)\n"
                "range(i32 0, 10001) i32 @llvm.umax.i32(i32 %x, i32 10000)\n"
                "i32 @llvm.umin.i32(i32 range(i32 0, 10001) %y, i32 10000)")
        self.assertIn(text, bridge.society_ir(text, "quality"))

    def test_given_bulletins_when_staging_then_bind_the_bulletin_program(self):
        source = "kernels/src/society/bulletins.rs"
        self.assertEqual(build.PROGRAMS["bulletins"][0], 25)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "bulletins.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_repair_when_staging_then_bind_the_local_counter(self):
        source = "kernels/src/society/repair.rs"
        self.assertEqual(build.PROGRAMS["repair"][0], 24)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "repair.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_households_when_staging_then_bind_the_household_program(self):
        source = "kernels/src/society/households.rs"
        self.assertEqual(build.PROGRAMS["households"][0], 23)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "households.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_practice_when_staging_then_bind_the_repair_program(self):
        source = "kernels/src/society/practice.rs"
        self.assertEqual(build.PROGRAMS["practice"][0], 22)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "practice.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_shifts_when_staging_then_bind_the_attendance_program(self):
        source = "kernels/src/society/shifts.rs"
        self.assertEqual(build.PROGRAMS["shifts"][0], 21)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "shifts.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_local_session_when_staging_then_bind_the_new_program(self):
        source = "kernels/src/society/session.rs"
        self.assertEqual(build.PROGRAMS["session"][0], 20)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "session.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_parameters_when_staging_then_bind_the_authoring_program(self):
        source = "kernels/src/society/parameters.rs"
        self.assertEqual(build.PROGRAMS["parameters"][0], 18)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "parameters.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_local_service_when_staging_then_bind_the_new_program(self):
        source = "kernels/src/society/services.rs"
        self.assertEqual(build.PROGRAMS["services"][0], 19)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "services.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_authored_village_when_staging_then_bind_the_new_program(self):
        source = "kernels/src/society/authored.rs"
        self.assertEqual(build.PROGRAMS["authored"][0], 17)
        self.assertEqual(bridge.SOURCES[source], digest(bridge.ROOT / source))
        with self.assertRaisesRegex(ValueError, "authored.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    def test_given_a_modified_agenda_when_staging_then_reject_the_rule(self):
        source = "kernels/src/society/agenda.rs"
        with self.assertRaisesRegex(ValueError, "agenda.rs"):
            bridge.verified(b"altered", bridge.SOURCES[source], source)

    @patch.dict(build.PROGRAMS, {"parameters": (18, 0, "")})
    def test_given_a_parameter_clamp_when_lowering_then_keep_the_minimum_without_range_hints(self):
        llvm = ("define void @hc_society_v1() {\nstart:\n"
                "  %v = tail call noundef range(i32 0, 36000001) i32 "
                "@llvm.umin.i32(i32 range(i32 0, 36000001) 42, i32 36000000)\n"
                "  ret void\n}\n")
        air = bridge.lower(llvm, "hc_society_v1", "target\n\nattrs", "parameters")
        self.assertIn("tail call noundef i32 @llvm.umin.i32(i32 42, i32 36000000)", air)
        self.assertNotIn("range(", air)

    def test_given_a_missing_trap_when_lowering_agenda_then_stop(self):
        llvm = "define void @hc_society_v1() {\nstart:\n  ret void\n}\n"
        with self.assertRaisesRegex(ValueError, "falha"):
            bridge.lower(llvm, "hc_society_v1", "", "agenda")

    def test_given_an_i128_type_when_lowering_then_it_remains_forbidden(self):
        llvm = "define void @bad() {\nstart:\n  %v.i128 = add i128 1, 2\n}\n"
        with self.assertRaisesRegex(ValueError, "AIR"):
            bridge.lower(llvm, "bad", "")

    def test_given_a_device_phi_when_lowering_then_both_arms_share_the_address_space(self):
        instruction = "  %v.i128 = phi ptr [ %a, %first ], [ %b, %second ]"
        self.assertEqual(bridge.device_pointers(instruction),
                         f"  %v.i128 = phi {bridge.DEVICE} [ %a, %first ], [ %b, %second ]")

    def test_given_an_unknown_panic_when_lowering_history_then_the_build_stops(self):
        llvm = ("define void @hc_history_v1() {\nstart:\n"
                "  tail call void @panic_invented()\n  unreachable\n}\n")
        with self.assertRaises(ValueError):
            bridge.lower(llvm, "hc_history_v1", "")

    def test_given_an_unbounded_word_offset_when_scaling_then_keep_plain_addressing(self):
        raw = "  %5 = getelementptr [4 x i8], ptr %base, i64 %4"
        self.assertEqual(bridge.device_pointers(raw),
                         "  %scaled.5 = mul i64 %4, 4\n"
                         "  %5 = getelementptr i8, i8 addrspace(1)* %base, i64 %scaled.5")

    def test_given_a_modified_source_when_checked_then_it_is_rejected(self):
        actual = (HERE / "draws.rs").read_bytes() + b" "
        expected = bridge.SOURCES["kernels/metal/draws.rs"]
        with self.assertRaisesRegex(ValueError, "draws.rs"):
            bridge.verified(actual, expected, "draws.rs")

    def test_given_unknown_llvm_when_lowering_then_the_entry_is_rejected(self):
        llvm = "define void @bad() {\nstart:\n  call void @foreign()\n}\n"
        with self.assertRaisesRegex(ValueError, "AIR"):
            bridge.lower(llvm, "bad", "")

    def test_given_an_i128_operand_when_lowering_then_the_entry_is_rejected(self):
        llvm = "define void @bad() {\nstart:\n  %sum = add i128 1, 2\n  ret void\n}\n"
        with self.assertRaisesRegex(ValueError, "AIR"):
            bridge.lower(llvm, "bad", "")

    def test_given_a_changed_metadata_target_when_checked_then_it_is_rejected(self):
        actual = (HERE / "abi.ll.in").read_bytes().replace(b"air64", b"arm64")
        with self.assertRaisesRegex(ValueError, "abi.ll.in"):
            bridge.verified(actual, bridge.SOURCES["kernels/metal/abi.ll.in"], "abi.ll.in")

    @patch("build.run", side_effect=[build.RUST_VERSION, "wrong version"])
    def test_given_other_metal_when_checking_tools_then_compilation_stops(self, run):
        with self.assertRaisesRegex(ValueError, "Metal"):
            build.check_tools(HERE)

    def test_given_a_foreign_binary_when_checking_the_library_then_it_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "draws.metallib"):
            build.library_digest("draws", b"unknown")


class BuildTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def test_given_an_existing_library_when_building_then_it_is_preserved(self):
        library = self.root / "dispatch.metallib"
        library.write_bytes(b"old")
        result = compile_in(self.root)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Erro:", result.stderr)
        self.assertEqual(library.read_bytes(), b"old")
        self.assertFalse((self.root / "manifest.json").exists())

    def test_given_history_when_staged_then_only_the_seven_reviewed_rules_are_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/mod.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source),
                         ["Draw", "Counter", "Branch", "Reconstruct", "Join", "Reflection", "Timeline"])
        self.assertIn("Rule::Branch => identity::fork(c),", source)
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_planning_when_staged_then_only_the_selected_rule_is_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/choices.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Planning"])
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_a_modified_walk_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("walk.rs")

    def test_given_a_modified_planning_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("planning.rs")

    def test_given_production_when_staged_then_only_the_selected_rule_is_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/shifts.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Production"])
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_a_modified_production_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("production.rs")

    def test_given_encounter_when_staged_then_only_the_selected_rule_is_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/talking.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Encounter"])
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_a_modified_encounter_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("encounter.rs")

    def test_given_trade_when_staged_then_only_the_selected_rule_is_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/purchases.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Trade"])
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_a_modified_trade_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("trade.rs")

    def test_given_resident_when_staged_then_only_private_updates_are_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/personal.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Resident"])
        self.assertIn("Rule::Resident => resident::advance(c),", source)
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    @patch("build.subprocess.run")
    def test_given_unsupported_gpu_control_flow_when_compiling_then_the_library_is_refused(self, run):
        run.return_value.stdout = ""
        run.return_value.stderr = "Max Unstruct ID 500 in function agc.main in shader 0 exceeds supported limit"
        with self.assertRaisesRegex(ValueError, "limite"):
            build.run(self.root, "xcrun", "metal-tt")

    def test_given_modified_occupation_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("occupation.rs")

    def test_given_the_map_when_staging_then_only_geography_is_reachable(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/map.rs").read_text()
        self.assertEqual(re.findall(r"Rule::(\w+) =>", source), ["Geography"])
        self.assertIn("Rule::Geography => geography::apply(c),", source)
        self.assertIn("_ => Err(crate::rules::Fault::Unknown)", source)

    def test_given_a_modified_geography_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("geography.rs")

    def test_given_a_modified_resident_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("resident.rs")

    def test_given_a_modified_timeline_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("timeline.rs")

    def test_given_a_modified_draw_rule_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("random.rs")

    def test_given_a_modified_branch_rule_when_staging_then_the_build_stops(self):
        self.reject_modified_rule("identity.rs")

    def test_given_branch_when_staged_then_the_pair_is_read_in_order_and_short_circuits(self):
        bridge.stage(self.root)
        source = (self.root / "ops/history/identity.rs").read_text()
        self.assertIn("while shared < count && "
                      "(left.at(shared, 0) == right.at(shared, 0)) && "
                      "(left.at(shared, 1) == right.at(shared, 1)) {", source)

    def reject_modified_rule(self, name):
        source = "kernels/src/history/" + name
        original = Path.read_bytes

        def modified(path):
            data = original(path)
            return data + b" " if path == bridge.ROOT / source else data

        with patch.object(Path, "read_bytes", modified):
            with self.assertRaisesRegex(ValueError, re.escape(name)):
                bridge.stage(self.root)

    def test_given_a_history_panic_when_lowered_then_it_traps_without_completion(self):
        self.check_traps("history", 14)

    def test_given_a_geography_panic_when_lowered_then_it_traps_without_completion(self):
        self.check_traps("geography", 54)

    def test_given_a_resident_panic_when_lowered_then_it_traps_without_completion(self):
        self.check_traps("resident", 78)

    def check_traps(self, name, count):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, name)
        air = bridge.lower(ir, "hc_history_v1", abi, name)
        self.assertEqual(air.count("call void @llvm.trap()"), count)
        self.assertEqual(air.count("  unreachable"), air.count("call void @llvm.trap()"))
        self.assertEqual(air.count("  ret void"), 1)
        self.assertEqual(air.count("store volatile i32 1212350721,"), 1)
        self.assertNotIn("@rust_eh_personality", air)
        self.assertNotIn("@_R", air)

    def test_given_a_village_when_lowered_then_group_sync_is_preserved(self):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, "village")
        air = bridge.lower(ir, "hc_village_v1", abi)
        self.assertEqual(air.count("call void @air.wg.barrier(i32 1, i32 5, i32 1) convergent"), 9)
        self.assertEqual(air.count("br label %abort"), 153)
        self.assertEqual(air.count("call void @llvm.trap()"), 1)
        self.assertIn(str(0x484301ff), air)
        self.assertIn(str(0x48430101), air)
        self.assertNotIn("nvptx", air)

    def test_given_a_missing_group_barrier_when_lowering_then_reject_the_entry(self):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, "advance")
        altered = ir.replace("@group_barrier()", "@missing()", 1)
        with self.assertRaisesRegex(ValueError, "barreiras"):
            bridge.lower(altered, "hc_advance_v1", abi)

    def test_given_a_missing_final_barrier_when_lowering_then_reject_the_entry(self):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, "advance")
        altered = ir.replace("@final_barrier", "@llvm.hc_barrier", 1)
        with self.assertRaisesRegex(ValueError, "barreiras"):
            bridge.lower(altered, "hc_advance_v1", abi)

    def test_given_an_extra_barrier_when_lowering_then_reject_the_entry(self):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, "advance")
        altered = ir.replace("start:\n", "start:\n  call void @llvm.hc_barrier()\n", 1)
        with self.assertRaisesRegex(ValueError, "barreiras"):
            bridge.lower(altered, "hc_advance_v1", abi)

    def test_given_the_memory_entry_when_lowered_then_all_three_protocols_remain(self):
        abi = bridge.stage(self.root)
        ir = build.rust(self.root, "memory")
        air = bridge.lower(ir, "hc_memory_v1", abi)
        self.assertIn(str(int.from_bytes(b"HCVM", "little")), air)
        self.assertIn(str(int.from_bytes(b"HCPR", "little")), air)
        self.assertIn(str(int.from_bytes(b"HCQ6", "little")), air)
        self.assertEqual(air.count("define void @hc_memory_v1("), 1)
        self.assertNotIn("@rust_eh_personality", air)

    def test_given_matching_tools_when_building_then_outputs_are_reproducible(self):
        first = self.root / "a"
        second = self.root / "b"
        one = compile_in(first)
        self.assertEqual(one.returncode, 0, one.stderr)
        two = compile_in(second)
        self.assertEqual(two.returncode, 0, two.stderr)
        record = json.loads((first / "manifest.json").read_text())
        self.assertEqual(record, json.loads((second / "manifest.json").read_text()))
        self.assertEqual(set(record["kernels"]), {"dispatch", "memory", "draws", "history", "geography", "resident", "planning", "production", "encounter", "trade", "village", "advance", "biography", "listeners", "routines", "recall", "appraisal", "goals", "turns", "pickup", "staging", "loans", "prices", "rumors", "delegation", "stories", "authored", "parameters", "services", "session", "quality", "bulletins", "repair", "households", "shifts", "practice", "futures", "agenda"})
        self.check_library(record, first, second, "dispatch")
        self.check_library(record, first, second, "memory")
        self.check_library(record, first, second, "draws")
        self.check_library(record, first, second, "history")
        self.check_library(record, first, second, "geography")
        self.check_library(record, first, second, "resident")
        self.check_library(record, first, second, "planning")
        self.check_library(record, first, second, "production")
        self.check_library(record, first, second, "encounter")
        self.check_library(record, first, second, "trade")
        self.check_library(record, first, second, "village")
        self.check_library(record, first, second, "advance")
        self.check_library(record, first, second, "agenda")
        self.check_library(record, first, second, "authored")
        self.check_library(record, first, second, "parameters")
        self.check_library(record, first, second, "services")
        self.check_library(record, first, second, "quality")
        self.check_library(record, first, second, "bulletins")
        self.check_library(record, first, second, "repair")
        self.check_library(record, first, second, "households")
        self.check_library(record, first, second, "practice")
        self.check_library(record, first, second, "shifts")
        self.check_library(record, first, second, "session")
        self.check_library(record, first, second, "futures")
        self.check_library(record, first, second, "stories")
        self.check_library(record, first, second, "delegation")
        self.check_library(record, first, second, "rumors")
        self.check_library(record, first, second, "prices")
        self.check_library(record, first, second, "loans")
        self.check_library(record, first, second, "staging")
        self.check_library(record, first, second, "pickup")
        self.check_library(record, first, second, "turns")
        self.check_library(record, first, second, "goals")
        self.check_library(record, first, second, "appraisal")
        self.check_library(record, first, second, "recall")
        self.check_library(record, first, second, "routines")
        self.check_library(record, first, second, "listeners")
        self.check_library(record, first, second, "biography")

    def check_library(self, record, first, second, name):
        metadata = record["kernels"][name]
        expected = "hc_history_v1" if name in ("geography", "resident", "planning", "production", "encounter", "trade") else f"hc_{name}_v1"
        if name in build.PROGRAMS:
            expected = "hc_society_v1"
        self.assertEqual(metadata["entry"], expected)
        self.assertEqual(metadata["library"], digest(first / (name + ".metallib")))
        self.assertEqual(metadata["library"], digest(second / (name + ".metallib")))


if __name__ == "__main__":
    unittest.main()
