"""Instrument fixed Metal ownership calls in a new private copy."""
import re
import shutil

from collect import change, copy_sources

# Rust paths and counts are specific to the reviewed ABI.
BASE = "crates/driver/src/device/metal"
FACTORIES = {
    "newLibraryWithData:error:": "Library",
    "newFunctionWithName:": "Function",
    "newComputePipelineStateWithFunction:error:": "Pipeline",
    "newBufferWithBytes:length:options:": "Bytes",
    "newBufferWithLength:options:": "Length",
    "newCommandQueue": "Queue",
}


def wrap(file, expr, op):
    change(file, expr, f"balance::track({expr}, Op::{op})")


def owners(ffi):
    for call, kind in (("objc_autoreleasePoolPush", "Pool"), ("MTLCreateSystemDefaultDevice", "Device")):
        change(ffi, "unsafe { " + call + "() }",
               "unsafe { balance::track(" + call + "(), Op::Take(Class::" + kind + ")) }")
    wrap(ffi, "dispatch_data_create(bytes.as_ptr(), bytes.len(), null, null)", "Take(Class::Data)")
    wrap(ffi, "objc_retain(raw)", "Take(Class::Command)")
    for call, obj, action in (
        ("dispatch_release", "data", "Dispatch"),
        ("objc_autoreleasePoolPop", "self.0", "Pop"),
        ("objc_release", "self.0", "Release"),
        ("objc_release", "self.raw", "Release"),
    ):
        before = f"{call}({obj})"
        change(ffi, before, f"{before}; balance::record({obj}, Op::{action})")


def commands(ffi):
    end = 'send!(encoder, c"endEncoding" -> ());'
    text = ffi.read_text()
    if text.count(end) != 2:
        raise ValueError("endEncoding")
    ffi.write_text(text.replace(end, end + " balance::record(encoder, Op::End);"))
    call = 'send!(self.raw, c"commit" -> ())'
    change(ffi, call, call + "; balance::record(self.raw, Op::Commit);")
    status = 'unsafe { send!(self.raw, c"status" -> usize) }'
    change(ffi, status, "let status = " + status + """;
        if status == 4 { balance::record(self.raw, Op::Done); }
        status""")


def factories(files):
    seen = []
    for file in files:
        change(file, "use super::{", "use crate::device::metal::balance::{self, Class, Op};\nuse super::{")
        text = file.read_text()
        for call in re.finditer(r'send!\([^,]+,\s*c"(new[^"]+)" -> Id[^;]*?\)', text):
            method = call.group(1)
            # Calls with nested arguments end at the statement terminator.
            expr = text[call.start():text.index(";", call.start())].rstrip(" }")
            wrap(file, expr, f"Take(Class::{FACTORIES[method]})")
            seen.append(method)
        for expr, kind in re.findall(r'(send!\(command.raw,\s*c"(compute|blit)CommandEncoder" -> Id\))', text):
            wrap(file, expr, f"Begin(Class::{kind.title()}, command.raw.addr())")
            seen.append(kind)
    if sorted(seen) != sorted([*FACTORIES, "compute", "compute", "compute", "blit"]):
        raise ValueError("inventory")


def partial(metal):
    change(metal / "supervisor.rs", "9 => Some(&[1, 2, 3, 90,",
           "9 if super::balance::partial() => Some(&[1, 2, 3, 5]),\n        9 => Some(&[1, 2, 3, 90,")
    change(metal / "runtime/pricing.rs", "let buffer = device.reserve(requested)?;",
           """let buffer = device.reserve(requested)?;
            if i == 1 && crate::device::metal::balance::partial() {
                eprintln!("Metal balance partial=2");
                return Err(Error::Allocation);
            }""")


def worker(metal):
    path = metal / "worker.rs"
    change(path, "pub fn serve() -> Result<(), Error> {", """pub fn serve() -> Result<(), Error> {
    let outcome = observed();
    super::balance::finish(false)?;
    if super::balance::partial() && outcome == Err(Error::Allocation) {
        permit(5)?;
    }
    outcome
}

fn observed() -> Result<(), Error> {""")
    change(path, "let mut input = vec![0; request(cmd)?];",
           "super::balance::start(cmd);\n    let mut input = vec![0; request(cmd)?];")
    change(path, "notify(HELD)?;", "super::balance::finish(true)?;\n        notify(HELD)?;")


def isolate(root):
    copy_sources(root)
    metal = root / BASE
    for name in ("balance_book.rs", "balance_hook.rs"):
        shutil.copy(root / "kernels/metal/diagnostics" / name, metal / name)
    change(metal / "mod.rs", "mod supervisor;", 'mod supervisor;\n#[path = "balance_hook.rs"] mod balance;')
    ffi = metal / "runtime/ffi.rs"
    arena = metal / "runtime/ffi/arena.rs"
    factories([ffi, arena, metal / "runtime/ffi/indirect.rs"])
    wrap(arena, "objc_retain(queue.handle.0)", "Take(Class::Retain)")
    owners(ffi)
    commands(ffi)
    worker(metal)
    partial(metal)
