"""Additional M1 diagnostic in a disposable tree, after all FUT-16 release gates."""
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

from suite import HERE, ROOT, demand, git, plan, verify
from collect import change, command, copy_sources
import future_costs as costs
import margins
import probe

SUPERVISOR = 'crates/driver/src/device/metal/supervisor.rs'
CLIENT = 'crates/engine/examples/check_futures.rs'
SAMPLE = '''pub(crate) fn sample<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    f()
}'''
TIMED = '''pub(crate) fn sample<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    eprintln!("FUT begin={_name}");
    let started = std::time::Instant::now();
    let result = f();
    let elapsed = started.elapsed().as_nanos();
    eprintln!("FUT end={_name} elapsed_ns={elapsed}");
    result
}'''
TRANSFER = '''
// One gated command at a time. Read the intervals after joining the I/O thread.
use std::sync::atomic::{AtomicU64, Ordering};
static SEND_NS: AtomicU64 = AtomicU64::new(u64::MAX);
static READ_NS: AtomicU64 = AtomicU64::new(u64::MAX);
'''
LAUNCH = 'fn launch(worker: &Path, cmd: [u32; 3], data: &[u8], limit: usize) -> Result<Vec<u8>, Error> {'
PACK = '    let mut bytes = cmd.map(u32::to_le_bytes).as_flattened().to_vec();'
RETURN = '''    let result = exchange(&mut child, &bytes, limit)?;
    let dispatch = dispatch_start.elapsed().as_nanos();
    let send = SEND_NS.swap(u64::MAX, Ordering::Relaxed);
    let read = READ_NS.swap(u64::MAX, Ordering::Relaxed);
    eprintln!("FUT dispatch_ns={dispatch} gate_ns={gate_ns} copy_ns={copy_ns} send_ns={send} read_ns={read}");
    Ok(result)'''


def patch(client, driver):
    # Preserve every pressure check, grant, worker lifetime and actual I/O call.
    demand(not any(path.resolve().is_relative_to(ROOT) for path in (client, driver)),
           'diagnostics require a disposable copy')
    change(client, SAMPLE, TIMED)
    change(driver, LAUNCH, TRANSFER + LAUNCH + '\n    let dispatch_start = Instant::now();')
    change(driver, '    let _gate = gate()?;', '''    let gate_start = Instant::now();
    let _gate = gate()?;
    let gate_ns = gate_start.elapsed().as_nanos();''')
    change(driver, PACK, '    let copy_start = Instant::now();\n' + PACK)
    change(driver, '    bytes.extend_from_slice(data);', '''    bytes.extend_from_slice(data);
    let copy_ns = copy_start.elapsed().as_nanos();''')
    write = '    tx.write_all(bytes).map_err(|_| Error::Dispatch)?;'
    change(driver, write, write + '''
    SEND_NS.store(start.elapsed().as_nanos() as u64, Ordering::Relaxed);''')
    read = '    rx.read_exact(&mut bytes).map_err(|_| Error::Verification)?;'
    change(driver, read, '    let read_start = Instant::now();\n' + read + '''
    READ_NS.store(read_start.elapsed().as_nanos() as u64, Ordering::Relaxed);''')
    change(driver, '    exchange(&mut child, &bytes, limit)', RETURN)


def build(root, case, manifest):
    margins.await_admission()
    copy_sources(root)
    patch(root / CLIENT, root / SUPERVISOR)
    margins.await_admission()
    command(root, 'cargo', 'build', '--target-dir', 'target', '--release', '--frozen',
            '--jobs', '1', '-p', 'hermeneutic-core', '--example', case.example)
    target = root / 'target/release'
    manifests = list((target/'build').rglob('manifest.json'))
    demand(manifests and all(p.read_bytes() == manifest for p in manifests), 'different manifest')
    return target / 'examples' / case.example


def reviewed(folder, case):
    verify(folder, case)
    for path in (HERE/'measure_futures.py', HERE/'future_costs.py'):
        demand(path.read_text() == git('show', 'HEAD:' + str(path.relative_to(ROOT))),
               'uncommitted diagnostic')
    return costs.reference(folder, case)


def release(logs, case):
    target = Path(os.getenv('CARGO_TARGET_DIR', 'target')).resolve() / 'release'
    worker = target / 'hc-guard'
    plain = target / 'examples' / case.example
    demand(probe.digest(worker) == logs['audit/worker.sha256'].strip(), 'different worker')
    source = logs['probe.log'].splitlines()
    demand('consumer ' + probe.digest(plain) in source, 'different consumer')
    return worker


def execute(out, worker, consumer, logs):
    ids = costs.identity(logs, probe.digest(consumer))
    with (out/'identities.txt').open('x') as file:
        file.write(ids)
    flags = {k: v for k, v in os.environ.items() if not k.startswith(('MTL_', 'HC_'))}
    flags['MTL_SHADER_VALIDATION'] = '0'
    margins.await_admission()
    with (out/'timing.out').open('xb') as data, (out/'timing.err').open('xb') as trace:
        start = time.monotonic_ns()
        code = margins.launch(consumer, worker, flags, data, trace)
        total = time.monotonic_ns() - start
    margins.admit()
    with (out/'run.log').open('x') as file:
        if code != 0:
            file.write(f'timing exit {code} total_ns {total}\n')
            raise ValueError('diagnostic failed')
        file.write(costs.seal(total, ids, (out/'timing.out').read_bytes().decode(),
                              (out/'timing.err').read_bytes().decode()))


def prepare():
    demand(len(sys.argv) == 2 and sys.platform == 'darwin' and platform.machine() == 'arm64',
           'expected a qualification directory on Apple Silicon')
    demand(Path.cwd().resolve() == ROOT, 'run from project root')
    cpu = subprocess.check_output(['sysctl', '-n', 'machdep.cpu.brand_string', 'hw.memsize'],
                                  text=True).splitlines()
    demand(cpu == ['Apple M1', '17179869184'], 'expected Apple M1 with 16 GiB')
    os.umask(0o077)
    os.environ.update(CARGO_NET_OFFLINE='true', CARGO_BUILD_JOBS='1', RUSTUP_AUTO_INSTALL='0',
                      GIT_OPTIONAL_LOCKS='0', GIT_NO_LAZY_FETCH='1', GIT_TERMINAL_PROMPT='0')
    folder = Path(sys.argv[1]).resolve()
    demand(folder.is_dir() and not folder.is_relative_to(ROOT), 'external directory required')
    return folder


def preflight():
    """Check the schedule and transformation anchors without Git, a build or GPU."""
    case = plan('futures')
    groups = costs.schedule(case)
    with tempfile.TemporaryDirectory() as stage:
        client, driver = Path(stage)/'client.rs', Path(stage)/'supervisor.rs'
        client.write_bytes((ROOT / CLIENT).read_bytes())
        driver.write_bytes((ROOT / SUPERVISOR).read_bytes())
        patch(client, driver)
    print(f'preflight=ok groups={len(groups)} dispatches={len(case.jobs)}')
    return case


def main():
    if sys.argv[1:] == ['--check-plan']:
        preflight()
        return
    folder = prepare()
    case = preflight()
    logs = reviewed(folder, case)
    worker = release(logs, case)
    out = folder / 'costs'
    out.mkdir(mode=0o700)
    with tempfile.TemporaryDirectory() as stage:
        consumer = build(Path(stage), case, logs['probe/manifest.json'].encode())
        demand(reviewed(folder, case) == logs, 'changed qualification')
        execute(out, release(logs, case), consumer, logs)
    demand(release(logs, case) == worker and reviewed(folder, case) == logs, 'changed revision')
    costs.process(folder, case, logs)
    print(f'diagnostic=ok dispatches={len(case.jobs)} stdout_equal=1')


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        sys.exit(f'Erro: {exc} — Solução: preserve a tentativa e confira a primeira divergência')
