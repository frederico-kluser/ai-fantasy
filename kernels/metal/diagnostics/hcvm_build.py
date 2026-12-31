"""Patch only a disposable HCVM workspace. Keep the native admission plan."""
import hashlib
import shutil
from collect import change, command, copy_sources
from trace_hcvm import ORIGINAL

# Rust source, LLVM IR, and offline-validated metallib of the diagnostic copy.
IDENTITY = ("b7559460e4d96dbaaabd1e91bfe6a65ae79b9564781c35fc671d575b6e296aec",
            "3357b76344912b9dcf9a573db2b8e6ae77d31b73b4cf25290f09560acd84dce3",
            "bcf8dcb97c035fa4245d02b71ab238eda35fe841c098b6d3fb3b79754afd6928")


def kernel(root):
    module = root / "kernels/memory/mod.rs"
    if hashlib.sha256(module.read_bytes()).hexdigest() != ORIGINAL[0]:
        raise ValueError("fonte HCVM divergente")
    text = module.read_text()
    before = text.index("    fn load<T: Copy>")
    after = text.index("    fn fact(", before)
    lane = (root / "kernels/metal/diagnostics/hcvm_lane.rs.in").read_text()
    change(module, text[before:after], "}\n" + lane + "\nimpl Lane {\n")
    change(module, "    let lane = Lane {", """    // SAFETY: eight-byte guard before the initialized root.
    let root = unsafe { root.add(2) };
    let lane = Lane {""")
    change(module, "        self.store(SCRATCH, mixed ^ self.owner);",
           """        self.challenge();
        self.store(SCRATCH, mixed ^ self.owner);
        self.repeat(mixed ^ self.owner);""")
    for method in ("fact", "record", "step"):
        signature = f"    fn {method}("
        change(module, signature, "    #[inline(always)]\n" + signature)
    metal = root / "kernels/metal"
    change(metal / "bridge.py", ORIGINAL[0], IDENTITY[0])
    change(metal / "build.py", ORIGINAL[1], IDENTITY[1])
    change(metal / "build.py", ORIGINAL[2], IDENTITY[2])


def indirect(file):
    change(file, "use super::{", "use super::super::hcvm;\nuse super::{")
    change(file, "fn addresses(probe: Probe, ranges: Ranges)",
           "fn addresses(probe: Probe, ranges: Ranges, rows: u32)")
    change(file, "let region = extent(base, len, probe.bytes(i))?;",
           "let region = extent(base, len, hcvm::physical(i, rows, probe.bytes(i)))?;")
    change(file, "addresses(probe, ranges)?;", "addresses(probe, ranges, rows)?;")
    change(file, "if header != expected {", "if header != hcvm::shift(expected)? {")
    change(file, "root.header()?", "root.header(rows)?")
    change(file, "fn header(&self)", "fn header(&self, rows: u32)")
    change(file, "self.len != size_of::<Header>()", "self.len != hcvm::physical(0, rows, size_of::<Header>())")
    change(file, "ptr::read_unaligned(data.cast::<Header>())",
           "ptr::read_unaligned(data.cast::<u8>().add(8).cast::<Header>())")


def reservation(file):
    change(file, "let reserved = line.reserved();",
           """let requested = hcvm::physical(i, self.rows, requested);
            let reserved = requested.next_multiple_of(16384) as u64;""")
    change(file, "let buffer = device.reserve(requested)?;",
           """let mut buffer = device.reserve(requested)?;
            // SAFETY: unique new buffer before the first encoding.
            hcvm::init(i, self.rows, unsafe { buffer.contents()? })?;""")
    change(file, "bytes.copy_from_slice(root.map(", "bytes.copy_from_slice(hcvm::shift(root)?.map(")
    change(file, "let mut pending = PENDING", "trial.instrumented_price()?;\n    let mut pending = PENDING")
    change(file, '"upload" => self.mapped(slot::PUBLISHED)?.copy_from_slice(staging),',
           '"upload" => hcvm::upload(self.rows, self.mapped(slot::PUBLISHED)?, staging)?,')


def validation(file):
    change(file, "permutation(self.mapped(slot::INDEX)?, rows)",
           "permutation(&self.logical(slot::INDEX)?, rows)")
    change(file, "verify_next(self.mapped(slot::NEXT)?)", "verify_next(&self.logical(slot::NEXT)?)")
    change(file, "verify_published(self.mapped(slot)?)", "verify_published(&self.logical(slot)?)")
    change(file, "untouched(self.mapped(slot::QUEUE)?)", "untouched(&self.logical(slot::QUEUE)?)")
    change(file, "let start = span.offset as usize;", "let start = span.offset as usize + 24;")
    change(file, "!= Some(&*b)", "!= Some(&b[8..b.len() - 8])")
    change(file, "self.mapped(slot::ROOT)?.copy_from_slice(&header);", """let fault = if op == Operation::Step { self.fault } else { 0 };
        hcvm::start(self.mapped(slot::ROOT)?, &header, fault);""")
    change(file, """if self.mapped(slot::ROOT)? != header {
            return Err(Error::Verification);
        }
        self.verify(op)?;""", "self.inspect(&header, op, fault)?;")
    change(file, "    probe: Probe,", "    fault: u32,\n    probe: Probe,")
    change(file, "            probe,", "            fault: selector(reader, rows)?,\n            probe,")
    change(file, "    Ok(name)", """    if trial.fault != 0 {
        permit(5)?;
        eprintln!("Metal hcvm rejected fault={} row=256 width={width}", trial.fault);
        return Err(Error::Verification);
    }
    Ok(name)""")


def prepare(root):
    copy_sources(root)
    kernel(root)
    metal = root / "crates/driver/src/device/metal"
    runtime = metal / "runtime"
    files = root / "kernels/metal/diagnostics"
    change(metal / "worker.rs", "    let mut input = vec![0; request(cmd)?];",
           """    if !matches!(job, 8 | 9) {
        return Err(Error::Input);
    }
    let mut input = vec![0; request(cmd)?];""")
    change(metal / "runtime.rs", "mod ffi;", "mod ffi;\nmod hcvm;")
    shutil.copy(files / "hcvm_bounds.rs", runtime / "hcvm.rs")
    indirect(runtime / "ffi/indirect.rs")
    pricing = runtime / "pricing.rs"
    change(pricing, "use super::Error;", "use super::{Error, hcvm};")
    reservation(pricing)
    validation(pricing)
    with pricing.open("a") as stream:
        stream.write((files / "hcvm_adapter.rs.in").read_text())


def build(root, out):
    prepare(root)
    command(root, "cargo", "build", "--target-dir", "target", "--release", "--frozen",
            "-j", "1", "-p", "hermeneutic-driver", "--bin", "hc-guard")
    guard = root / "target/release/hc-guard"
    libraries = list((root / "target/release/build").rglob("memory.metallib"))
    executable = guard.read_bytes()
    if len(libraries) != 1 or hashlib.sha256(libraries[0].read_bytes()).hexdigest() != IDENTITY[2]:
        raise ValueError("identidade HCVM")
    if executable.count(libraries[0].read_bytes()) != 1:
        raise ValueError("biblioteca ausente ou duplicada")
    with (out / "identities.txt").open("x") as stream:
        print("bounds", *IDENTITY, hashlib.sha256(executable).hexdigest(), file=stream)
    return guard
