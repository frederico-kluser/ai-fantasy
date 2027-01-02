"""Recheck both original proof directories in the common technical checkout."""
from dataclasses import dataclass
from pathlib import Path
import subprocess
import sys

import delivery
import observations
import record
from suite import MONTH_PLANS, demand, plan


@dataclass(frozen=True)
class Result:
    name: str
    ids: tuple
    files: dict
    cuts: dict


def load(name, path):
    folder = Path(path).resolve(strict=True)
    case = plan(name)
    logs = record.capture(folder)
    ids = record.verify(folder, case)
    trial = record.read(folder, 'trial.log')
    record.check_trial(logs, case, trial)
    cuts = record.confirm(logs, case, ids)
    record.controls(logs)
    files = delivery.records(logs['probe.log'], delivery.MODES[:3])['plain']
    return Result(name, tuple(ids), files, cuts)


def compare(first, second):
    demand((first.name, second.name) == MONTH_PLANS, 'two different month plans required')
    demand(first.ids == second.ids, 'different base, revision or tree')
    demand(first.files.keys() == delivery.PARTS.keys() and first.files == second.files,
           'different installed package')
    base, rev, tree = first.ids
    report = [f'pair MVP-01 base={base} revision={rev} tree={tree}']
    for name in delivery.PARTS:
        size, digest = first.files[name]
        report.append(f'pair file {name} {size} {digest}')
    for name in observations.SHARED:
        demand(name in first.cuts and first.cuts[name] == second.cuts.get(name),
               'different shared checkpoint ' + name)
        size, digest = first.cuts[name]
        report.append(f'pair cut {name} {size} {digest}')
    return '\n'.join(report)


def main(paths):
    demand(len(paths) == len(MONTH_PLANS), 'expected autonomy and continuation directories')
    results = (load(name, folder) for name, folder in zip(MONTH_PLANS, paths, strict=True))
    print(compare(*results))


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(f'Erro: {exc} — Solução: confira os dois planos na mesma revisão e preserve os dados')
