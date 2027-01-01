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

    def summary(self):
        count = len(self.jobs)
        rows = sum(n for _, n, _ in self.jobs)
        return f'verified=3 dispatches_each={count} rows={rows}'


def check_jobs(jobs):
    counts = set()
    for job, n, w in jobs:
        geometry(job, n, w)
        counts.add(w)
    demand(counts == set(WIDTHS), 'incomplete width matrix')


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


def sources(name):
    files = ['suite.py', 'probe.py', 'margins.py', 'record.py',
             'ready.sh', 'qualify.sh', f'plans/{name}.py']
    paths = [str((HERE / file).relative_to(ROOT)) for file in files]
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
    print(case.example)


if __name__ == '__main__':
    try:
        main(*sys.argv[1:])
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f'Erro: {exc} — Solução: confira o plano, a base e a revisão de trabalho')
