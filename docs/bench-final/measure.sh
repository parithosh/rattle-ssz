#!/usr/bin/env bash
# Timing phases for docs/bench-final. Every sample runs pinned to CPU 1.
# Usage: measure.sh [PHASE...]   (go rust rattle typed heldout forks history ab ties; no argument runs them all)
# Paths: OUT (results), RES (pk910/ssz-benchmark res/), HELDOUT (held-out Electra/Fulu fixtures), BINS (rattle-ssz
# bench binaries at f80370a: main-avx512, main-portable), HIST (history binaries <commit>-<build>), RC (the Rust
# competitor harness, built as target-native and target-noavx), SSZ_BENCH (the ssz-benchmark checkout).
set -uo pipefail
out=${OUT:-$(cd "$(dirname "$0")" && pwd)}
res=${RES:-$HOME/ssz-benchmark/res}
heldout=${HELDOUT:-$HOME/heldout}
bins=${BINS:-$HOME/bins}
hist=${HIST:-$HOME/hist/bin}
rc=${RC:-$HOME/rc}
cpu=1
mkdir -p "$out"
cases=(block-mainnet block-minimal state-mainnet state-minimal)
heldout_cases=(electra-block-{0..4} fulu-block-{0..4} electra-state-{0..4})
log() { echo "$(date -u +%FT%TZ) $*" | tee -a "$out/run.log"; }

# Wall clock minus uptime, in seconds. It is constant while the orb runs and jumps when the orb was paused.
clock_offset() { awk -v now="$(date +%s.%N)" '{ printf "%d", now - $1 }' /proc/uptime; }

# sample CSV LIBRARY VARIANT CASE OP COMMAND... : one run, one row. A series that already has $samples rows is
# skipped, so a phase can be resumed, or a series rerun after its rows are removed.
samples=10
sample() {
    local csv=$1 lib=$2 variant=$3 case=$4 op=$5; shift 5
    local output status line before moved
    [ "$(grep -c "^$lib,$variant,$case,$op," "$csv")" -ge $samples ] && return
    # A row counts only if the process exits 0: every binary checks its result (bytes and root) after timing.
    while :; do
        before=$(clock_offset)
        output=$(taskset -c $cpu "$@" 2>>"$out/stderr.log"); status=$?
        moved=$(( $(clock_offset) - before ))
        [ ${moved#-} -le 2 ] && break
        log "PAUSED during $lib $variant $case $op (clock moved ${moved}s): sample dropped and retried"
    done
    line=$(awk '$NF == "ns/op" { print $3 }' <<< "$output")
    if [ $status -eq 0 ] && [ -n "$line" ]; then echo "$lib,$variant,$case,$op,$line" >> "$csv"
    else log "FAILED $lib $variant $case $op (exit $status)"; failures=$((failures + 1)); fi
}
header() { [ -f "$1" ] || echo "library,variant,case,op,sample_ns" > "$1"; }
# RoundTrip rows go to roundtrip.csv so rust.csv and rattle.csv keep bench-clean's three ops.
csv_for() { if [ "$2" = RoundTrip ]; then echo "$out/roundtrip.csv"; else echo "$1"; fi; }

phase_go() {
    log "go: pk910/ssz-benchmark $(git -C ${SSZ_BENCH:-$HOME/ssz-benchmark} rev-parse HEAD)"
    cd ${SSZ_BENCH:-$HOME/ssz-benchmark}
    rm -f ./*_results.txt
    PATH=$HOME/goroot/bin:$PATH GOTOOLCHAIN=local CGO_ENABLED=1 BENCH_CPUS=$cpu BENCH_COUNT=10 scripts/run-benchmarks.sh >> "$out/run.log" 2>&1
    mkdir -p "$out/go-raw"; cp ./*_results.txt "$out/go-raw/"
    grep -l FAIL "$out"/go-raw/*_results.txt && log "FAILED: a Go benchmark reported FAIL"
    log "go done"
}

phase_rust() {
    header "$out/rust.csv"; header "$out/roundtrip.csv"
    for v in native noavx; do
        for l in lighthouse ssz-rs grandine libssz; do
            local bin=$rc/target-$v/release/$l
            [ -x "$bin" ] || { log "missing $bin"; continue; }
            log "rust $l $v"
            for case in "${cases[@]}"; do
                root=$(jq -er .htr "$res/$case-meta.json")
                for op in HashTreeRoot Marshal Unmarshal RoundTrip; do
                    for i in $(seq 10); do sample "$(csv_for "$out/rust.csv" $op)" "$l" "$v" "$case" "$op" "$bin" "$res" "$case" "$root" "$op"; done
                done
            done
        done
    done
}

phase_rattle() {
    header "$out/rattle.csv"; header "$out/roundtrip.csv"
    for v in avx512 portable; do
        log "rattle main $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in HashTreeRoot Marshal Unmarshal RoundTrip; do
                for i in $(seq 10); do sample "$(csv_for "$out/rattle.csv" $op)" rattle-ssz "$v" "$case" "$op" "$bins/main-$v" "$res" "$case" "$root" "$op"; done
            done
        done
    done
}

# Packed ops, the generated native structs (Struct*), and the old generic Value path (Typed*, Expand), one binary.
phase_typed() {
    local csv=$out/rattle-typed.csv; header "$csv"
    for v in avx512 portable; do
        log "rattle typed $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in HashTreeRoot Marshal Unmarshal StructHashTreeRoot StructMarshal StructUnmarshal \
                      TypedHashTreeRoot TypedMarshal TypedUnmarshal Expand; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "$case" "$op" "$bins/main-$v" "$res" "$case" "$root" "$op"; done
            done
        done
    done
}

# Held-out Electra/Fulu inputs: ours (packed and structs, AVX-512 build) and libssz (both builds), 10 samples each.
phase_heldout() {
    local csv=$out/heldout.csv; header "$csv"
    for case in "${heldout_cases[@]}"; do
        root=$(jq -er .htr "$heldout/$case-meta.json")
        log "heldout $case"
        for v in avx512; do
            for op in HashTreeRoot Marshal Unmarshal RoundTrip StructHashTreeRoot StructMarshal StructUnmarshal; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "$case" "$op" "$bins/main-$v" "$heldout" "$case" "$root" "$op"; done
            done
        done
        for v in native noavx; do
            for op in HashTreeRoot Marshal Unmarshal RoundTrip; do
                for i in $(seq 10); do sample "$csv" libssz "$v" "$case" "$op" "$rc/target-$v/release/libssz" "$heldout" "$case" "$root" "$op"; done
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
            taskset -c $cpu "$bins/main-$v" "$res" "fork-$fork" "$root" >> "$out/forks-validate.log" 2>&1 || log "FAILED validate fork-$fork $v"
            for op in HashTreeRoot Marshal Unmarshal; do
                for i in $(seq 10); do sample "$csv" rattle-ssz "$v" "fork-$fork" "$op" "$bins/main-$v" "$res" "fork-$fork" "$root" "$op"; done
            done
        done
    done
}

phase_history() {
    local samples=5 csv=$out/rattle-history.csv; header "$csv"
    for b in 5a547b8-portable 087f27a-portable a696062-portable 3057dac-portable cdf29cb-portable 41011f6-portable \
             47594ad-portable 000d5d5-portable cce7b00-portable 89935d8-portable 89935d8-avx512 0744c7e-avx512 49e2648-avx512 \
             a460880-avx512 226cb8a-avx512 bc0539e-avx512 94def69-avx512 5e893fe-portable 5e893fe-avx512 \
             f80370a-portable f80370a-avx512; do
        local bin=$hist/$b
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

# Paired, interleaved runs with ab.py (second-machine/ in bench-clean's layout). ours-structs is the AVX-512 binary
# with SSZ_STRUCTS=1, which runs the native structs under the suite's op names.
phase_ab() {
    local sm=$out/second-machine ab=$out/ab.py o=$bins/main-avx512 s=$bins/structs-avx512
    local ln=$rc/target-native/release/libssz la=$rc/target-noavx/release/libssz
    local h; h=$(IFS=,; echo "${heldout_cases[*]}")
    mkdir -p "$sm"
    printf '#!/bin/sh\nSSZ_STRUCTS=1 exec %s "$@"\n' "$o" > "$s"; chmod +x "$s"
    log "ab roundtrip"
    AB_RAW=$sm/roundtrip.raw python3 $ab --cpu $cpu --res "$res" --rounds 10 --ops RoundTrip ours=$o libssz-native=$ln libssz-noavx=$la > "$sm/roundtrip.txt" 2>>"$out/stderr.log" || log "FAILED ab roundtrip"
    log "ab htr"
    AB_RAW=$sm/htr.raw python3 $ab --cpu $cpu --res "$res" --rounds 15 --ops HashTreeRoot ours=$o libssz-noavx=$la > "$sm/htr.txt" 2>>"$out/stderr.log" || log "FAILED ab htr"
    log "ab structs (Deneb)"
    AB_RAW=$sm/structs.raw python3 $ab --cpu $cpu --res "$res" --rounds 5 ours=$o ours-structs=$s libssz-native=$ln libssz-noavx=$la > "$sm/structs.txt" 2>>"$out/stderr.log" || log "FAILED ab structs"
    log "ab heldout"
    AB_RAW=$sm/heldout.raw python3 $ab --cpu $cpu --res "$heldout" --rounds 5 --cases "$h" --ops HashTreeRoot,Marshal,Unmarshal ours=$o ours-structs=$s libssz-native=$ln libssz-noavx=$la > "$sm/heldout.txt" 2>>"$out/stderr.log" || log "FAILED ab heldout"
    AB_RAW=$sm/heldout.raw python3 $ab --cpu $cpu --res "$heldout" --rounds 5 --cases "$h" --ops RoundTrip ours=$o libssz-native=$ln libssz-noavx=$la >> "$sm/heldout.txt" 2>>"$out/stderr.log" || log "FAILED ab heldout roundtrip"
}

# The cases that were close to libssz on the development machine, fixed before this run: 20 paired rounds each.
phase_ties() {
    local sm=$out/second-machine o=$bins/main-avx512 s=$bins/structs-avx512
    local ln=$rc/target-native/release/libssz la=$rc/target-noavx/release/libssz t case op dir
    : > "$sm/ties.txt"
    for t in electra-block-4:HashTreeRoot electra-block-2:Unmarshal block-mainnet:Marshal state-minimal:Marshal; do
        case=${t%:*}; op=${t#*:}; dir=$res; [[ $case = electra-* ]] && dir=$heldout
        log "ties $case $op"
        AB_RAW=$sm/ties.raw python3 "$out/ab.py" --cpu $cpu --res "$dir" --rounds 20 --cases "$case" --ops "$op" ours=$o ours-structs=$s libssz-native=$ln libssz-noavx=$la >> "$sm/ties.txt" 2>>"$out/stderr.log" || log "FAILED ties $case $op"
    done
}

failures=0
phases=("$@"); [ ${#phases[@]} -eq 0 ] && phases=(go rust rattle typed heldout forks history ab ties)
for p in "${phases[@]}"; do declare -F "phase_$p" >/dev/null || { echo "unknown phase $p" >&2; exit 2; }; phase_$p; done
log "phases done: ${phases[*]}; failed samples: $failures"
[ $failures -eq 0 ]
