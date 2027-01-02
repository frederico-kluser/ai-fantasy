"""Fourth pass over a plain consumer transcript, using a temporary metered guard.

Use from the tested tree with its release target and the original probe/ folder.
Supports Draws, History and Society. No kernel is changed.
"""
import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess
import signal
import sys
import tempfile
import time

from suite import MONTH_PLANS, PACKAGES, TIMEOUT_SECONDS, demand, geometry, invocation, plan, verify
from collect import change, command, copy_sources
from trace_balance import admit
from build import LIBRARIES

GIB = 1 << 30
PAGE = 16 << 10
METER = r'''
// This module exists only inside the temporary measurement worker.
use super::{Error, ffi, pricing};

pub(super) struct Meter {
    base: u64,
    bytes: u64,
    price: u64,
}

impl Meter {
    pub(super) fn start(device: &ffi::Device, context: u64, bytes: usize) -> Result<Self, Error> {
        let base = pricing::context_cost(device, context)?;
        let bytes = bytes as u64;
        let price = bytes.checked_next_multiple_of(16 * 1024).ok_or(Error::Budget)?;
        if bytes == 0 || price > 16 * 1024 * 1024 {
            return Err(Error::Budget);
        }
        device.check(price)?;
        Ok(Self { base, bytes, price })
    }

    pub(super) fn sample(&self, device: &ffi::Device, buffer: &ffi::Buffer,
                         phase: &str) -> Result<(), Error> {
        let [now, recommended, _] = device.usage()?;
        let live = buffer.allocated()?;
        let margin = recommended.checked_sub(now).ok_or(Error::Budget)?;
        let allocations = device.allocations();
        let delta = pricing::measure(self.base, now, live, self.price)?;
        if allocations != 1 || live < self.bytes {
            return Err(Error::Verification);
        }
        eprintln!("Metal margin phase={phase} requested={} price={} live={live} current={now} delta={delta} margin={margin} allocations={allocations}",
                  self.bytes, self.price);
        Ok(())
    }

    pub(super) fn finish(self, device: &ffi::Device) -> Result<(), Error> {
        let [after, recommended, _] = device.usage()?;
        let margin = recommended.checked_sub(after).ok_or(Error::Budget)?;
        let allocations = device.allocations();
        eprintln!("Metal margin after={after} margin={margin} allocations={allocations}");
        pricing::measure(self.base, after, 0, 0)?;
        if allocations != 1 {
            return Err(Error::Verification);
        }
        Ok(())
    }
}
'''


def isolate(root):
    copy_sources(root)
    metal = root / 'crates/driver/src/device/metal'
    runtime = metal / 'runtime.rs'
    # Reject unrelated jobs in the meter while preserving every reviewed
    # embedded library in the release binary for identity verification.
    change(metal / 'worker.rs', '    let mut input = vec![0; request(cmd)?];',
           '''    if !matches!(std::hint::black_box(job), 3 | 4 | 14) { return Err(Error::Input); }
    let mut input = vec![0; request(cmd)?];''')
    change(metal / 'supervisor.rs', '    priced_stages(bytes).is_some()',
           '''    bytes.starts_with(&3u32.to_le_bytes()) || bytes.starts_with(&4u32.to_le_bytes())
        || bytes.starts_with(&14u32.to_le_bytes()) || priced_stages(bytes).is_some()''')
    (metal / 'runtime/margins.rs').write_text(METER)
    change(runtime, 'mod ffi;', 'mod ffi;\nmod margins;')
    change(runtime, '    wait(&command, start)?;\n    *pending = false;',
           '''    wait(&command, start)?;
    *pending = false;
    eprintln!("Metal margin command_us={}", start.elapsed().as_micros());''')
    change(runtime, '    let (pipeline, trace) = leases::pipeline(&device, library, entry, block)?;',
           '''    let context = device.usage()?[0];
    let (pipeline, trace) = leases::pipeline(&device, library, entry, block)?;
    let meter = margins::Meter::start(&device, context, frame.len())?;''')
    change(runtime, '    let mut buffer = device.buffer(frame)?;',
           '''    let allocation_pool = ffi::Pool::open()?;
    let mut buffer = device.buffer(frame)?;
    meter.sample(&device, &buffer, "upload")?;''')
    change(runtime, '        let command = device.encode(&pipeline, &buffer, rows, block)?;',
           '''        let _command_pool = ffi::Pool::open()?;
        let command = device.encode(&pipeline, &buffer, rows, block)?;''')
    change(runtime, '    let root = header.as_slice().as_flattened();',
           '''    meter.sample(&device, &buffer, "complete")?;
    let root = header.as_slice().as_flattened();''')
    change(runtime, '    drop(buffer);\n    if let Some(trace) = trace {',
           '''    meter.sample(&device, &buffer, "download")?;
    drop(buffer);
    drop(allocation_pool);
    meter.finish(&device)?;
    if let Some(trace) = trace {''')


def match(pattern, line):
    parsed = re.fullmatch(pattern.replace('@', '([0-9]+)'), line)
    demand(parsed, f"expected {pattern} got {line!r}")
    return tuple(map(int, parsed.groups()))


def validate_grant(lines, index, previous, stats):
    rss, free, elapsed = match(f'Metal supervisor grant={index} rss=@ available=@ elapsed_us=@',
                               next(lines))
    demand(0 < rss <= 4 * GIB and free > 10 * GIB, "host pressure")
    demand(previous <= elapsed < 10_000_000, "supervisor clock")
    stats['rss_peak'] = max(stats['rss_peak'], rss)
    stats['available_min'] = min(stats['available_min'], free)
    return elapsed


def measure(lines, phase, size, budget, stats):
    base, limit, price = budget
    live, now, delta, margin = match(
        f"Metal margin phase={phase} requested={size} price={price} live=@ current=@ "
        "delta=@ margin=@ allocations=1", next(lines))
    demand(size <= live <= price and now == base + delta and delta <= price, 'buffer price')
    demand(now <= 5 * GIB and margin == limit - now and margin >= 2 * GIB, 'Metal margin')
    stats['device_peak'] = max(stats['device_peak'], now)
    stats['margin_min'] = min(stats['margin_min'], margin)
    stats['live_peak'] = max(stats['live_peak'], live)
    stats['delta_peak'] = max(stats['delta_peak'], delta)
    return live


def check_one(lines, device, stats):
    job, rows, width = match("Metal device=Apple M1 job=@ rows=@ width=@", device)
    _, size = geometry(job, rows, width)
    price = ((size + PAGE - 1) // PAGE) * PAGE
    first = validate_grant(lines, 1, 0, stats)
    ctx, base, limit, maximum, pipe, queue = match(
        "Metal context=@ baseline=@ recommended=@ max=@ pipeline=@ queue=@", next(lines))
    demand(all(0 < n <= 512 << 20 for n in (ctx, base, pipe, queue)), 'context price')
    demand(price <= min(maximum, 16 << 20) and base + price <= min(5*GIB, limit-2*GIB),
           'admission')
    second = validate_grant(lines, 2, first, stats)
    budget = base, limit, price
    live = measure(lines, 'upload', size, budget, stats)
    third = validate_grant(lines, 3, second, stats)
    command_us, = match("Metal margin command_us=@", next(lines))
    demand(command_us <= 100_000, "command timeout")
    for phase in ('complete', 'download'):
        demand(measure(lines, phase, size, budget, stats) == live, 'buffer changed')
    demand(next(lines) == f'Metal margin after={base} margin={limit-base} allocations=1', 'release')
    if job == 14:
        third = validate_grant(lines, 96, third, stats)
    end = validate_grant(lines, 5, third, stats)
    demand(next(lines) == device, 'different device, job or geometry')
    stats['command_max_us'] = max(stats['command_max_us'], command_us)
    stats['grant5_max_us'] = max(stats['grant5_max_us'], end)
    stats['price_peak'] = max(stats['price_peak'], price)


def validate(reference, stderr):
    expected = reference.splitlines()
    demand(expected and stderr.endswith('\n'), "missing results")
    stats = dict(dispatches=len(expected), rss_peak=0, available_min=1 << 64,
                 margin_min=1 << 64, device_peak=0, live_peak=0, delta_peak=0,
                 price_peak=0, command_max_us=0, grant5_max_us=0)
    lines = iter(stderr.splitlines())
    for index, device in enumerate(expected, 1):
        try:
            check_one(lines, device, stats)
        except (ValueError, StopIteration) as exc:
            raise ValueError(f"dispatch {index} ({device}): {exc}") from exc
    demand(next(lines, None) is None, 'extra diagnostics')
    return stats


def self_test():
    """Check acceptance and failures without any driver call."""
    device = 'Metal device=Apple M1 job=4 rows=1 width=64'
    grant = 'Metal supervisor grant={} rss=1000 available=12000000000 elapsed_us={}'
    phase = ('Metal margin phase={} requested=2048 price=16384 live=2048 current=4096 '
             'delta=0 margin=12884897792 allocations=1')
    lines = [
        grant.format(1, 10),
        'Metal context=2048 baseline=4096 recommended=12884901888 max=1073741824 pipeline=4096 queue=4096',
        grant.format(2, 20), phase.format('upload'), grant.format(3, 30),
        'Metal margin command_us=1', phase.format('complete'), phase.format('download'),
        'Metal margin after=4096 margin=12884897792 allocations=1', grant.format(5, 40), device,
    ]
    sample = '\n'.join(lines) + '\n'
    validate(device, sample)
    for old, new in [('rows=1', 'rows=2'), ('after=4096', 'after=4097'),
                     ('live=2048', 'live=16385'), ('delta=0', 'delta=1'),
                     ('margin=12884897792', 'margin=0'), ('grant=3', 'grant=2'),
                     ('available=12000000000', 'available=10737418240'),
                     ('command_us=1', 'command_us=100001'), (device, ''),
                     (device, device+'\n'+device)]:
        try:
            validate(device, sample.replace(old, new))
        except ValueError:
            continue
        raise ValueError(f'unexpectedly accepted mutation {new}')
    print('validator positive=1 negative=10', flush=True)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def await_admission():
    # Preserve the compiled worker while the machine is busy. Still require
    # normal pressure and an independent, fresh admission at each boundary.
    count = quiet = 0
    while True:
        data = subprocess.check_output(["sysctl", "-n", "kern.memorystatus_level",
                                        "kern.memorystatus_vm_pressure_level"], text=True)
        free, pressure = map(int, data.split())
        count = count + 1 if free >= 66 and pressure == 1 else 0
        quiet = quiet + 1 if free >= 72 and pressure == 1 else 0
        if quiet >= 6 or count >= 41:
            break
        time.sleep(3)
    admit()


def compile_pair(root, case):
    drivers = ('--bin', 'hc-guard')
    clients = ('--example', case.example)
    if case.packaged:
        drivers += ('--bin', 'hc-play')
        clients += ('--example', 'hc_game')
    # Both clients submit commands. The installed server must also link the
    # instrumented supervisor so its grants actually appear in the trace.
    for package, targets in (('hermeneutic-driver', drivers), ('hermeneutic-core', clients)):
        if package == 'hermeneutic-core':
            await_admission()
        command(root, 'cargo', 'build', '--target-dir', 'target', '--release', '--frozen',
                '--jobs', '1', '-p', package, *targets)


def binaries(root, out, manifest, case):
    await_admission()
    isolate(root)
    compile_pair(root, case)
    target = root / 'target/release'
    worker = target / 'hc-guard'
    consumer = target / 'examples' / case.example
    binary = worker.read_bytes()
    sources = list((target/'build').rglob('manifest.json'))
    demand(sources and all(s.read_bytes() == manifest for s in sources), 'different build manifest')
    with (out / 'margins.identities').open('x') as stream:
        print('worker', sha(binary), file=stream)
        print('metered_consumer', sha(consumer.read_bytes()), file=stream)
        print('manifest', sha(manifest), file=stream)
        for name, expected in LIBRARIES.items():
            lib = sources[0].with_name(name + '.metallib').read_bytes()
            demand(sha(lib) == expected and binary.count(lib) == 1, 'embedded ' + name)
            print(name, expected, 'embedded=1', file=stream)
        if case.packaged:
            import delivery
            server = consumer.with_name('hc_game')
            for line in delivery.inspect(target, worker, target / 'hc-play', server):
                print(line, file=stream)
    return invocation(case, consumer, worker)


def launch(consumer, guard, flags, stdout, stderr):
    return run_command((consumer, guard), flags, stdout, stderr)


def valid_pair(command):
    if len(command) not in (4, 5) or not all(isinstance(p, Path) and p.is_absolute() for p in command[:4]):
        return False
    client, guard, play, server = command[:4]
    selector = command[4] if len(command) == 5 else 'package'
    if len(command) == 5 and selector not in MONTH_PLANS:
        return False
    return (client.name == PACKAGES[selector][1] and guard.name == 'hc-guard'
            and server == client.with_name('hc_game') and play == guard.with_name('hc-play'))


def run_mode(case, kind, command, flags, outputs):
    *streams, summary = outputs
    if not case.packaged:
        return run_command(command, flags, *streams)
    import delivery
    demand(valid_pair(command) and command[0].name == case.example
           and command[4:] == case.arguments, 'package binaries')
    with delivery.storage(case, kind, flags) as destination:
        status = run_command(command, flags, *streams)
        if status == 0:
            lines = delivery.seal(destination)
            if case.name in MONTH_PLANS:
                import observations
                lines.extend(observations.capture(case, destination, kind))
            for line in lines:
                print(line, file=summary, flush=True)
        return status


def run_command(command, flags, stdout, stderr):
    # A restart may create another consumer under the same group. Retain all
    # traces and terminate the complete workload on a timeout or interruption.
    names = {example for _, example in PACKAGES.values()}
    previous = (len(command) >= 2 and command[2:] in ((), ('pickup',))
                and Path(command[0]).name not in names)
    demand(previous or valid_pair(command), 'unexpected consumer mode')
    with subprocess.Popen(command, env=flags, stdout=stdout,
                          stderr=stderr, start_new_session=True) as child:
        try:
            return child.wait(timeout=TIMEOUT_SECONDS)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise


def execute(out, command, reference, summary, case):
    await_admission()
    flags = {k: v for k, v in os.environ.items() if not k.startswith(('HC_', 'MTL_'))}
    flags['MTL_SHADER_VALIDATION'] = '0'
    start = time.monotonic_ns()
    with (out/'margins.out').open('xb') as stdout, (out/'margins.err').open('xb') as stderr:
        status = run_mode(case, 'margins', command, flags, (stdout, stderr, summary))
    elapsed = (time.monotonic_ns() - start) // 1000
    print(f'margins exit {status} total_us {elapsed}', file=summary, flush=True)
    admit()
    demand(status == 0, 'consumer exit')
    demand((out/'margins.out').read_bytes() == case.expected, 'consumer stdout')
    stats = validate(reference, (out/'margins.err').read_text())
    print('verified=1 stdout_equal=1', *(f'{k}={v}' for k, v in stats.items()), file=summary)


def check_inputs(folder, case):
    plain = (folder / 'plain.out').read_bytes()
    demand(plain == case.expected, 'reference vector')
    for previous in ('instrumented', 'balance'):
        demand(plain == (folder / (previous+'.out')).read_bytes(), 'prior results')
    target = Path(os.getenv('CARGO_TARGET_DIR', 'target')).resolve() / 'release'
    consumer_id = sha((target / 'examples' / case.example).read_bytes())
    log = folder.with_suffix('.log').read_text().splitlines()
    demand('consumer ' + consumer_id in log, 'different release consumer')
    demand(case.summary() in log, 'incomplete prior checks')
    if case.packaged:
        for key, path in [('worker', target / 'hc-guard'), ('play', target / 'hc-play'),
                          ('server', target / 'examples/hc_game')]:
            entry = f'delivery {key} {sha(path.read_bytes())}'
            demand(log.count(entry) == 1, 'different package ' + key)
    return plain, consumer_id


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('name', nargs='?', help='reviewed plan')
    parser.add_argument('folder', type=Path, nargs='?', help='qualification directory')
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    self_test()
    if args.self_test:
        return
    demand(sys.platform == 'darwin' and args.name and args.folder, 'expected macOS, plan and directory')
    case = plan(args.name)
    folder = args.folder.resolve()
    ids = verify(folder, case)
    probe = folder / 'probe'
    plain, consumer_id = check_inputs(probe, case)
    manifest = (probe / 'manifest.json').read_bytes()
    reference = (probe / 'plain.err').read_text()
    demand(len(reference.splitlines()) == len(case.jobs), 'prior dispatch count')
    out = folder / 'meter'
    out.mkdir(mode=0o700)
    with (out/'margins.log').open('x') as summary, tempfile.TemporaryDirectory() as temp:
        print('revision', ids[1], 'tree', ids[2], file=summary)
        print('consumer', consumer_id, 'plain_stdout', sha(plain), file=summary)
        root = Path(temp).resolve() if case.packaged else Path(temp)
        metered = binaries(root, out, manifest, case)
        execute(out, metered, reference, summary, case)
    print((out/'margins.log').read_text(), end='')


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: preserve a tentativa e confira a primeira divergência")
