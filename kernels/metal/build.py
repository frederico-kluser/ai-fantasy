"""Build reviewed Metal libraries from the project's Rust kernels on macOS."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from bridge import SOURCES, digest, lower, stage, verified

RUST = ["rustup", "run", "1.100.1", "rustc"]
RUST_VERSION = "rustc 1.100.1 (20ddd0171 2026-11-25)"
METAL_VERSION = "Apple metal version 32023.921 (metalfe-32023.921.6)"
TARGET = "applegpu_g13g-apple-macosx27.2"
FINGERPRINTS = {
    "dispatch": "072bc27951ed099b1625d9573ff2547b13e73039c8861a9d765c90c06ac6340c",
    "memory": "cc7cc732d4d93801762f5bf744bbf05958ecb7434350e744db085d32d8c48fd5",
    "draws": "452ebd643948d972fb95ba90f976e4a7ca5effd81b78d8e44cb806c4ddd16cae",
    "history": "59576976e5bf7470476f361183d1c5a2f6cb027613a9c8b8fcc797a1a4f6faa9",
}

LIBRARIES = {
    "dispatch": "0ced53a469a6602dd5d33b009fbb460b055742694069f41c47d4101a3be23c05",
    "memory": "0f45edff84efb782e41b5756931d26840a39de712a2184e6b5175ecb11ebbae0",
    "draws": "62fc22ac3b138538a9abdef4e9ebd671c7d6389ae25316402c8e88a0356616b6",
    "history": "e364caa8709e2df2cc923125b62c3d9612da1a1071ee0cd1728bd1d929c3eca4",
}


def library_digest(name, data):
    actual = digest(data)
    if actual != LIBRARIES[name]:
        raise ValueError(f"identidade divergente em {name}.metallib ({actual})")
    return actual


def run(path, *command):
    result = subprocess.run(command, cwd=path, check=True, text=True,
                            stdout=subprocess.PIPE, timeout=90)
    return result.stdout.strip()


def check_tools(path):
    if run(path, *RUST, "-V") != RUST_VERSION:
        raise ValueError("versão de rustc incompatível")
    if run(path, "xcrun", "metal", "--version").partition("\n")[0] != METAL_VERSION:
        raise ValueError("versão de Metal incompatível")


def rust(path, name):
    extra = ["--cfg", 'feature="history"', "-Coverflow-checks=on"] if name == "history" else []
    run(path, *RUST, "--edition=2024", "-Cpanic=abort", "-Copt-level=3",
        "--emit=llvm-ir", "--crate-type=lib", *extra, name + ".rs")
    data = (path / (name + ".ll")).read_bytes()
    return verified(data, FINGERPRINTS[name], name + ".ll")


def validate(path, name, entry):
    output = run(path, "xcrun", "metal-nm", name + ".air")
    if output.split()[1:] != ["T", entry]:
        raise ValueError("exportações AIR divergentes")
    run(path, "xcrun", "metal-validate", "--app-store", name + ".metallib")
    # Check the native compiler as well. This offline operation submits no work.
    pipeline = {"compute_function": f"file:{name}.metallib#{entry}"}
    script = {"pipelines": {"compute_pipelines": [pipeline]}}
    (path / "check.mtlp-json").write_text(json.dumps(script))
    run(path, "xcrun", "metal-tt", "-target", TARGET, "-L", ".",
        "-o", name + ".gpu", "check.mtlp-json")


def compile_one(path, name, abi):
    entry = f"hc_{name}_v1"
    text = lower(rust(path, name), entry, abi)
    (path / "air.ll").write_text(text)
    run(path, "xcrun", "metal-as", "air.ll", "-o", name + ".air")
    run(path, "xcrun", "metallib", name + ".air", "-o", name + ".metallib")
    validate(path, name, entry)
    return {
        "entry": entry, "llvm": FINGERPRINTS[name], "air_input": digest(text.encode()),
        "library": library_digest(name, (path / (name + ".metallib")).read_bytes()),
    }


def publish(path, output, kernels):
    manifest = {"rustc": RUST_VERSION, "metal": METAL_VERSION,
                "target": TARGET, "sources": SOURCES, "kernels": kernels}
    data = json.dumps(manifest, sort_keys=True, indent=2) + "\n"
    (path / "manifest.json").write_text(data)
    files = [name + ".metallib" for name in kernels]
    # Hard links fail on collisions. Publish the success marker last.
    for name in files + ["manifest.json"]:
        os.link(path / name, output / name)


def build(output):
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("o diretório de saída precisa estar vazio")
    with tempfile.TemporaryDirectory(dir=output) as directory:
        path = Path(directory)
        check_tools(path)
        abi = stage(path)
        kernels = {name: compile_one(path, name, abi) for name in FINGERPRINTS}
        publish(path, output, kernels)


if __name__ == "__main__":
    try:
        if len(sys.argv) != 2:
            raise ValueError("esperado um diretório de saída")
        build(Path(sys.argv[1]).resolve())
    except (ValueError, OSError, subprocess.SubprocessError, IndexError) as exc:
        print(f"Erro: {exc} — Solução: confira as ferramentas e a saída de "
              "python3 kernels/metal/build.py DIRETÓRIO_VAZIO", file=sys.stderr)
        sys.exit(1)
