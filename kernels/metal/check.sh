#!/bin/bash
# Build the supervisor and both examples with the repository toolchain.
set -euo pipefail
cd "$(dirname "$0")/../.."

if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
    echo 'Erro: plataforma fora do perfil Metal — Solução: execute em um Mac Apple Silicon nativo' >&2
    exit 1
fi
if [[ $# != 0 ]]; then
    echo 'Erro: opção desconhecida — Solução: use bash kernels/metal/check.sh sem argumentos' >&2
    exit 2
fi
if ! compiler=$(rustup which rustc); then
    echo 'Erro: compilador indisponível — Solução: instale a versão de rust-toolchain.toml com Rustup' >&2
    exit 3
fi

export PATH="$(dirname "$compiler"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
target=${CARGO_TARGET_DIR:-"$PWD/target"}
cargo build --frozen --target-dir "$target" -p hermeneutic-driver --bin hc-guard
cargo build --frozen --target-dir "$target" -p hermeneutic-core --example check_local --example check_rules
guard="$target/debug/hc-guard"
"$guard" metal
"$target/debug/examples/check_local" "$guard"
"$target/debug/examples/check_rules" --local-history "$guard"
