#!/usr/bin/env bash
# Timing phases for docs/bench-clean. Every sample runs pinned to CPU 1.
# Usage: measure.sh [PHASE...]   (go rust rattle typed forks history; no argument runs them all)
# Paths: OUT (results), RES (pk910/ssz-benchmark res/), BINS (built rattle-ssz binaries), RC (the Rust
# competitor harness, built as target-native and target-noavx), SSZ_BENCH (the ssz-benchmark checkout).
set -uo pipefail
out=${OUT:-$(cd "$(dirname "$0")" && pwd)}
res=${RES:-$HOME/ssz-benchmark/res}
bins=${BINS:-$HOME/bins}
cpu=1
mkdir -p "$out"
cases=(block-mainnet block-minimal state-mainnet state-minimal)
log() { echo "$(date -u +%FT%TZ) $*" | tee -a "$out/run.log"; }

# sample CSV LIBRARY VARIANT CASE OP COMMAND... : one run, one row.
sample() {
    local csv=$1 lib=$2 variant=$3 case=$4 op=$5; shift 5
    local output status line
    # A row counts only if the process exits 0: every binary checks its result (bytes and root) after timing.
    output=$(taskset -c $cpu "$@" 2>>"$out/stderr.log"); status=$?
    line=$(awk '$NF == "ns/op" { print $3 }' <<< "$output")
    if [ $status -eq 0 ] && [ -n "$line" ]; then echo "$lib,$variant,$case,$op,$line" >> "$csv"
    else log "FAILED $lib $variant $case $op (exit $status)"; failures=$((failures + 1)); fi
}
header() { [ -f "$1" ] || echo "library,variant,case,op,sample_ns" > "$1"; }

phase_go() {
    log "go: pk910/ssz-benchmark $(git -C ${SSZ_BENCH:-$HOME/ssz-benchmark} rev-parse HEAD)"
    cd ${SSZ_BENCH:-$HOME/ssz-benchmark}
    rm -f ./*_results.txt
    PATH=$HOME/goroot/bin:$PATH GOTOOLCHAIN=local CGO_ENABLED=1 BENCH_CPUS=$cpu BENCH_COUNT=10 scripts/run-benchmarks.sh >> "$out/run.log" 2>&1
    mkdir -p "$out/go-raw"; cp ./*_results.txt "$out/go-raw/"
    log "go done"
}

phase_rust() {
    local csv=$out/rust.csv; header "$csv"
    for v in native noavx; do
        for l in lighthouse ssz-rs grandine libssz; do
            local bin=${RC:-$HOME/rc}/target-$v/release/$l
            [ -x "$bin" ] || { log "missing $bin"; continue; }
            log "rust $l $v"
            for case in "${cases[@]}"; do
                root=$(jq -er .htr "$res/$case-meta.json")
                for op in HashTreeRoot Marshal Unmarshal; do
                    for i in $(seq 10); do sample "$csv" "$l" "$v" "$case" "$op" "$bin" "$res" "$case" "$root" "$op"; done
                done
            done
        done
    done
}

phase_rattle() {
    local csv=$out/rattle.csv; header "$csv"
    for v in avx512 portable; do
        log "rattle main $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in HashTreeRoot Marshal Unmarshal; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "$case" "$op" "$bins/main-$v" "$res" "$case" "$root" "$op"; done
            done
        done
    done
}

phase_typed() {
    local csv=$out/rattle-typed.csv; header "$csv"
    for v in avx512 portable; do
        log "rattle typed $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in HashTreeRoot Marshal Unmarshal TypedHashTreeRoot TypedMarshal TypedUnmarshal Expand; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "$case" "$op" "$bins/branch-$v" "$res" "$case" "$root" "$op"; done
            done
        done
    done
}

phase_forks() {
    local csv=$out/rattle-forks.csv; header "$csv"
    root=$(jq -er .htr "$res/state-mainnet-meta.json")
    for v in avx512 portable; do
        log "rattle forks $v"
        for fork in deneb electra fulu gloas; do
            taskset -c $cpu "$bins/branch-$v" "$res" "fork-$fork" "$root" >> "$out/forks-validate.log" 2>&1 || log "FAILED validate fork-$fork $v"
            for op in HashTreeRoot Marshal Unmarshal; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "fork-$fork" "$op" "$bins/branch-$v" "$res" "fork-$fork" "$root" "$op"; done
            done
        done
    done
}

phase_history() {
    local csv=$out/rattle-history.csv; header "$csv"
    for b in 5a547b8-portable 087f27a-portable a696062-portable 3057dac-portable cdf29cb-portable 41011f6-portable \
             47594ad-portable 000d5d5-portable cce7b00-portable 89935d8-portable 89935d8-avx512 0744c7e-avx512 49e2648-avx512; do
        local bin=$HOME/hist/bin/$b
        [ -x "$bin" ] || { log "history: no binary for $b"; continue; }
        log "history $b"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in HashTreeRoot Marshal Unmarshal; do
                for i in $(seq 5); do sample "$csv" rattle-ssz "${b#*-}@${b%%-*}" "$case" "$op" "$bin" "$res" "$case" "$root" "$op"; done
            done
        done
    done
}

failures=0
phases=("$@"); [ ${#phases[@]} -eq 0 ] && phases=(go rust rattle typed forks history)
for p in "${phases[@]}"; do declare -F "phase_$p" >/dev/null || { echo "unknown phase $p" >&2; exit 2; }; phase_$p; done
log "phases done: ${phases[*]}; failed samples: $failures"
[ $failures -eq 0 ]
