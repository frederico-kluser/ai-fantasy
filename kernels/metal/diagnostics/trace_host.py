"""Audit Rust allocations and parent resources in disposable, supervised processes."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from host_sessions import memory
from trace_balance import TAKES, machine
from trace_bounds import MAXIMUM
from collect import HERE, REJECTION, WIDTHS, change, command, copy_sources

FAIL = "Metal completion fault=13 drained=1 exposed=0"
COMPACT = "Metal compact loan=1 stable=1 reclaimed=8 stale=2"
GRANTS = [1, 2, 14, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 5]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def accept_heap(line):
    match = re.fullmatch(
        r"Metal heap role=(?:parent|worker) blocks=(\d+) bytes=(\d+) "
        r"frees=(\d+) released=(\d+) cache=([02]) closed=true reaped=true", line)
    if not match:
        return False
    blocks, size, frees, released, cache = map(int, match.groups())
    if cache and 'role=worker ' not in line:
        return False
    return blocks == frees > 0 and size == released > 0


def grants(lines):
    seen = []
    for line in lines:
        if not line.startswith('Metal supervisor grant='):
            continue
        values = dict(item.split('=') for item in line.split()[2:])
        if not 0 < int(values['rss']) <= 4 << 30 or int(values['available']) <= 10 << 30:
            return False
        if int(values['elapsed_us']) >= 10_000_000:
            return False
        seen.append(int(values['grant']))
    return seen == GRANTS


def heaps(lines, workers):
    rows = [line for line in lines if line.startswith('Metal heap ')]
    require(len(rows) == workers + 1 and all(map(accept_heap, rows)), 'allocation ledger')
    require(all('role=worker ' in line for line in rows[:-1]), 'worker ledger')
    require('role=parent ' in rows[-1] and rows[-1] == lines[-1], 'parent ledger')


def paired(lines, expected):
    markers = []
    for i, line in enumerate(lines):
        if line.startswith('Metal heap role=worker '):
            require(i > 0, 'missing device')
            markers.append(lines[i - 1])
    require(markers == expected, 'worker not paired with session')


def devices():
    markers = []
    for width in WIDTHS:
        def device(job, size):
            return f'Metal device=Apple M1 job={job} {size} width={width}'
        markers += [device(1, 'rows=1025'), device(2, 'rows=257')]
        markers += [f'Metal HCPR device=Apple M1 width={width} held=false'] * 2
        markers.append(device(5, 'rows=1'))
        markers.extend(device(6, f'case={case}') for case in TAKES)
        markers.append(device(3, 'rows=1025'))
    return markers


def verify_memory(lines, status, args):
    reader = '--reader' in args
    rows, width = map(int, args[1:3])
    workers = int(0 < rows <= MAXIMUM[reader])
    heaps(lines, workers)
    transcript = [x for x in lines if not x.startswith('Metal heap ')]
    require(memory(transcript, status, rows, width, reader), 'memory session')
    paired(lines, transcript[-1:] if workers else [])


def validate(lines, status, negative):
    heaps(lines, 2 if negative else 63)
    require(status == int(negative), 'status')
    errors = [line for line in lines if line.startswith('Erro:')]
    if negative:
        paired(lines, [devices()[0], REJECTION])
        require(errors == [REJECTION, REJECTION.replace('(Verification)', '(Dispatch)')], 'failure')
        require(lines.count(FAIL) == 1 and lines.count(COMPACT) == 1, 'completion')
        require(grants(lines), 'last grant')
        require(not any('job=2 ' in x or 'Metal ring ' in x for x in lines), 'result exposed')
        return
    paired(lines, devices())
    machine('history', '\n'.join(lines), [])
    require(not errors and FAIL not in lines, 'unplanned failure')
    require(lines.count(COMPACT) == 9, 'active reader')
    require(sum('killed=true' in x for x in lines) == 3, 'forced exit')
    require(sum(x.startswith('Metal pressure ') for x in lines) == 12, 'interruptions')
    require(sum(x.startswith('event=') for x in lines) == 192, 'publication')
    require(sum(x.startswith('Metal capacity width=') for x in lines) == 45, 'capacity')
    require(sum('cancelled=1 returns=1 late_rejected=1' in x for x in lines) == 3, 'ring')


def isolate(root):
    copy_sources(root)
    driver = root / 'crates/driver/src'
    guard = driver / 'bin/hc-guard'
    runtime = driver / 'device/metal/runtime'
    shutil.copy(HERE / 'host_meter.rs', runtime / 'host_meter.rs')
    change(runtime.parent / 'mod.rs', 'mod runtime;',
           'mod runtime;\n#[cfg(target_os = "macos")]\npub use runtime::host_meter::measure as measure_host;')
    change(guard / 'main.rs', 'fn main() -> ExitCode {', '''
fn main() -> ExitCode {
    hermeneutic_driver::device::metal::measure_host(run)
}
fn run() -> ExitCode {''')
    shutil.copy(HERE / 'host_compact.rs', runtime / 'host_compact.rs')
    change(driver / 'device/metal/runtime.rs', 'mod copies;', 'pub(super) mod host_meter;\nmod host_compact;\nmod copies;')
    change(runtime / 'copies.rs', 'unsafe { self.host[slot].sample() }.map_err(|_| -1)',
           'super::host_compact::check(&self.host[slot])')
    change(runtime / 'copies.rs', '        self.flights.finish(slot)', '''        if self.stage == 13 && std::env::var_os("HC_LAB_FAIL_COMPLETION").is_some() {
            eprintln!("Metal completion fault=13 drained=1 exposed=0");
            worker::permit(5)?;
            return Err(Error::Verification);
        }
        self.flights.finish(slot)''')


def build(root, out):
    isolate(root)
    command(root, "cargo", "build", "--target-dir", "target", "--release", "--frozen",
            "-p", "hermeneutic-driver", "--bin", "hc-guard")
    guard = root / 'target/release/hc-guard'
    lib, = (root / 'target/release/build').rglob('memory.metallib')
    require(guard.read_bytes().count(lib.read_bytes()) == 1, 'embedded library')
    with (out / 'identity.txt').open('x') as report:
        for path in [guard, lib]:
            print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name, file=report)
    return guard


def ready():
    def read(key):
        return int(subprocess.check_output(['sysctl', '-n', 'kern.memorystatus_' + key]))
    free, pressure = read('level'), read('vm_pressure_level')
    print(f'free={free} pressure={pressure}', flush=True)
    require(free >= 66 and pressure == 1, 'memory pressure')


def trial(guard, out, name, args, negative=False):
    ready()
    env = {k: v for k, v in os.environ.items() if not k.startswith('HC_')}
    env.update(HC_METAL_LEASE_TRACE='1', HC_METAL_ARENA_TRANSFERS='1')
    if negative:
        env['HC_LAB_FAIL_COMPLETION'] = '1'
    p = subprocess.run([guard, *args], env=env, capture_output=True, timeout=180)
    (out / (name + '.log')).write_bytes(p.stderr)
    print(name, *args, 'exit', p.returncode, flush=True)
    ready()
    require(not p.stdout, 'unexpected stdout')
    lines = p.stderr.decode().splitlines()
    if args == ['metal']:
        validate(lines, p.returncode, negative)
    elif args[0] == 'metal-memory':
        verify_memory(lines, p.returncode, args)
    else:
        heaps(lines, 1)
        paired(lines, [f'Metal device=Apple M1 job=10 rows=1 width={args[1]}'])
        require(p.returncode == 0 and not any(x.startswith('Erro:') for x in lines), 'status')
    return lines


def audit(guard, out):
    trial(guard, out, 'fault', ['metal'], True)
    trial(guard, out, 'restored', ['metal'])
    for w in WIDTHS:
        width = str(w)
        for mode in ([], ['--reader']):
            end = MAXIMUM[bool(mode)]
            for rows in (0, end + 1, 1, 31, 32, 33, 257, end):
                tag = f'memory-{w}-{int(bool(mode))}-{rows}'
                trial(guard, out, tag, ['metal-memory', str(rows), width, *mode])
        lines = trial(guard, out, 'arena-' + width, ['metal-arenas', width])
        require(lines.count(COMPACT) == 3, 'arena reader')
        require(any('refused=10000 retired=1' in x for x in lines), 'generation')
        require(any('cancelled=1 returns=1 late_rejected=1' in x for x in lines), 'cancel')


if __name__ == '__main__':
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir()
    with tempfile.TemporaryDirectory() as temp:
        ready()
        audit(build(Path(temp), folder), folder)
    print('host ledger verified')
