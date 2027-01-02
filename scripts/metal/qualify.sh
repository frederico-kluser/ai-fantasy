#!/usr/bin/env bash
# From a clean technical revision. Use the original base SHA to replay after integration.
set -euo pipefail
umask 077
if [[ $# -lt 2 || $# -gt 3 || -z "$2" ]]; then
    echo 'Erro: argumentos inválidos — Solução: informe o plano, a pasta nova e, opcionalmente, a base Git' >&2
    exit 2
fi
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RUSTUP_AUTO_INSTALL=0
export GIT_OPTIONAL_LOCKS=0 GIT_NO_LAZY_FETCH=1 GIT_TERMINAL_PROMPT=0
scripts=scripts/metal
name=$1
destination=$(python3 -B -c 'from pathlib import Path; import sys; print(Path(sys.argv[1]).resolve())' "$2")
if [[ -e "$2" || -L "$2" ]]; then
    echo 'Erro: destino ocupado — Solução: use uma pasta nova' >&2
    exit 2
fi
cd -P "$(dirname "$0")/../.."
base=${3:-$(git rev-parse origin/main)}
if [[ "$destination" == "$PWD"/* ]]; then
    echo 'Erro: destino inválido — Solução: escolha uma pasta nova fora da árvore' >&2
    exit 2
fi
mkdir -- "$destination"

run_stage() {
    local stage="$1" level pressure
    shift
    while true; do
        bash "$scripts/ready.sh"
        level=$(sysctl -n kern.memorystatus_level)
        pressure=$(sysctl -n kern.memorystatus_vm_pressure_level)
        echo "before $stage level=$level pressure=$pressure"
        if test "$level" -ge 66 && test "$pressure" -eq 1; then break; fi
        sleep 3
    done
    echo "$stage $*"
    "$@" > "$destination/$stage.log" 2>&1 || {
        code=$?
        echo "$stage exit=$code"
        tail -7 "$destination/$stage.log"
        exit "$code"
    }
    echo "$stage=ok"
}

qualify() {
    test "$(uname -sm)" = "Darwin arm64"
    test "$(sysctl -n machdep.cpu.brand_string)" = "Apple M1"
    test "$(sysctl -n hw.memsize)" = 17179869184
    export PATH="$(dirname "$(rustup which rustc)"):$PATH"
    export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
    local selection example variant
    selection=$(python3 -B "$scripts/suite.py" "$name" "$destination" "$base")
    read -r example variant <<< "$selection"
    cat "$destination/ids" "$destination/sources"
    date -u +%FT%TZ
    sw_vers
    sysctl hw.memsize machdep.cpu.brand_string
    xcodebuild -version
    xcrun metal --version
    rustc -V
    cargo -V
    if [[ "$variant" == package ]]; then
        run_stage release-consumer cargo build --frozen --release -p hermeneutic-core --example hc_game --example "$example"
        run_stage release-guard cargo build --frozen --release -p hermeneutic-driver --bin hc-guard --bin hc-play
    else
        run_stage release-consumer cargo build --frozen --release -p hermeneutic-core --example "$example"
        run_stage release-guard cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
    fi
    run_stage probe python3 -B -u "$scripts/probe.py" "$name" "$destination"
    run_stage meter python3 -B -u "$scripts/margins.py" "$name" "$destination"
    run_stage check bash kernels/metal/check.sh
    run_stage audit bash kernels/metal/validate.sh "$destination/audit"
    run_stage pairs python3 -B kernels/metal/diagnostics/collect.py "$destination/pairs"
    git rev-parse "$base" HEAD 'HEAD^{tree}' | cmp - "$destination/ids"
    test -z "$(git status --porcelain)"
    date -u +%FT%TZ
    python3 -B "$scripts/record.py" "$name" "$destination" --seal
    echo "complete=ok"
}

qualify 2>&1 | tee "$destination/trial.log"
