#!/usr/bin/env python3
"""Isolate one trusted build on Linux or macOS. Only --apply can clean.

Use --new [BASE], then --run TARGET cargo ... for each phase. Keep reports
outside TARGET. A failed command still produces a receipt and retains its
status. List with TARGET alone. Do not share the private directory or write
to it concurrently. Cleanup requires lsof and never adopts existing builds.
"""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / ".work"
PREFIX = "ai-fantasy-build-"
OWNER = ".build-owner"
TAG = b"Signature: 8a477f597d28d172789f06886806bc55\n"
TOP = {"CACHEDIR.TAG", ".rustc_info.json", "debug", "release", "tmp", "doc",
       "nvptx64-nvidia-cuda", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin"}
LOCKS = {".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"}
EVIDENCE = {".log", ".csv", ".jsonl", ".sqlite", ".sqlite3", ".db", ".hcf",
            ".hcw", ".hcj", ".profraw", ".profdata", ".md", ".pem", ".txt"}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def directory(path):
    """Check each ancestor before descending. Never canonicalize through a link."""
    path = Path(path).absolute()
    require(".." not in path.parts, "caminho ambíguo")
    for element in (*reversed(path.parents), path):
        require(stat.S_ISDIR(element.lstat().st_mode), "link ou caminho inválido")
    return path


def location(base):
    base = directory(base)
    require(base != Path(base.anchor), "raiz do sistema")
    require(not os.path.lexists(base / ".git"), "base dentro de repositório")
    if base != WORK:
        require(ROOT != base and ROOT not in base.parents, "dentro do projeto use .work")
        for ancestor in (base, *base.parents):
            require(not os.path.lexists(ancestor / ".git"), "outro repositório")
            require(not os.path.lexists(ancestor / OWNER), "compilação aninhada")
    return base


def git_guard(folder):
    if folder.parent != WORK:
        return
    path = str(folder.relative_to(ROOT))
    git = ["git", "-C", str(ROOT)]
    subprocess.run([*git, "check-ignore", "--no-index", "-q", "--", path], check=True)
    for args in (["ls-files", "--cached"], ["ls-tree", "-r", "--name-only", "HEAD"]):
        names = subprocess.check_output([*git, *args, "--", path])
        require(not names, "há arquivos rastreados")


def identity(target):
    attributes = target.stat()
    return [str(ROOT), str(target), attributes.st_dev, attributes.st_ino]


def private(path, kind):
    attributes = path.lstat()
    require(kind(attributes.st_mode), "tipo de arquivo inesperado")
    require(attributes.st_uid == os.getuid(), "proprietário diferente")
    require(not attributes.st_mode & 0o077, "permissões da pasta privada alteradas")


def envelope(target):
    folder = target.parent
    require(target.name == "target" and re.fullmatch(PREFIX + r"[a-z0-9_]+", folder.name),
            "alvo não gerenciado")
    location(folder.parent)
    private(folder, stat.S_ISDIR)
    private(target, stat.S_ISDIR)
    require({p.name for p in folder.iterdir()} == {OWNER, "target"}, "conteúdo extra")
    marker = folder / OWNER
    private(marker, stat.S_ISREG)
    require(marker.stat().st_nlink == 1 and marker.stat().st_size < 2048, "marca inválida")
    git_guard(folder)
    return marker


def allocate(base=None):
    if base is None:
        WORK.mkdir(mode=0o700, exist_ok=True)
        base = WORK
    folder = Path(tempfile.mkdtemp(prefix=PREFIX, dir=location(base)))
    git_guard(folder)
    target = folder / "target"
    target.mkdir(mode=0o700)
    (target / "CACHEDIR.TAG").write_bytes(TAG + b"# AI Fantasy isolated Cargo output.\n")
    fd = os.open(folder / OWNER, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(fd, "w") as marker:
        record(marker, target, inventory(target))
    return target


def available(path):
    # Check the two common POSIX lock families without holding Cargo's own
    # locks while asking it to clean. The envelope lease spans the whole run.
    fd = os.open(path, os.O_RDWR | os.O_NOFOLLOW)
    with os.fdopen(fd, "r+b") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        fcntl.lockf(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)


def entry(path, device):
    item = path.lstat()
    require(item.st_dev == device and item.st_uid == os.getuid(), "outro volume ou dono")
    require(stat.S_ISREG(item.st_mode) or stat.S_ISDIR(item.st_mode), "link ou arquivo especial")
    require(path.name not in {".git", ".work", ".env", OWNER}, "conteúdo protegido")
    require(path.suffix.lower() not in EVIDENCE, "possível evidência ou dado pessoal")
    if path.name in LOCKS:
        require(stat.S_ISREG(item.st_mode), "trava inválida")
        available(path)
    return item


def unmounted(target):
    # ismount cannot detect same-filesystem bind mounts on Linux.
    require(not os.path.ismount(target), "ponto de montagem")
    if not sys.platform.startswith("linux"):
        return
    with open("/proc/self/mountinfo", "rb") as table:
        for line in table:
            fields = line.split()
            require(len(fields) > 4, "tabela de montagens incompleta")
            raw = re.sub(rb"\\([0-7]{3})", lambda m: bytes([int(m[1], 8)]), fields[4])
            point = Path(os.fsdecode(raw))
            require(point != target and target not in point.parents, "montagem no alvo")


def inventory(target):
    """Bind names, identity and change metadata without rereading gigabytes."""
    unmounted(target)
    device = target.stat().st_dev
    digest = hashlib.sha256()
    stack, count, size = [target], 0, 0
    while stack:
        folder = stack.pop()
        for path in sorted(folder.iterdir()):
            require(folder != target or path.name in TOP, "saída alheia ao Cargo")
            item = entry(path, device)
            fields = (str(path.relative_to(target)), item.st_ino, item.st_mode, item.st_size,
                      item.st_nlink, item.st_mtime_ns, item.st_ctime_ns)
            digest.update(json.dumps(fields).encode())
            if stat.S_ISDIR(item.st_mode):
                require(not os.path.ismount(path), "ponto de montagem interno")
                stack.append(path)
            else:
                count += 1
                size += item.st_size
    tag = target / "CACHEDIR.TAG"
    require(stat.S_ISREG(tag.lstat().st_mode), "falta CACHEDIR.TAG")
    with tag.open("rb") as stream:
        require(stream.read(len(TAG)) == TAG, "assinatura CACHEDIR.TAG inválida")
    return [digest.hexdigest(), count, size]


def record(marker, target, snapshot):
    marker.seek(0)
    json.dump([identity(target), snapshot], marker)
    marker.truncate()
    marker.flush()
    os.fsync(marker.fileno())


@contextmanager
def lease(target):
    marker = envelope(target)
    fd = os.open(marker, os.O_RDWR | os.O_NOFOLLOW)
    with os.fdopen(fd, "r+") as stream:
        fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        saved = json.load(stream)
        snapshot = inventory(target)
        require(saved == [identity(target), snapshot], "alvo substituído ou modificado")
        yield stream, snapshot


def idle(target):
    """Only a clean no-match from lsof permits removal."""
    result = subprocess.run(["lsof", "-nP", "-t", "+D", str(target)],
                            capture_output=True, timeout=60)
    require(result.returncode == 1 and not result.stdout and not result.stderr,
            "alvo em uso ou inspeção de processos inconclusiva")


def cargo(args, target):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0",
               CARGO_BUILD_BUILD_DIR=str(target), CARGO_BUILD_TARGET_DIR=str(target))
    return subprocess.run(args, cwd=ROOT, env=env).returncode


def run(target, args):
    require(len(args) >= 2 and args[0] == "cargo", "informe um comando cargo")
    require("clean" not in args and not any(a.startswith("--target-dir") for a in args),
            "limpeza ou destino alternativo")
    target = directory(target)
    with lease(target) as (marker, _):
        original = identity(target)
        status = cargo(args, target)
        try:
            require(original == identity(directory(target)), "alvo trocado durante o comando")
            record(marker, target, inventory(target))
        except (OSError, ValueError) as error:
            if status == 0:
                raise
            print(f"Erro: {error} — Solução: preserve a pasta para inspeção", file=sys.stderr)
        return status if status >= 0 else 128 - status


def inspect(target, apply=False):
    target = directory(target)
    with lease(target) as (marker, snapshot):
        print(f"target={target} files={snapshot[1]} bytes={snapshot[2]}", flush=True)
        if not apply:
            return
        original = identity(target)
        idle(target)
        owner = envelope(directory(target))
        require(os.path.samestat(os.fstat(marker.fileno()), owner.lstat()), "marca substituída")
        require(original == identity(target) and snapshot == inventory(target),
                "mudança durante a inspeção")
        status = cargo(["cargo", "clean", "--frozen", "--target-dir", str(target)], target)
        require(status == 0 and not os.path.lexists(target), "cargo clean incompleto")
        require(os.path.samestat(os.fstat(marker.fileno()), owner.lstat()), "marca substituída")
        require(list(target.parent.iterdir()) == [owner], "restos junto à marca de compilação")
        owner.unlink()
        target.parent.rmdir()


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--new", action="store_true")
    modes.add_argument("--run", nargs=argparse.REMAINDER)
    modes.add_argument("--apply", action="store_true")
    parser.add_argument("path", nargs="?", type=Path)
    args = parser.parse_args(argv)
    if args.new:
        print(allocate(args.path))
    elif args.run is not None:
        if args.path or len(args.run) < 3:
            parser.error("use --run TARGET cargo COMANDO")
        return run(Path(args.run[0]), args.run[1:])
    elif args.path:
        inspect(args.path, args.apply)
    else:
        parser.error("informe o caminho de CARGO_TARGET_DIR")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except FileNotFoundError as error:
        print(f"Erro: {error} — Solução: confira a pasta e os comandos cargo, git e lsof",
              file=sys.stderr)
        sys.exit(3 if error.filename in {"cargo", "git", "lsof"} else 1)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"Erro: {error} — Solução: preserve a pasta e confira o isolamento", file=sys.stderr)
        sys.exit(1)
