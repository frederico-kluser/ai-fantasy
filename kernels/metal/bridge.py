"""Narrow adapter from pinned Rust LLVM IR to the typed pointers of AIR 2.9.

Only the reviewed single-function modules are admitted. Recheck their
IR and device vectors before updating a fingerprint or adding another entry.
"""

import hashlib
import re
from pathlib import Path

import history_bridge
import society_bridge
import village_bridge

ROOT = Path(__file__).resolve().parents[2]
SOURCES = {
    **society_bridge.SOURCES,
    "kernels/metal/village.rs.in": "a421091094b69acea58bfd834d86b349caac5c22dabf3354806ca2f292f2c091",
    "kernels/src/village/calendar.rs": "4a6e94a027e19407af33e3b8c31b1e89ece5007f4027829dd4a1bbc5ad477099",
    "kernels/src/village/contacts.rs": "9e8b8f474ae0b3c56c953b1134ab29af1aa276a438b12fece0b36cb1b78d2125",
    "kernels/src/village/foundation.rs": "2e24f18bb7f2a4d35de86c8cd2f5c63a4bf141c76ba283496cd1312c3415d2ef",
    "kernels/src/village/ledger.rs": "4cc9a6142f6611d27314631b601f219e517aaa0177a3d8736b4f94a5deb843f5",
    "kernels/src/village/memory.rs": "086ca64c76e013e305c9096a9fe573b24d7063d56e9d26bb50c5511db1b11158",
    "kernels/src/village/mod.rs": "27d1df3055ee5e93b2d4453b6345642fb9a1c89f006edcf3d7a8a057c7ce2492",
    "kernels/src/village/resume.rs": "3e7a58ed24d447f59836540483cf6f7f8a633a46c17f62c014c71602e4d27c64",
    "kernels/probe/dispatch.rs": "c382d158dca6a153cdcb5d7eefa05a3d11dd355dfc8c3a7c8e9a72ad4993654a",
    "kernels/memory/mod.rs": "14fbf15ba18f858cb3a760c1b9082307084cc824dd6d8bc16eca7654a7def92f",
    "crates/schema/src/memory.rs": "8cbde83839e4eba0305ae56419c47dadf371b651dd7b068b94357f42eb1c041f",
    "kernels/src/draws.rs": "14ef5c661573aed54641838602654f0a3f53fe637c47b9103828dae8733da2d3",
    "kernels/metal/draws.rs": "559b78f02c1be48a26e5bf0f0b4364343ffd21594c91db73a5852be206e9f4ea",
    "kernels/metal/abi.ll.in": "56b1dbe6c272f40f123c0be918e72f7bdc4d35fd3781325495c1e6d1e15e2606",
    "kernels/metal/history.rs.in": "1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1",
    "kernels/src/device.rs": "a0cc81b9680fb5407d3270e4e5bbb974ee0a3b154741586d2222076238b2aeb9",
    "kernels/src/rules.rs": "4778f52b4618fc92bd2b8a881a1f0dcb5b23b8344c34bcce7b6fa75d023f0120",
    "kernels/src/history/mod.rs": "8e3eb8d640a6b34983dd180248b6f78f05448925989285ad161d57dfee3fb95b",
    "kernels/src/history/bridge.rs": "d70207b00d58447a2753ab6b1f2d6eb082ea909a5753b93d5608e0e2fdae7780",
    "kernels/src/history/identity.rs": "d35ec9aaaa3ac978f128c2a30c334ed52277574d4719bb7df8a4f977ff379c83",
    "kernels/src/history/random.rs": "d6f4e8eff14e33a28f7fe6d5ea2fd7b1fa6efdd0c9ccdf4b2c3e1298b04eddc7",
    "kernels/src/history/reconstruct.rs": "e2964383f6470e679fa94eccd5d6a0ddba0eb352dc0c8d50a71033f193106cc0",
    "kernels/src/history/calendar.rs": "5b272845c6d6c2459654a977d5273a04f7940340eb71c5bf27c2dc21b6753379",
    "kernels/src/history/timeline.rs": "3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513",
    "kernels/src/history/geography.rs": "4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27",
    "kernels/src/history/occupation.rs": "79a8dd2d77677a990d8b5e198eaa1205f16b82694357e595dbfa03b8e29744e5",
    "kernels/src/history/planning.rs": "15b3cfc983f1574544137db6e5a120559a863f874da9fd2ba3830ac59c338baa",
    "kernels/src/history/walk.rs": "dd8dad59a2542c743ea59f99dac13842d6af74de7f0f4450b6becd7eeaf5abe2",
    "kernels/src/history/encounter.rs": "0ebcf2d4a9e7c220218a43c447770940da4252280e15bb538388bf5f878607d9",
    "kernels/src/history/production.rs": "7a0c907724185f9694404e8cadce834afcc1e921cf091030e096ae948b8a83b2",
    "kernels/src/history/trade.rs": "27ce33d6eeed6e823eade0a7c9f8113142ea1493e0a73463243b3ec7a7c3c35a",
    "kernels/src/history/resident.rs": "9de3b56a642456dad66a005ed939320caa98d61c928d49715fe5ec5527d17f34",
    "kernels/src/history/stages.rs": "ef97b869028769f986df36e4cf263c19bbaf34894bc2f9ae9d26400a00666d93",
    "crates/schema/src/batch.rs": "87b9c1894a0aca78f7ee0b04a78b77ffd81e91f1fbebd657d22fc2999800d0fd",
    "crates/schema/src/program.rs": "391c20750f00d6379f48ff64b27cfd6f519dc35fb4542aa72a86bb4ad6f494c0",
    "crates/schema/src/rule.rs": "2a0a13acc04f495098f519a2e820048c03a357f321727ede808c37480176070c",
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
    history_bridge.stage(path, texts, once, PARAMS)
    society_bridge.stage(path, texts, once)
    village_bridge.stage(path, texts, once, PARAMS)
    return texts["kernels/metal/abi.ll.in"]


def stride(match):
    # A Rust GEP over [N x i8] advances N bytes for each array element.
    out, bounds, size, base, index = match.groups()
    # LLVM numeric IDs cannot carry a suffix, so name those temporaries.
    scaled = "%scaled." + out[1:] if out[1:].isdigit() else out + ".scaled"
    return (f"  {scaled} = mul i64 {index}, {size}\n"
            f"  {out} = getelementptr{bounds} i8, {DEVICE} {base}, i64 {scaled}")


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
    # The publication kernel merges addresses within the same device frame.
    body = body.replace(" = phi ptr [", " = phi " + DEVICE + " [")
    gep = r"  (%[\w.]+) = getelementptr( inbounds|) \[([248]) x i8\], ptr (%[\w.]+), i64 ([^\n]+)"
    body = re.sub(gep, stride, body)
    access = r"  (.*?(?:load|store) volatile )(i[0-9]+)(.*?, )ptr (%[\w.]+),"
    return re.sub(access, cast, body)


def society_ir(llvm, name):
    llvm = history_bridge.checked_traps(llvm, society_bridge.PROGRAMS[name][1])
    llvm = llvm.replace("@llvm.umin.i32(i32 range(i32 0, 65) ", "@llvm.umin.i32(i32 ")
    # AIR 2.9 has no range attributes. Keep both operands and the clamp.
    if name == "parameters":
        llvm = llvm.replace("range(i32 0, 36000001) i32 @llvm.umin.i32", "i32 @llvm.umin.i32")
        llvm = llvm.replace("@llvm.umin.i32(i32 range(i32 0, 36000001) ", "@llvm.umin.i32(i32 ")
    if name == "quality":
        llvm = llvm.replace("range(i32 0, 10001) i32 @llvm.umin.i32(", "i32 @llvm.umin.i32(")
    return llvm


def lower(llvm, entry, metadata, name="history"):
    if llvm.count("define ") != 1 or f"define void @{entry}(" not in llvm:
        raise ValueError("símbolo Rust inesperado")
    if entry == "hc_history_v1":
        llvm = history_bridge.traps(llvm, name)
    if entry == "hc_society_v1":
        llvm = society_ir(llvm, name)
    cooperative = entry in ("hc_village_v1", "hc_advance_v1")
    if cooperative:
        llvm = village_bridge.barriers(llvm, entry)
    body = llvm.split("\nstart:\n", 1)[1].split("\n}", 1)[0]
    # AIR uses older LLVM syntax. Drop only optimizer hints and branch weights.
    body = re.sub(r", !(?:noalias|prof|llvm\.loop) !\d+", "", body)
    body = re.sub(r"\b(?:nneg|disjoint|samesign) ", "", body)
    body = body.replace("inbounds nuw", "inbounds")
    body = body.replace("range(i64 0, 65) i64 @llvm.ctpop", "i64 @llvm.ctpop")
    body = re.sub(r"trunc (?:nuw |nsw )+", "trunc ", body)
    body = device_pointers(body)
    # A register suffix such as %_0.i.i128 is not an i128 type.
    checked = body.replace("@air.wg.barrier(", "(") if cooperative else body
    if re.search(r"\b(?:ptr|(?<!\.)i128|alloca|invoke|asm)\b|@(?!llvm\.)", checked):
        raise ValueError("instrução fora do subconjunto de AIR")
    declarations = [line.split(" #")[0] for line in llvm.splitlines()
                    if line.startswith("declare ") and "@llvm." in line]
    if cooperative:
        declarations.append("declare void @air.wg.barrier(i32, i32, i32) convergent nounwind")
    target, attrs = metadata.split("\n\n", 1)
    output = [target, ABI + body, "}", *declarations, attrs]
    return "\n".join(output).replace("__ENTRY__", entry)
