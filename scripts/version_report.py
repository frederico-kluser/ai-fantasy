#!/usr/bin/env -S python3 -IB
"""Record a tested Git revision locally or verify the record on a pull request."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
REPORTS = "docs/evaluation/versions"
CLEAN = [sys.executable, "-IB", str(ROOT/"scripts/clean_builds.py")]
SUITE = ["cargo", "test", "--workspace", "--frozen"]


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def git(root, *args):
    return subprocess.check_output(["git", *args], cwd=root, text=True).rstrip("\n")


def branch(name):
    require(re.fullmatch(r"(feat|fix|docs|style|refactor|perf|test|build|ci|revert|hotfix)/[a-z0-9-]+",
                         name), "use uma branch de trabalho")


def passed(log):
    rows = [line for line in log.splitlines() if line.startswith("test result:")]
    pattern = (r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; "
               r"0 filtered out; finished in [0-9.]+s")
    counts = [re.fullmatch(pattern, line) for line in rows]
    require(rows and all(counts), "testes ausentes, incompletos ou com falha")
    count = sum(int(row[1]) for row in counts)
    require(count > 0, "nenhum teste executado")
    return count


def versions(root, rev):
    def read(name):
        return git(root, "show", f"{rev}:{name}")
    values = (json.loads(read(".release-please-manifest.json"))["."],
              tomllib.loads(read("Cargo.toml"))["workspace"]["package"]["version"],
              json.loads(read("package.json"))["version"])
    for value in values:
        require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?", value),
                "versão de manifesto inválida")
    return values


def render(root, rev, count, elapsed):
    require(count > 0 and elapsed > 0 and re.fullmatch("[0-9a-f]{40}", rev), "medição inválida")
    release, native, prototype = versions(root, rev)
    tree = git(root, "rev-parse", rev+"^{tree}")
    rust = tomllib.loads(git(root, "show", rev+":rust-toolchain.toml"))["toolchain"]["channel"]
    require(re.fullmatch(r"\d+\.\d+\.\d+", rust), "toolchain sem versão fixa")
    data = f"""# Verificação de versão · {rev[:12]}

- Commit testado `{rev}`
- Árvore Git `{tree}`
- Manifestos · Release Please `{release}` · Rust `{native}` · Node `{prototype}`
- Ambiente · Linux x86_64 · Rust `{rust}`
- Testes aprovados · {count}
- Falhas, testes ignorados ou filtrados · 0
- Duração local dos testes com compilação · {elapsed} ms

O processo executou `cargo test --workspace --frozen`, `cargo xtask graph` e `cargo xtask roadmap audit`. Os três comandos terminaram com código zero. O CI volta a contar os testes antes de aceitar a revisão.

Esta medição cobre o host. Os resultados físicos, as tentativas interrompidas e os limites da simulação constam nas [provas por tarefa](<../../../ROADMAP.md#dag>), com a revisão e o perfil de cada ensaio.
"""
    return f"{REPORTS}/{rev}.md", data


def check(root, base, head, count):
    """Check the PR head itself, not GitHub's synthetic merge."""
    require(all(re.fullmatch("[0-9a-f]{40}", x) for x in (base, head)), "SHA incompleto")
    start = git(root, "merge-base", base, head)
    files = git(root, "diff", "--name-only", "--no-renames", start, head, "--", REPORTS)
    if not files:
        require(versions(root, start) == versions(root, head), "mudança de versão sem Markdown")
        return False
    latest = []
    for path in files.splitlines():
        match = re.fullmatch(REPORTS+r"/([0-9a-f]{40})\.md", path)
        require(match and not git(root, "ls-tree", start, "--", path), "registro inválido ou prévio")
        rev = match[1]
        require(not git(root, "ls-tree", rev, "--", path), "relatório já existente")
        require(git(root, "merge-base", head, rev) == rev, "revisão alheia à branch")
        if git(root, "diff", "--name-only", "--no-renames", rev, head) == path:
            latest.append((rev, path))
    require(len(latest) == 1, "código alterado após o teste")
    rev, files = latest[0]
    data = git(root, "show", head+":"+files)
    elapsed = re.search(r" · ([1-9][0-9]{0,15}) ms$", data, re.M)
    require(elapsed, "duração ausente")
    name, expected = render(root, rev, count, int(elapsed[1]))
    require(files == name and data == expected.rstrip("\n"), "relatório diverge da revisão ou do CI")
    return True


def checkout():
    branch(git(ROOT, "branch", "--show-current"))
    require(not git(ROOT, "status", "--porcelain"), "árvore de trabalho alterada")
    return git(ROOT, "rev-parse", "HEAD")


def measure(target):
    start = time.monotonic_ns()
    result = subprocess.run([*CLEAN, "--run", target, *SUITE], cwd=ROOT,
                            stdout=subprocess.PIPE, text=True)
    elapsed = max(1, (time.monotonic_ns()-start)//1_000_000)
    if result.returncode:
        print(result.stdout[-3000:], file=sys.stderr)
        result.check_returncode()
    count = passed(result.stdout)
    for command in (["graph"], ["roadmap", "audit"]):
        subprocess.run([*CLEAN, "--run", target, "cargo", "xtask", *command], cwd=ROOT, check=True)
    return count, elapsed


def commit(rev, data):
    name, markdown = data
    require(checkout() == rev, "a revisão mudou durante o teste")
    parent = ROOT/REPORTS
    require(parent.resolve() == parent, "diretório de relatórios redirecionado")
    parent.mkdir(parents=True, exist_ok=True)
    with (ROOT/name).open("x") as stream:
        stream.write(markdown)
    title = f"docs(release): record tests for {rev[:12]}"
    gate = os.environ.get("OSS_GATE", str(Path.home()/"Agent-Skills/opensource-project/scripts/oss-gate.sh"))
    subprocess.run([gate, "commit-msg", title], check=True, cwd=ROOT)
    git(ROOT, "add", "--", name)
    subprocess.run([gate, "push", "--scan-only"], check=True, cwd=ROOT)
    require(git(ROOT, "rev-parse", "HEAD") == rev, "a revisão mudou antes do commit")
    git(ROOT, "commit", "--only", "-m", title, "--", name)
    print(name, git(ROOT, "rev-parse", "HEAD"))


def record():
    require(os.uname().sysname == "Linux" and os.uname().machine == "x86_64",
            "a suíte completa requer Linux x86_64")
    rev = checkout()
    require(not os.path.lexists(ROOT/REPORTS/(rev+".md")), "relatório existente")
    target = subprocess.check_output([*CLEAN, "--new"], text=True, cwd=ROOT).strip()
    execute(rev, target)


def dispose(target):
    subprocess.run([*CLEAN, "--apply", target], cwd=ROOT, check=True)


def execute(rev, target):
    try:
        count, elapsed = measure(target)
        commit(rev, render(ROOT, rev, count, elapsed))
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        work = ROOT/".work"
        require(work.resolve() == work, "destino de falhas redirecionado")
        work.mkdir(mode=0o700, exist_ok=True)
        status = getattr(error, "returncode", "indisponível")
        with tempfile.NamedTemporaryFile("w", dir=work, prefix="failure-", suffix=".md",
                                         delete=False) as f:
            f.write(f"# Versão pendente\n\n- Commit `{rev}`\n- Código de saída · {status}\n")
            f.write(f"- Falha · {type(error).__name__}\n")
            print(f.name, file=sys.stderr)
        raise
    finally:
        dispose(target)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True, dest="command")
    commands.add_parser("record")
    verify = commands.add_parser("check")
    verify.add_argument("base")
    verify.add_argument("head")
    verify.add_argument("log", type=Path)
    args = parser.parse_args()
    if args.command == "record":
        record()
    else:
        check(ROOT, args.base, args.head, passed(args.log.read_text()))


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as exc:
        sys.exit(f"Erro: {exc} — Solução: confira a revisão, o relatório e os testes antes de publicar")
