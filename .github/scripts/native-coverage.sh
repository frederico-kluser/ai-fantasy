#!/usr/bin/env bash
# Host only. Instrumented NVPTX is never substituted by a CPU run.
set -euo pipefail
base=$(git rev-parse --verify --end-of-options "${1:?missing diff base}^{commit}")
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT
nightly='nightly-2026-12-20'
llvm=$(rustc +"$nightly" --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin
export CARGO_TARGET_DIR="$out/target" LLVM_PROFILE_FILE="$out/native-%p-%m.profraw"
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 RUST_TEST_THREADS=1
export RUSTFLAGS="-Cinstrument-coverage -Zcoverage-options=branch"

cargo +"$nightly" test --workspace --tests --frozen --message-format=json > "$out/tests" ||
  { tail -40 "$out/tests"; exit 1; }
jq -Rr 'fromjson? | select(.reason=="compiler-artifact" and .executable!=null) | .executable' \
  "$out/tests" | sort -u > "$out/targets"
args=()
while IFS= read -r binary; do args+=(--object "$binary"); done < "$out/targets"
test "${#args[@]}" -gt 0
"$llvm/llvm-profdata" merge -sparse "$out"/*.profraw -o "$out/host.profdata"
"$llvm/llvm-cov" export -format=lcov -instr-profile="$out/host.profdata" "${args[@]}" \
  -ignore-filename-regex='/(tests|target|rustc)/|/.cargo/|/.rustup/' > "$out/host.lcov"

git diff --no-renames --no-color -U0 "$base" -- crates xtask/src > "$out/changes"
awk -v root="$PWD/" -f .github/scripts/native-coverage.awk "$out/changes" "$out/host.lcov"
