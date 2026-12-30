"""Narrow adapter from pinned Rust LLVM IR to the typed pointers of AIR 2.9.

Only the three reviewed single-function modules are admitted. Recheck their
IR and device vectors before updating a fingerprint or adding another entry.
"""

import hashlib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCES = {
    "kernels/probe/dispatch.rs": "c382d158dca6a153cdcb5d7eefa05a3d11dd355dfc8c3a7c8e9a72ad4993654a",
    "kernels/memory/mod.rs": "8cac19cef31203ea488d286b2add1ee101e53790b3c368a4ab2af2d11050acbc",
    "crates/schema/src/memory.rs": "8cbde83839e4eba0305ae56419c47dadf371b651dd7b068b94357f42eb1c041f",
    "kernels/src/draws.rs": "14ef5c661573aed54641838602654f0a3f53fe637c47b9103828dae8733da2d3",
    "kernels/metal/draws.rs": "559b78f02c1be48a26e5bf0f0b4364343ffd21594c91db73a5852be206e9f4ea",
    "kernels/metal/abi.ll.in": "56b1dbe6c272f40f123c0be918e72f7bdc4d35fd3781325495c1e6d1e15e2606",
}

# Target-specific names and metadata never enter device data.
PARAMS = "grid:u32,width:u32,group:u32,lane:u32"
DEVICE = "i8 addrspace(1)*"
ABI = """define void @__ENTRY__(i32 addrspace(1)* %frame, i32 addrspace(2)* %n,
    i32 %grid, i32 %width, i32 %group, i32 %lane) nounwind {
start:
  %base = bitcast i32 addrspace(1)* %frame to i8 addrspace(1)*
  %count = load i32, i32 addrspace(2)* %n, align 4
"""


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verified(data, expected, label):
    if digest(data) != expected:
        raise ValueError(f"identidade divergente em {label} ({digest(data)})")
    return data.decode("utf-8")


def once(text, pattern, replacement):
    result, count = re.subn(pattern, replacement, text, flags=re.DOTALL)
    if count != 1:
        raise ValueError("interface Rust inesperada")
    return result


def comparison(match):
    # Rust optimizes [u32; 4] equality into i128, unsupported on this target.
    # Keep the four ordered volatile reads and compare corresponding words.
    left, right = (part.split(", ") for part in match.groups())
    if len(left) != 4 or len(right) != 4:
        raise ValueError("comparação de cabeçalho incompatível")
    return " & ".join(f"({a} == {b})" for a, b in zip(left, right))


def adapt_probes(name, source):
    source = once(source, r"use core::arch::nvptx::[^;]+;", "#![no_std]")
    source = once(source, 'extern "ptx-kernel"', 'extern "C"')
    source = once(source, r", count: u32\) \{", ", count: u32," + PARAMS + ") {")
    registers = r"let \(grid, width, block, lane\) = unsafe \{.*?\n    \};"
    if name == "dispatch":
        return once(source, registers, "let block = group;")
    source = once(source, registers, "")
    source = once(source, r"position\(count\)", "position(count,grid,width,group,lane)")
    position = "fn position(rows:u32," + PARAMS.replace("group", "block") + ")"
    source = once(source, r"fn position\(rows: u32\)", position)
    source = once(source, r"\[(self.word\(0\), [^]]+)\]\s+== \[(MAGIC, [^]]+)\]", comparison)
    return source + '\nmod hermeneutic_schema { #[path="schema.rs"] pub mod memory; }\n'


def stage(path):
    texts = {p: verified((ROOT / p).read_bytes(), h, p) for p, h in SOURCES.items()}
    for name, filename in (("dispatch", "probe/dispatch.rs"), ("memory", "memory/mod.rs")):
        code = adapt_probes(name, texts["kernels/" + filename])
        (path / (name + ".rs")).write_text(code)
    schema = path / "hermeneutic_schema"
    schema.mkdir()
    (schema / "schema.rs").write_text(texts["crates/schema/src/memory.rs"])
    (path / "shared.rs").write_text(texts["kernels/src/draws.rs"])
    draws = once(texts["kernels/metal/draws.rs"], r"\.\./src/draws\.rs", "shared.rs")
    (path / "draws.rs").write_text(draws)
    return texts["kernels/metal/abi.ll.in"]


def stride(match):
    # A Rust GEP over [N x i8] advances N bytes for each array element.
    out, size, base, index = match.groups()
    return (f"  {out}.scaled = mul i64 {index}, {size}\n"
            f"  {out} = getelementptr inbounds i8, {DEVICE} {base}, i64 {out}.scaled")


def cast(match):
    op, kind, operand, address = match.groups()
    instruction = f"  {op}{kind}{operand}"
    if kind == "i8":
        return f"{instruction}{DEVICE} {address},"
    name = f"%devptr{match.start()}"
    pointer = f"{kind} addrspace(1)*"
    return (f"  {name} = bitcast {DEVICE} {address} to {pointer}\n"
            f"{instruction}{pointer} {name},")


def device_pointers(body):
    body = body.replace("%frame", "%base").replace("%root", "%base")
    body = body.replace("to ptr", "to " + DEVICE).replace("i8, ptr", "i8, " + DEVICE)
    gep = r"  (%[\w.]+) = getelementptr inbounds \[([248]) x i8\], ptr (%[\w.]+), i64 ([^\n]+)"
    body = re.sub(gep, stride, body)
    access = r"  (.*?(?:load|store) volatile )(i[0-9]+)(.*?, )ptr (%[\w.]+),"
    return re.sub(access, cast, body)


def lower(llvm, entry, metadata):
    if llvm.count("define ") != 1 or f"define void @{entry}(" not in llvm:
        raise ValueError("símbolo Rust inesperado")
    body = llvm.split("\nstart:\n", 1)[1].split("\n}", 1)[0]
    # AIR uses older LLVM syntax. Drop only optimizer hints and branch weights.
    body = re.sub(r", !(?:noalias|prof) !\d+", "", body)
    body = re.sub(r"\b(?:nneg|disjoint|samesign) ", "", body)
    body = body.replace("inbounds nuw", "inbounds")
    body = re.sub(r"trunc (?:nuw |nsw )+", "trunc ", body)
    body = device_pointers(body)
    if re.search(r"\b(?:ptr|i128|alloca|invoke|asm)\b|@(?!llvm\.)", body):
        raise ValueError("instrução fora do subconjunto de AIR")
    declarations = [line.split(" #")[0] for line in llvm.splitlines()
                    if line.startswith("declare ") and "@llvm." in line]
    target, attrs = metadata.split("\n\n", 1)
    output = [target, ABI + body, "}", *declarations, attrs]
    return "\n".join(output).replace("__ENTRY__", entry)
