"""Capture writes in a private, bounded HCVM build for VRM-08."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from collect import REJECTION, WIDTHS, change, command, copy_sources, instrumentation

ORIGINAL = ("14fbf15ba18f858cb3a760c1b9082307084cc824dd6d8bc16eca7654a7def92f",
            "3eed79057fbdae97c1b14f81822ea19485f4e9eebf1719601a4b877ed202915c",
            "3d6568edd68c33e016f0b2f84509ddccb18f428e0b2168c1664f6216f898e50e")
CONTROLS = """
normal b0397e865035fbc6dffa96c9df257a6777fbebaeaeb3e10636abe84bfc1ba731 bbc39ce607dd53469d552ad2fcef13d137b4bb8e64b5ab546fd7cf721a6f9ad3 f1628ec81a4618875ba71bbef75ddaa575974d4739755154804000a6d8d359ca
duplicate c01e3e152fc193d0c50677a7a6bd245f3938ed99bc1ac827b52839d696478052 783476b0ae4111f7afedd8a096826044c22c6538007a845fa354b1d2b088a3d3 75d0738d6258fb97ff56b8434455456bdafb309ed1add9f7186126cfe59c0485
"""

BANNER = (r"[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3} "
          r"hc-guard\[[0-9]+:[0-9]+\] Metal GPU Validation Enabled")
FIELDS = {
    "supervisor": "grant rss available elapsed_us",
    "context": "context baseline recommended max pipeline queue",
    "buffer": "buffer requested allocated reserved",
    "phase": "phase price live delta current host_price staging",
}


def counters(text):
    lines = []
    values = {key: [] for key in FIELDS}
    for line in text.splitlines():
        kind = line.split(" ", 2)[1].split("=")[0] if line.startswith("Metal ") else ""
        if kind not in FIELDS:
            lines.append(line)
            continue
        keys = FIELDS[kind].split()
        fields = [key + ("=([a-z]+)" if key in ("phase", "buffer") else "=([0-9]+)") for key in keys]
        prefix = "Metal supervisor " if kind == "supervisor" else "Metal "
        match = re.fullmatch(prefix + " ".join(fields), line)
        if not match:
            return [], None
        values[kind].append(match.groups())
    return lines, values


def measured(data, reader, fault):
    phases = ["upload", "index", "step", "publish", "download"]
    buffers = ["root", "published", "index", "next", "scratch"] + ["queue"] * reader
    grants = [1, 2, 3, 90, 4, 6, 91, 7, 8] + [9] * reader + [10, 92] + [11] * reader + [93, 94, 5]
    if fault:
        phases, buffers, grants = phases[:1], buffers[:3], grants[:6] + [5]
    if data is None or len(data["context"]) != 1:
        return None
    if [item[0] for item in data["phase"]] != phases:
        return None
    if [item[0] for item in data["buffer"]] != buffers:
        return None
    if [item[0] for item in data["supervisor"]] != list(map(str, grants)):
        return None
    return data["context"][0][1]


def valid(rows, width, reader, text):
    lines, data = counters(text)
    baseline = measured(data, reader, False)
    if baseline is None or not lines or not re.fullmatch(BANNER, lines[0]):
        return False
    checks = [f"Metal shader_validation=enabled entry=hc_memory_v1 width={width}"]
    for op, count in enumerate([1, 4, 3][:2 + reader], 1):
        checks.append(f"Metal stores op={op} rows={rows} width={width} marks={rows * count}")
    checks.append(f"Metal device=Apple M1 job={8 + reader} rows={rows} width={width}")
    released = f"Metal released=1 launches={2 + reader} after={baseline}"
    return (lines[1:-2] == checks[:-1] and lines[-1] == checks[-1]
            and re.fullmatch(released, lines[-2]) is not None)


def kernel(root, name, source, llvm, library):
    metal = root / "kernels/metal"
    module = root / "kernels/memory/mod.rs"
    text = module.read_text()
    before = text.index("    fn store<T: Copy>")
    after = text.index("    fn fact(", before)
    change(module, text[before:after], (metal / "diagnostics/store.rs.in").read_text())
    if name == "duplicate":
        # The isolated worker stops at the rejected index. Finish the RSS
        # handshake while it is still alive, even though the job must fail.
        change(root / "crates/driver/src/device/metal/supervisor.rs",
               "9 => Some(&[1, 2, 3, 90, 4, 6, 91, 7, 8, 9, 10, 92, 11, 93, 94, 5]),",
               "9 => Some(&[1, 2, 3, 90, 4, 6, 5]),")
        change(module, "=> lane.store(INDEX, count - 1 - row),",
               "=> { lane.store(INDEX, count - 1 - row); lane.store(INDEX, count - 1 - row); },")
    change(metal / "bridge.py", ORIGINAL[0], source)
    change(metal / "build.py", ORIGINAL[1], llvm)
    change(metal / "build.py", ORIGINAL[2], library)
    # The tracing build alone converts the destination to a scalar for comparison.
    change(metal / "bridge.py", "body = device_pointers(body)",
           'body = device_pointers(body.replace("ptrtoint ptr ", "ptrtoint " + DEVICE + " "))')


def bind(root):
    driver = root / "crates/driver/src/device"
    metal = driver / "metal"
    runtime = metal / "runtime"
    frame = runtime / "pricing.rs"
    # Outside this exact request the diagnostic root would not be available.
    change(metal / "worker.rs", "    let mut input = vec![0; request(cmd)?];",
           """    if !matches!(job, 8 | 9) || !(1..=257).contains(&rows) {
        return Err(Error::Input);
    }
    let mut input = vec![0; request(cmd)?];""")
    change(root / "crates/memory/src/probe.rs", "ROOT_WORDS: u64 = 28;",
           "ROOT_WORDS: u64 = 28 + 257 * 11 * 6;")
    change(driver / "probe/memory.rs", "ROOT => 4 * wire::WORDS,",
           "ROOT => 4 * wire::WORDS + 257 * 11 * 24,")
    change(runtime / "ffi/indirect.rs", "self.len != size_of::<Header>()",
           "self.len != size_of::<Header>() + 257 * 11 * 24")
    change(frame, "use super::Error;", "mod stores;\nuse super::Error;")
    store = root / "kernels/metal/diagnostics/stores.rs"
    (runtime / "pricing/stores.rs").write_bytes(store.read_bytes())
    change(frame, "self.mapped(slot::ROOT)?.copy_from_slice(&header);",
           """let root = self.mapped(slot::ROOT)?;
        root.fill(0xd3);
        root[..header.len()].copy_from_slice(&header);""")
    change(frame, """if self.mapped(slot::ROOT)? != header {
            return Err(Error::Verification);
        }""", """{
        let (rows, width, op) = (self.rows, self.width, op as u32);
        let frame = self.mapped(slot::ROOT)?;
        let marks = stores::inspect(frame, &header, rows, width, op)
            .map_err(|()| {
                if stores::duplicate_index(frame, &header, rows, width, op) && permit(5).is_ok() {
                    eprintln!("Metal stores rejected op={op} rows={rows} width={width} duplicate=257");
                }
                Error::Verification
            })?;
        eprintln!("Metal stores op={op} rows={rows} width={width} marks={marks}");
        }""")


def build(root, record, out):
    copy_sources(root)
    name, source, llvm, lib = record.split()
    kernel(root, name, source, llvm, lib)
    bind(root)
    command(root, "cargo", "build", "--target-dir", "target", "--release", "--frozen",
            "-p", "hermeneutic-driver", "--bin", "hc-guard")
    guard = root / "target/release/hc-guard"
    libraries = list((root / "target/release/build").rglob("memory.metallib"))
    executable = guard.read_bytes()
    if len(libraries) != 1 or hashlib.sha256(libraries[0].read_bytes()).hexdigest() != lib:
        raise ValueError("identidade HCVM")
    if executable.count(libraries[0].read_bytes()) != 1:
        raise ValueError("biblioteca ausente ou duplicada")
    with (out / "identities.txt").open("a") as stream:
        print(record, hashlib.sha256(executable).hexdigest(), file=stream)
    return guard


def trial(guard, out, tag, args):
    call = subprocess.run([guard, "metal-memory", *args], env=instrumentation(),
                          cwd=guard.parent, capture_output=True, text=True, timeout=15)
    (out / f"{tag}.log").write_text(call.stderr + call.stdout)
    with (out / "status.txt").open("a") as stream:
        print(tag, call.returncode, file=stream)
    if call.stdout:
        raise ValueError(tag)
    return call.returncode, call.stderr


def positive(guard, out):
    for width in WIDTHS:
        for count in (1, 31, 32, 33, 257):
            tag = f"read-{count}-{width}"
            status, text = trial(guard, out, tag, [str(count), str(width), "--reader"])
            if status or not valid(count, width, True, text):
                raise ValueError(tag)
        tag = f"step-257-{width}"
        status, text = trial(guard, out, tag, ["257", str(width)])
        if status or not valid(257, width, False, text):
            raise ValueError(tag)


def duplicate(width, text):
    lines, data = counters(text)
    if measured(data, True, True) is None:
        return False
    expected = [f"Metal shader_validation=enabled entry=hc_memory_v1 width={width}",
                f"Metal stores rejected op=1 rows=257 width={width} duplicate=257",
                REJECTION, REJECTION.replace("Verification", "Dispatch")]
    return len(lines) == 5 and re.fullmatch(BANNER, lines[0]) is not None and lines[1:] == expected


def negative(guard, out):
    for width in WIDTHS:
        tag = f"duplicate-257-{width}"
        status, text = trial(guard, out, tag, ["257", str(width), "--reader"])
        if status != 1 or not duplicate(width, text):
            raise ValueError(tag)


def main():
    if sys.platform != "darwin" or len(sys.argv) != 2:
        raise ValueError("esperado um diretório novo no macOS")
    out = Path(sys.argv[1]).resolve()
    out.mkdir(mode=0o700)
    for record in CONTROLS.strip().splitlines():
        with tempfile.TemporaryDirectory() as directory:
            guard = build(Path(directory), record, out)
            check = negative if record.startswith("duplicate ") else positive
            check(guard, out)
    print("HCVM · 18 execuções supervisionadas e três escritas duplicadas recusadas")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve os registros e confira a primeira divergência")
