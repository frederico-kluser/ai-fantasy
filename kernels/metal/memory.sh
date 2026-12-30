#!/bin/bash
# VRM-01 on the M1. Use the existing supervisor, one process at a time.
set -euo pipefail
umask 077

if [[ $# != 1 || -z ${1:-} ]]; then
    echo 'Erro: destino inválido — Solução: use bash kernels/metal/memory.sh DIRETÓRIO_NOVO' >&2
    exit 2
fi
root=$(cd "$(dirname "$0")/../.." && pwd -P)
guard="$root/target/debug/hc-guard"
if [[ ! -f $guard || ! -x $guard ]]; then
    echo 'Erro: hc-guard ausente — Solução: compile o supervisor da revisão ensaiada' >&2
    exit 3
fi
out=$1
if ! mkdir -- "$out"; then
    echo 'Erro: destino indisponível — Solução: escolha um diretório novo em uma pasta gravável' >&2
    exit 1
fi
printf 'case\trows\twidth\treader\texit\tlog\n' > "$out/cases.tsv"

# Rebuild the HCVM layout and lifetimes independently from the worker.
# A successful exit alone cannot prove that the telemetry reached the log.
readonly telemetry='
    function number(field, name,    value) {
        if (field !~ ("^" name "=(0|[1-9][0-9]*)$")) exit 1
        value = substr(field, length(name) + 2)
        if (length(value) > 15) exit 1
        return value + 0
    }
    function context_bytes(field, name,    bytes) {
        bytes = number(field, name)
        if (bytes <= 0 || bytes > 536870912) exit 1
        return bytes
    }
    function align(size, grain) { return grain * int((size + grain - 1) / grain) }
    function active(cost, step,    i, total) {
        for (i = 1; i <= buffers; i++) {
            if (first[i] <= step && step <= last[i]) total += cost[i]
        }
        return total
    }
    BEGIN {
        reader = (job == 9)
        launches = reader ? 3 : 2
        middle = reader ? "9 10 92 11" : "10 92"
        grants = split("1 2 3 90 4 6 91 7 8 " middle " 93 94 5", grant)
        split("upload index step publish download", phase)
        names = "root published index next scratch" (reader ? " queue" : "")
        buffers = split(names, buffer)
        split("2 3 4 7 8 9", permit)
        # First and last phase of each buffer in the same order.
        split("1 1 2 3 3 3", first)
        split(reader ? "5 4 3 5 3 5" : "5 3 3 5 3", last)
        wanted[1] = 112
        wanted[2] = wanted[4] = wanted[6] = align(align(rows, 8) + 10 * rows, 8)
        wanted[3] = 4 * rows
        wanted[5] = 8 * rows
    }
    $1 != "Metal" { exit 1 }
    $2 == "supervisor" {
        if (NF != 6 || $3 != "grant=" grant[++g]) exit 1
        rss = number($4, "rss")
        if (rss <= 0 || rss > 4294967296 || number($5, "available") <= 10737418240) exit 1
        now = number($6, "elapsed_us")
        if (now < elapsed || now >= 10000000) exit 1
        elapsed = now
        next
    }
    $2 ~ /^context=/ {
        if (NF != 7 || g != 1 || ++contexts != 1) exit 1
        context_bytes($2, "context")
        baseline = context_bytes($3, "baseline")
        if (number($4, "recommended") <= 0 || number($5, "max") <= 0) exit 1
        context_bytes($6, "pipeline")
        context_bytes($7, "queue")
        next
    }
    $2 ~ /^buffer=/ {
        if (NF != 5 || $2 != "buffer=" buffer[++b] || grant[g] != permit[b]) exit 1
        requested[b] = number($3, "requested")
        allocated[b] = number($4, "allocated")
        reserved[b] = number($5, "reserved")
        if (requested[b] != wanted[b] || reserved[b] != align(wanted[b], 2097152)) exit 1
        if (allocated[b] < requested[b] || allocated[b] > reserved[b]) exit 1
        next
    }
    $2 ~ /^phase=/ {
        if (NF != 8 || $2 != "phase=" phase[++p] || grant[g] != 89 + p) exit 1
        price = number($3, "price")
        live = number($4, "live")
        delta = number($5, "delta")
        current = number($6, "current")
        host = number($7, "host_price")
        staging = number($8, "staging")
        if (live != active(allocated, p) || price != active(reserved, p)) exit 1
        if (delta > price || current != baseline + delta) exit 1
        if (staging != (p == 1 ? requested[2] : 0) || staging > host) exit 1
        next
    }
    $2 == "released=1" && $3 == "launches=" launches {
        if (NF != 4 || p != 5 || grant[g] != 94 || number($4, "after") != baseline) exit 1
        released++; next
    }
    $2 == "device=Apple" && $3 == "M1" && $4 == "job=" job &&
        $5 == "rows=" rows && $6 == "width=" width && NF == 6 && g == grants { device++; next }
    { exit 1 }
    END {
        if (g != grants || p != 5 || released != 1 || device != 1) exit 1
        if (contexts != 1 || b != buffers) exit 1
    }
'

valid_run() {
    LC_ALL=C awk -v job="$1" -v rows="$2" -v width="$3" "$telemetry" < "$4"
}

valid_refusal() {
    local error='Erro: falha Metal (Input) — Solução: confira a GPU, os limites e a compilação local'
    case "$2" in
        381301) error='Erro: lote recusado, a fase step pede 20971520 bytes e o teto Buffers aceita 16777216, faltam 4194304 — Solução: o maior perfil admissível tem 381300 linhas' ;;
        190650) error='Erro: lote recusado, a fase step pede 18874368 bytes e o teto Buffers aceita 16777216, faltam 2097152 — Solução: o maior perfil admissível tem 190649 linhas' ;;
    esac
    printf '%s\n' "$error" | cmp -s - "$1"
}

collect_case() {
    local name=$1 rows=$2 width=$3 reader=$4 job=8 status=0
    local log="$out/$name.log"
    set -- "$guard" metal-memory "$rows" "$width"
    if [[ $reader == true ]]; then
        set -- "$@" --reader
        job=9
    fi
    "$@" > "$log" 2>&1 || status=$?
    printf '%s\t%s\t%s\t%s\t%s\t%s.log\n' "$name" "$rows" "$width" "$reader" "$status" "$name" >> "$out/cases.tsv"
    if [[ $name == refused-* || $name == geometry ]]; then
        if [[ $status == 1 ]] && valid_refusal "$log" "$rows"; then return 0; fi
    elif [[ $status == 0 ]] && valid_run "$job" "$rows" "$width" "$log"; then
        return 0
    fi
    printf 'Erro: coleta interrompida em %s — Solução: confira %s antes de repetir a prova\n' "$name" "$log" >&2
    return 1
}

# Match the v2 attachment names and its order for direct comparison.
collect_case manual-5 5 64 false
collect_case manual-5-reader 5 64 true
collect_case refused-false-0 0 64 false
collect_case refused-false-381301 381301 64 false
collect_case refused-true-0 0 64 true
collect_case refused-true-190650 190650 64 true
collect_case geometry 33 63 true
for reader in false true; do
    limit=381300
    if [[ $reader == true ]]; then limit=190649; fi
    for rows in 1 31 32 33 4096 65536 "$limit"; do
        for width in 64 128 256; do
            collect_case "ok-$reader-$rows-$width" "$rows" "$width" "$reader"
        done
    done
done
printf 'Coleta concluída em %s/cases.tsv\n' "$out"
