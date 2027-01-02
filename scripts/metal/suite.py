"""Shared checks for a repository-owned plan and its clean technical revision."""
from dataclasses import dataclass
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
METAL = ROOT / 'kernels/metal'
sys.path[:0] = [str(METAL / 'diagnostics'), str(METAL)]
WIDTHS = (64, 128, 256)
TIMEOUT_SECONDS = 450
# Only a registered launch plan can add a server and a game-only worker.
MONTH_PLANS = ('autonomy', 'continuation')
PACKAGES = {'package': ('EXE-02', 'check_package'),
            **{name: ('MVP-01', 'check_society') for name in MONTH_PLANS}}
JOBS = {
    3: ('hc_draws_v1', 128, 44),
    4: ('hc_history_v1', 0, 2048),
    14: ('hc_society_v1', 0, 12288),
}


def demand(condition, detail):
    if not condition:
        raise ValueError(detail)


def geometry(job, rows, width):
    demand(job in JOBS and 1 <= rows <= 1025 and width in WIDTHS, 'geometry')
    entry, header, stride = JOBS[job]
    return entry, header + rows * stride


@dataclass(frozen=True)
class Plan:
    name: str
    task: str
    example: str
    jobs: tuple
    expected: bytes

    @property
    def packaged(self):
        if self.name not in PACKAGES:
            return False
        demand((self.task, self.example) == PACKAGES[self.name], 'package identity')
        return True

    @property
    def program(self):
        if self.packaged:
            return 'session'
        if self.name == 'calibration':
            demand((self.task, self.example) == ('CAL-02', 'check_calibration'), 'calibration identity')
            return 'parameters'
        if self.name == 'diagnosis':
            demand((self.task, self.example) == ('VIV-07', 'check_diagnosis'), 'diagnostic identity')
            return 'households'
        if self.name == 'world':
            demand((self.task, self.example) == ('EXE-01', 'check_world'), 'world identity')
            return 'futures'
        if self.name == 'interrupted':
            demand((self.task, self.example) == ('VIV-01', 'check_futures'), 'pickup identity')
            return 'futures'
        return self.name

    @property
    def arguments(self):
        if self.name in MONTH_PLANS:
            demand(self.packaged, 'month identity')
            return (self.name,)
        if self.name == 'interrupted':
            demand(self.program == 'futures', 'pickup program')
            return ('pickup',)
        return ()

    def summary(self):
        count = len(self.jobs)
        rows = sum(n for _, n, _ in self.jobs)
        return f'verified=3 dispatches_each={count} rows={rows}'


def invocation(case, consumer, worker):
    if case.packaged:
        return consumer, worker, worker.with_name('hc-play'), consumer.with_name('hc_game'), *case.arguments
    return consumer, worker, *case.arguments


def check_jobs(jobs):
    counts = set()
    for job, n, w in jobs:
        geometry(job, n, w)
        counts.add(w)
    demand(counts == set(WIDTHS), 'incomplete width matrix')


def check_month(jobs):
    demand(len(jobs) == 900 and sum(n for _, n, _ in jobs) == 3276, 'month total')
    for width in WIDTHS:
        demand(jobs.count((14, 100, width)) == 8, 'month censuses')
        demand(jobs.count((14, 1, width)) == 262, 'month society')
        demand(jobs.count((4, 1, width)) == 30, 'month history')


def check_world(jobs):
    demand(len(jobs) == 1491 and sum(n for _, n, _ in jobs) == 4758, 'world total')
    for width in WIDTHS:
        demand(jobs.count((14, 100, width)) == 11, 'world censuses')
        demand(jobs.count((14, 1, width)) == 429, 'world society')
        demand(jobs.count((4, 1, width)) == 57, 'world history')


def month_manifest(data):
    from build import (FINGERPRINTS, LIBRARIES, METAL_VERSION, PROGRAMS,
                       RUST_VERSION, SOURCES, SPECIAL, TARGET)
    expected = (RUST_VERSION, METAL_VERSION, TARGET)
    demand((data['rustc'], data['metal'], data['target']) == expected, 'month toolchain')
    demand(data['sources'] == SOURCES, 'month sources')
    modules = data['kernels']
    demand({k: v['library'] for k, v in modules.items()} == LIBRARIES, 'month libraries')
    demand({k: v['llvm'] for k, v in modules.items()} == FINGERPRINTS, 'month LLVM')
    for name in PROGRAMS:
        demand(modules[name].get('entry') == 'hc_society_v1', 'society entry ' + name)
    for name in ('history', *SPECIAL):
        demand(modules[name].get('entry') == 'hc_history_v1', 'history entry ' + name)


def plan(name):
    demand(re.fullmatch('[a-z][a-z0-9_]*', name), 'invalid plan name')
    path = HERE / 'plans' / (name + '.py')
    demand(path.is_file() and path.resolve() == path, 'unknown plan')
    spec = spec_from_file_location(name, path)
    scenario = module_from_spec(spec)
    spec.loader.exec_module(scenario)
    demand(re.fullmatch('[A-Z]{3}-[0-9]{2}', scenario.TASK), 'invalid task')
    demand(re.fullmatch('check_[a-z0-9_]+', scenario.EXAMPLE), 'invalid example')
    demand(tuple(scenario.WIDTHS) == WIDTHS, 'invalid widths')
    jobs = tuple(scenario.calls())
    check_jobs(jobs)
    if name in PACKAGES:
        demand((scenario.TASK, scenario.EXAMPLE) == PACKAGES[name], 'package plan')
        demand(all(job in (4, 14) and n == 1 for job, n, _ in jobs), 'package geometry')
    if name == 'interrupted':
        check_month(jobs)
    if name == 'world':
        check_world(jobs)
        demand((scenario.TASK, scenario.EXAMPLE) == ('EXE-01', 'check_world'), 'world identity')
    expected = scenario.reference()
    demand(isinstance(expected, bytes) and expected.endswith(b'\n'), 'invalid stdout vector')
    return Plan(name, scenario.TASK, scenario.EXAMPLE, jobs, expected)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True)


def revision(base):
    demand(re.fullmatch('[a-f0-9]{40}', base), 'invalid base revision')
    demand(not git('status', '--porcelain'), 'dirty worktree')
    ids = git('rev-parse', base, 'HEAD', 'HEAD^{tree}')
    git('merge-base', '--is-ancestor', base, 'HEAD')
    return ids


def workshop_sources(name):
    paths = []
    if name in ('quality', 'calibration'):
        paths.extend(['kernels/metal/bridge.py', 'kernels/metal/build.py',
                      'kernels/metal/society_bridge.py',
                      'kernels/src/society/repair.rs', 'kernels/src/society/quality.rs',
                      'kernels/src/society/bulletins.rs', 'crates/engine/src/repair/quality.rs',
                      'crates/engine/src/repair/quality/conversation.rs',
                      'crates/engine/src/repair/quality/receipt.rs'])
    if name == 'quality':
        paths.extend(['crates/engine/examples/check_quality.rs',
                      'crates/engine/examples/check_households/map.rs'])
        for stem in ('cuts', 'choice', 'histories', 'indicators', 'news'):
            paths.append('crates/engine/examples/check_quality/' + stem + '.rs')
    if name == 'calibration':
        paths.extend(['kernels/metal/history_bridge.py', 'crates/engine/examples/check_calibration.rs',
                      'crates/engine/examples/check_households/map.rs',
                      'crates/engine/src/parameters/calibration.rs', 'crates/engine/src/repair.rs',
                      'crates/engine/src/repair/month.rs', 'crates/engine/src/repair/month/accounts.rs',
                      'crates/engine/src/repair/school.rs', 'crates/engine/src/households/diagnosis.rs',
                      'crates/engine/src/households/audit.rs'])
        for stem in ('map', 'indicators', 'audit', 'contrast', 'evidence'):
            paths.append('crates/engine/examples/check_calibration/' + stem + '.rs')
        for stem in ('parameters', 'authored', 'shifts', 'households', 'practice'):
            paths.append('kernels/src/society/' + stem + '.rs')
    return paths


def package_sources(name):
    _, example = PACKAGES[name]
    paths = ['LICENSE', 'crates/engine/examples/check_package/LICENSE',
             'crates/engine/examples/check_package/README.md',
             'scripts/metal/delivery.py', 'scripts/metal/balance_pair.py',
             'kernels/metal/diagnostics/balance_bind.py',
             'kernels/metal/diagnostics/trace_balance.py',
             'kernels/metal/diagnostics/balance_hook.rs', 'kernels/metal/diagnostics/balance_book.rs',
             'kernels/src/history/production.rs', 'kernels/src/history/timeline.rs',
             'crates/driver/build.rs', 'crates/engine/src/lib.rs',
             'kernels/metal/diagnostics/collect.py',
             'kernels/metal/history_bridge.py', 'kernels/metal/bridge.py',
             'kernels/metal/build.py', 'kernels/metal/society_bridge.py',
             'crates/driver/src/bin/hc-play.rs', 'crates/driver/src/bin/hc-guard/main.rs',
             'crates/engine/examples/' + example + '.rs', 'crates/engine/examples/hc_game.rs',
             'crates/engine/examples/check_households/map.rs']
    for stem in ('mod', 'pages', 'play', 'supervisor', 'worker', 'runtime', 'rules'):
        paths.append('crates/driver/src/device/metal/' + stem + '.rs')
    # All private save and API helpers participate in the proof.
    for stem in ('game', 'households', 'repair', 'shifts', 'world', 'local',
                 'local/ledger', 'local/history', 'package'):
        paths.append('crates/engine/src/' + stem + '.rs')
    roots = ['src/game', 'src/households', 'src/repair', 'src/shifts', 'src/world', 'src/package',
             'examples/hc_game', 'examples/' + example]
    if example != 'check_package':
        paths.append('crates/engine/examples/check_package/installation.rs')
    if name in MONTH_PLANS:
        paths.extend(['scripts/metal/compare_month.py', 'scripts/metal/observations.py',
                      'scripts/metal/month_order.py', 'crates/engine/examples/check_package/client.rs'])
        for stem in ('audit', 'evidence', 'indicators'):
            paths.append('crates/engine/examples/check_calibration/' + stem + '.rs')
    for root in roots:
        files = (ROOT / 'crates/engine' / root).rglob('*.rs')
        paths.extend(str(p.relative_to(ROOT)) for p in sorted(files)
                     if 'tests' not in p.parts and p.stem != 'tests')
    for program in ('agenda', 'session', 'biography', 'recall', 'shifts', 'practice',
                    'households', 'repair', 'bulletins', 'quality', 'authored', 'parameters'):
        paths.append('kernels/src/society/' + program + '.rs')
    return paths


def sources(name):
    files = ['suite.py', 'probe.py', 'margins.py', 'record.py',
             'ready.sh', 'qualify.sh', f'plans/{name}.py']
    if name in ('interrupted', 'world'):
        files.append('plans/futures.py')
    if name == 'world':
        files.append('plans/interrupted.py')
    paths = [str((HERE / file).relative_to(ROOT)) for file in files]
    if name in ('interrupted', 'world'):
        paths.extend(['kernels/metal/build.py', 'kernels/metal/society_bridge.py',
                      'kernels/src/society/futures.rs'])
    if name == 'repair':
        paths.extend(['kernels/metal/build.py', 'kernels/metal/society_bridge.py',
                      'kernels/src/society/repair.rs', 'crates/engine/examples/check_repair.rs',
                      'crates/engine/examples/check_households/map.rs'])
    paths.extend(workshop_sources(name))
    if name in PACKAGES:
        paths.extend(package_sources(name))
    if name == 'world':
        paths.extend(['kernels/metal/history_bridge.py', 'kernels/metal/bridge.py'])
        examples = ROOT / 'crates/engine/examples'
        files = [examples / f for f in ('check_world.rs', 'check_world/verify.rs',
                 'check_futures/door/purchase.rs', 'check_futures/social.rs')]
        files.extend(sorted((examples / 'check_futures/social').glob('*.rs')))
        paths.extend(str(file.relative_to(ROOT)) for file in files)
    if name == 'diagnosis':
        paths.extend(['crates/engine/examples/check_diagnosis.rs',
                      'crates/engine/examples/check_diagnosis/indicators.rs',
                      'crates/engine/examples/check_households/map.rs',
                      'crates/engine/src/households/diagnosis.rs',
                      'crates/engine/src/households/audit.rs', 'crates/engine/src/world/wire.rs'])
    lines = []
    for p in paths:
        reviewed = subprocess.check_output(['git', 'show', 'HEAD:' + p], cwd=ROOT)
        demand(reviewed == (ROOT / p).read_bytes(), 'collector mismatch ' + p)
        lines.append(f'{sha256(reviewed).hexdigest()}  {p}\n')
    return ''.join(lines)


def verify(folder, case):
    ids = (folder / 'ids').read_text()
    demand(ids and ids == revision(ids.splitlines()[0]), 'different revision')
    demand((folder / 'sources').read_text() == sources(case.name), 'changed collectors')
    return ids.splitlines()


def main(name, destination, base):
    folder = Path(destination).resolve()
    ids = revision(base)
    case = plan(name)
    with (folder / 'ids').open('x') as stream:
        stream.write(ids)
    with (folder / 'sources').open('x') as stream:
        stream.write(sources(name))
    print(case.example + (' package' if case.packaged else ''))


if __name__ == '__main__':
    try:
        main(*sys.argv[1:])
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f'Erro: {exc} — Solução: confira o plano, a base e a revisão de trabalho')
