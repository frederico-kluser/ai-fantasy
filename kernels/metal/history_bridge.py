"""Prepare the scalar History entry using the original Rust record protocol.

Only the reviewed match arms are reachable. All arithmetic, refusals and
publication remain in Rust. No host runtime is linked into a Metal library.
"""

import re

RULES = ("Draw", "Counter", "Branch", "Reconstruct", "Join", "Reflection", "Timeline")
SPECIAL = {"geography": ("map", "Geography"), "resident": ("personal", "Resident"),
           "planning": ("choices", "Planning"), "production": ("shifts", "Production"),
           "encounter": ("talking", "Encounter"), "trade": ("purchases", "Trade")}
MODULES = ("bridge", "identity", "random", "reconstruct", "timeline", "geography", "occupation", "resident", "planning", "production", "walk", "encounter", "trade")


def inline(text):
    # Flatten internal helpers before AIR lowering. The exported kernel keeps
    # its calling convention. A surviving helper is rejected by bridge.lower.
    text = text.replace("#[inline(never)]", "").replace("#[inline(always)]", "")
    function = r"^([ \t]*)((?:pub(?:\(\w+\))? )?(?:const )?fn \w+)"
    return re.sub(function, r"\1#[inline(always)]\n\1\2", text, flags=re.M)


def select(source, rules=RULES):
    # Keep original arms and the original Fault::Unknown fallback.
    source = re.sub(r"^mod (\w+);$", lambda m: m[0] if m[1] in MODULES else "",
                    source, flags=re.M)
    source = source.replace("use crate::rules::calendar;", "")
    arm = r"^ +Rule::(\w+) => .*,$"
    source = re.sub(arm, lambda m: m[0] if m[1] in rules else "", source, flags=re.M)
    if tuple(re.findall(arm, source, flags=re.M)) != rules:
        raise ValueError("regras históricas incompatíveis")
    return source


def pair(match):
    # Rust retains a try_fold helper and five stack slots for (0..2).all.
    # Instantiate its original predicate in order with short-circuit AND.
    def at(index):
        return re.sub(r"\bj\b", str(index), match[1])

    return f"({at(0)}) && ({at(1)})"


def device(source, once, params):
    # Propagate Metal's four physical coordinates through bind to coordinates.
    source = once(source, r"use core::arch::nvptx::[^;]+;", "")
    registers = r"let \(group, grid, width, lane\) = unsafe \{.*?\n    \};"
    source = once(source, registers, "let (group, grid, width, lane) = geometry;")
    signature = r"(fn (?:coordinates|bind)\([^)]*?mode: Mode)\)"
    source, count = re.subn(signature, r"\1, geometry:(u32,u32,u32,u32))", source)
    if count != 2:
        raise ValueError("geometria histórica incompatível")
    source = once(source, r"coordinates\(count, mode\)", "coordinates(count, mode, geometry)")
    kernel = r'extern "ptx-kernel" fn \$name\(base: \*mut u32, count: u32\)'
    source = once(source, kernel, 'extern "C" fn $name(base:*mut u32,count:u32,' + params + ')')
    return once(source, r"bind\(base, count, Mode::\$mode\)",
                "bind(base, count, Mode::$mode, (group, grid, width, lane))")


def stage(path, texts, once, params):
    template = texts["kernels/metal/history.rs.in"]
    (path / "history.rs").write_text(template)
    for name, (module, _) in SPECIAL.items():
        (path / (name + ".rs")).write_text(once(
            template, r"ops/history/mod\.rs", f"ops/history/{module}.rs"))
    ops = path / "ops"
    (ops / "history").mkdir(parents=True)
    for name in ("batch.rs", "rule.rs", "program.rs"):
        (ops / name).write_text(inline(texts["crates/schema/src/" + name]))
    for name in (*MODULES, "calendar", "stages"):
        file = "history/" + name + ".rs"
        source = texts["kernels/src/" + file]
        if name == "identity":
            pattern = r"\(0\.\.2\)\.all\(\|j\| (left\.at\(shared, j\) == right\.at\(shared, j\))\)"
            source = once(source, pattern, pair)
        (ops / file).write_text(inline(source))
    # This entry always passes history::apply. A plain fn type lets rustc
    # inline that same callee without an indirect FnOnce trampoline.
    rules = texts["kernels/src/rules.rs"].replace("impl FnOnce(Rule, &mut Call)", "fn(Rule, &mut Call)")
    (ops / "rules.rs").write_text(inline(rules))
    (ops / "draws.rs").write_text(inline(texts["kernels/src/draws.rs"]))
    source = texts["kernels/src/history/mod.rs"]
    (ops / "history/mod.rs").write_text(inline(select(source)))
    for module, rule in SPECIAL.values():
        (ops / f"history/{module}.rs").write_text(inline(select(source, (rule,))))
    (ops / "device.rs").write_text(inline(device(texts["kernels/src/device.rs"], once, params)))


def checked_traps(llvm, expected):
    # Only terminal Rust assertion and arithmetic panic calls from the pinned
    # compiler are replaced. A trap cannot publish a successful row.
    symbol = r"_RNvNt(?:Nt)?CsaHfKWZq67oM_4core9panicking"
    reason = r"(?:5panic|11panic_const24panic_const_(?:add|sub|mul|shl)_overflow)"
    call = r"^  tail call void @" + symbol + reason + r"\(ptr [^\n]*\) #\d+(?:, !noalias !\d+)?\n  unreachable$"
    llvm, count = re.subn(call, "  call void @llvm.trap()\n  unreachable", llvm, flags=re.M)
    if count != expected:
        raise ValueError("blocos de falha incompatíveis")
    return llvm + "\ndeclare void @llvm.trap() cold noreturn nounwind\n"


def traps(llvm, name):
    counts = {"history": 14, "geography": 54, "resident": 78, "planning": 15,
              "production": 1, "encounter": 53, "trade": 2}
    llvm = checked_traps(llvm, counts.get(name))
    # AIR 2.9 cannot express these range hints. Keep the clamps themselves.
    if name == "trade":
        llvm = llvm.replace("range(i32 -10000, 10001) i32 @llvm.smin.i32", "i32 @llvm.smin.i32")
    llvm = llvm.replace("@llvm.smax.i64(i64 range(i64 -2177280000, 906912001) ",
                        "@llvm.smax.i64(i64 ")
    llvm = llvm.replace("range(i64 0, 36000001) i64 @llvm.umin.i64", "i64 @llvm.umin.i64")
    return llvm
