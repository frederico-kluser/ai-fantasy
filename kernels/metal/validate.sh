#!/bin/bash
# Apple M1 diagnostics only. Preserve all three process exits and traces.
set -euo pipefail
if [[ $# -ne 1 || -z $1 || -e $1 || -L $1 ]]; then
    echo 'Erro: destino ausente ou ocupado — Solução: informe um diretório novo para os registros' >&2
    exit 2
fi
if [[ $(uname -s) != Darwin || $(uname -m) != arm64 ]]; then
    echo 'Erro: plataforma incompatível — Solução: execute no perfil Apple M1' >&2
    exit 1
fi
umask 077
mkdir -- "$1"
out=$(cd -- "$1" && pwd -P)
cd "$(dirname "$0")/../.."
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
target=${CARGO_TARGET_DIR:-"$PWD/target"}
cargo build --frozen --release --target-dir "$target" -p hermeneutic-driver --bin hc-guard
worker="$target/release/hc-guard"
shasum -a 256 "$worker" | cut -d' ' -f1 > "$out/worker.sha256"

run_metal_probe() {
    local name=$1 status=0
    shift
    env "$@" "$worker" metal > "$out/$name.log" 2>&1 || status=$?
    printf '%s %d\n' "$name" "$status" >> "$out/status.txt"
    if [[ $name == disabled ]]; then
        [[ $status -eq 1 ]] && grep -Fq 'validação de shader inativa' "$out/$name.log" &&
            ! grep -Eq '^Metal (device=|shader_validation=)' "$out/$name.log"
    else
        [[ $status -eq 0 ]]
    fi
}

unset HC_METAL_REQUIRE_VALIDATION MTL_SHADER_VALIDATION MTL_SHADER_VALIDATION_DEFAULT_STATE
unset MTL_SHADER_VALIDATION_ENABLE_PIPELINES MTL_SHADER_VALIDATION_DISABLE_PIPELINES
fail_metal_probe() {
    echo 'Erro: o diagnóstico Metal falhou — Solução: preserve a pasta de saída e confira o primeiro erro' >&2
    exit 1
}
run_metal_probe disabled HC_METAL_REQUIRE_VALIDATION=1 MTL_SHADER_VALIDATION=0 || fail_metal_probe
run_metal_probe plain MTL_SHADER_VALIDATION=0 || fail_metal_probe
run_metal_probe instrumented HC_METAL_REQUIRE_VALIDATION=1 MTL_SHADER_VALIDATION=1 \
    MTL_SHADER_VALIDATION_ENABLE_ERROR_REPORTING=1 MTL_SHADER_VALIDATION_REPORT_TO_STDERR=1 || fail_metal_probe
cargo xtask memory --metal-audit "$out/plain.log" "$out/instrumented.log" | tee "$out/comparison.txt"
