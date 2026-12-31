"""Adapt only the execution interface of the two cooperative Rust entries."""

import re

from history_bridge import device, inline

NAMES = ("village", "advance")
MODULES = ("mod", "calendar", "contacts", "foundation", "ledger", "memory", "resume")


def entry(source, name, once, params):
    # Keep just one exported entry, with the same geometry checks as CUDA.
    other = "advance" if name == "village" else "village"
    export = '#[unsafe(no_mangle)]\npub unsafe extern "ptx-kernel" fn hc_'
    source = once(source, re.escape(export + other), '#[cfg(any())]\n' + export + other)
    signature = re.escape(export + name + "_v1(base: *mut u32, count: u32)")
    replacement = '#[unsafe(no_mangle)]\npub unsafe extern "C" fn hc_'
    source = once(source, signature, replacement + name + "_v1(frame:*mut u32,count:u32," + params + ")")
    args = f"base, count, Mode::{name.title()}"
    source = once(source, args, f"frame, count, Mode::{name.title()}, (group, grid, width, lane)")
    source = once(source, r"core::arch::nvptx::_syncthreads\(\)", "group_barrier()")
    # Preserve the single final barrier even if the optimiser splits the
    # owner and non-owner paths. Report a refusal with its own receipt.
    source = once(source, r"fn complete\(self\)", "fn complete(self, status:u32)")
    source = once(source, r"self.put\(at, DONE\);", "self.put(at, status);")
    publication = """let status = if row.lane != 0 { 0 } else if accepted { DONE } else { 0x484301ff };
    // SAFETY: every lane reaches this barrier and receives its own status.
    let status = unsafe { final_barrier(status) };
    if status != 0 { row.complete(status) }"""
    source = once(source, r"row.sync\(\);\s+if row.lane == 0 && accepted \{\s+row.complete\(\)\s+}", publication)
    source += '\nunsafe extern "C" { fn final_barrier(status: u32) -> u32; }\n'
    return source + '\nunsafe extern "C" { fn group_barrier(); }\n'


def expand(source, part, once):
    if part in ("foundation", "resume"):
        source = re.sub(r"\(([0-9]+\.\.(?:[0-9]+|w\.r\.width))\)\.all\(", r"crate::every!(\1, ", source)
    if part == "ledger":
        loop = r"for \(i, value\) in fields.into_iter\(\).enumerate\(\) \{\s+([^}]+)\}"
        return once(source, loop, stores)
    return source


def stores(match):
    # This array has exactly twelve named fields in the pinned source.
    def store(i):
        body = re.sub(r"\bi as u32\b", str(i), match[1].strip())
        return re.sub(r"\bvalue\b", f"fields[{i}]", body) + ";"
    return "\n".join(store(i) for i in range(12))


def stage(path, texts, once, params):
    ops = path / "ops"
    (ops / "village").mkdir()
    for part in MODULES:
        file = "village/" + part + ".rs"
        (ops / file).write_text(inline(expand(texts["kernels/src/" + file], part, once)))
    source = device(texts["kernels/src/device.rs"], once, params)
    template = texts["kernels/metal/village.rs.in"]
    for name in NAMES:
        code = entry(source, name, once, params)
        (ops / (name + ".rs")).write_text(inline(code))
        (path / (name + ".rs")).write_text(template.replace("ENTRY", name))


def traps(llvm, expected):
    # Rust assertions, empty draw support and checked arithmetic failures.
    origin = r"_RNvNt(?:Nt)?CsaHfKWZq67oM_4core"
    arithmetic = r"11panic_const(?:24panic_const_(?:add|sub|mul|shl)_overflow|23panic_const_rem_by_zero)"
    fault = rf"(?:6option13expect_failed|9panicking(?:5panic|{arithmetic}))"
    call = rf"^  tail call void @{origin}{fault}\(ptr [^\n]*\) #\d+(?:, !noalias !\d+)?\n  unreachable$"
    llvm, count = re.subn(call, "  br label %abort", llvm, flags=re.M)
    if count != expected or "  unreachable" in llvm:
        raise ValueError("blocos de falha da vila incompatíveis")
    # Share the terminal trap. Separate abort paths exceed Metal's limit
    # on unstructured control flow in the continuation entry.
    abort = "  call void @llvm.trap()\n  unreachable"
    llvm = llvm.replace("\n}\n", "\nabort:\n" + abort + "\n}\n", 1)
    return llvm + "\ndeclare void @llvm.trap() cold noreturn nounwind\n"


def barriers(llvm, entry):
    syncs, faults = (8, 153) if entry == "hc_village_v1" else (10, 218)
    if "@air.wg.barrier" in llvm or "@llvm.hc_barrier" in llvm:
        raise ValueError("barreiras inesperadas antes da conversão")
    llvm = traps(llvm, faults)
    # threadgroup_barrier(mem_flags::mem_device) in Metal 3.1.
    sync = "  call void @air.wg.barrier(i32 1, i32 5, i32 1) convergent"
    call = r"^  tail call void @group_barrier\(\) #\d+, !noalias !\d+$"
    llvm, count = re.subn(call, sync, llvm, flags=re.M)
    last = (r"^  (%[\w.]+) = tail call noundef i32 @final_barrier"
            r"\(i32 noundef (%[\w.]+)\) #\d+, !noalias !\d+$")
    llvm, ends = re.subn(last, sync + r"\n  \1 = or i32 \2, 0", llvm, flags=re.M)
    if count != syncs or ends != 1:
        raise ValueError("barreiras divergentes no piloto")
    return llvm
