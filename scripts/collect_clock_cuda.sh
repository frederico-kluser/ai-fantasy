#!/usr/bin/env bash
# POR-01. Run on the prepared, supervised RTX host, from a clean local checkout.
set -euo pipefail
umask 077
export LC_ALL=C
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RUSTUP_AUTO_INSTALL=0
export GIT_TERMINAL_PROMPT=0 GIT_NO_LAZY_FETCH=1
revision=${1:?revisão Git completa}
out=${2:?pasta nova fora do repositório}
[[ $# == 2 && "$(uname -sm)" == "Linux x86_64" ]]
head=$(git rev-parse HEAD)
changes=$(git status --porcelain)
[[ "$head" == "$revision" && -z "$changes" ]]
mkdir -- "$out"
git rev-parse HEAD 'HEAD^{tree}' > "$out/ids"
{
    uname -srm
    rustc -V
    cargo -V
    nvidia-smi --query-gpu=name,driver_version,compute_cap --format=csv,noheader
} > "$out/tools"
eligible=$(grep -Ec '^NVIDIA GeForce RTX 4070 Laptop GPU, [0-9]+(\.[0-9]+)+, 8\.9$' "$out/tools")
[[ $eligible == 1 ]]
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_clock
release="${CARGO_TARGET_DIR:-target}/release"
worker="$release/hc-guard"
consumer="$release/examples/check_clock"
worker_sha=$(sha256sum < "$worker" | cut -d' ' -f1)
consumer_sha=$(sha256sum < "$consumer" | cut -d' ' -f1)
printf 'worker %s\nconsumer %s\n' "$worker_sha" "$consumer_sha" >> "$out/tools"

# The opposite profile must stop before any dispatch.
status=0
"$consumer" "$worker" metal-apple-m1 > "$out/incompatible.out" 2> "$out/incompatible.err" || status=$?
echo "$status" > "$out/incompatible.status"
[[ $status == 1 && ! -s "$out/incompatible.out" ]]
printf '%s\n' 'Erro: perfil incompatível — Solução: confira o sistema e a placa do ensaio' \
    | cmp - "$out/incompatible.err"
"$worker" inspect > "$out/inspect.out" 2> "$out/inspect.err"
[[ ! -s "$out/inspect.err" ]]
python3 -I -B - "$out" <<'PY_INSPECT'
from pathlib import Path
import sys
sys.path.insert(0, str(Path("scripts").resolve()))
from clock_profiles import inspection, inventory, read

out = Path(sys.argv[1])
try:
    profile = inspection({name: read(out/name) for name in ("inspect.out", "inspect.err")})
    inventory(read(out/"tools"), profile[1])
except (OSError, ValueError, IndexError) as error:
    sys.exit(f"Erro: {error} — Solução: confira os registros da inspeção CUDA")
PY_INSPECT

python3 -I -B - "$out" "$consumer" "$worker" <<'PY'
from pathlib import Path
import subprocess, sys, time
out = Path(sys.argv[1])
with (out/"plain.out").open("xb") as data, (out/"plain.err").open("xb") as trace:
    start = time.monotonic_ns()
    result = subprocess.run([*sys.argv[2:], "cuda-rtx-4070-laptop"], stdout=data, stderr=trace)
    elapsed = (time.monotonic_ns() - start) // 1000
(out/"plain.status").write_text(f"{result.returncode}\n")
(out/"elapsed").write_text(f"total_us={elapsed}\n")
sys.exit(result.returncode)
PY
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/ids"
changes=$(git status --porcelain)
[[ -z "$changes" ]]
[[ "$worker_sha" == "$(sha256sum < "$worker" | cut -d' ' -f1)" ]]
[[ "$consumer_sha" == "$(sha256sum < "$consumer" | cut -d' ' -f1)" ]]
(
    cd -- "$out"
    sha256sum ids tools elapsed incompatible.out inspect.out plain.out \
        incompatible.err inspect.err plain.err incompatible.status plain.status > SHA256SUMS
)
