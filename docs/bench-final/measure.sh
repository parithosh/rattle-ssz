#!/usr/bin/env bash
# Timing phases for docs/bench-final. Every sample runs pinned to CPU 1.
# Usage: measure.sh [PHASE...]   (go rust rattle typed heldout ab gloas silver afterroot forks history; no argument runs them all)
# Paths: OUT (results), RES (pk910/ssz-benchmark res/), HELDOUT (held-out Electra/Fulu fixtures), BINS (rattle-ssz
# bench binaries at one commit: main-avx512, main-portable), HIST (history binaries <commit>-<build>), RC (the Rust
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
# The columns that say what kind of work each row timed.
kinds() { python3 "$out/kinds.py" "$@" || { log "FAILED kinds $*"; failures=$((failures + 1)); }; }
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
    kinds "$out/rust.csv" "$out/roundtrip.csv"
}

# The operations of our paths. rattle-ssz = native structs, -packed = the packed record, -generic = the old Value tree.
# structs BINARY RES CASE ROOT: whether this binary has native structs that hold this case. Where it has none (old commits, and
# block-minimal with its old limit of 32 commitments) the structs get no row, and never a packed one in its place.
structs() { local o; o=$(taskset -c $cpu "$@" 2>>"$out/stderr.log") && [[ $o == *'structs validated'* ]]; }
# ours CSV PACKED_CSV VARIANT CASE BINARY RES ROOT OP... : one series per op, structs then packed.
ours() {
    local csv=$1 packed=$2 v=$3 case=$4 bin=$5 dir=$6 root=$7 op i; shift 7
    if structs "$bin" "$dir" "$case" "$root"; then
        for op in "$@"; do for i in $(seq $samples); do sample "$csv" rattle-ssz "$v" "$case" "$op" "$bin" "$dir" "$case" "$root" "Struct$op"; done; done
    else log "no structs for $case in $v: cells left empty"; fi
    for op in "$@"; do for i in $(seq $samples); do sample "$packed" rattle-ssz-packed "$v" "$case" "$op" "$bin" "$dir" "$case" "$root" "$op"; done; done
}

phase_rattle() {
    local csv=$out/rattle.csv rt=$out/roundtrip.csv v case root i; header "$csv"; header "$rt"
    for v in avx512 portable; do
        log "rattle $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            ours "$csv" "$csv" "$v" "$case" "$bins/main-$v" "$res" "$root" HashTreeRoot Marshal Unmarshal
            for i in $(seq 10); do sample "$rt" rattle-ssz-packed "$v" "$case" RoundTrip "$bins/main-$v" "$res" "$case" "$root" RoundTrip; done
        done
    done
    kinds "$csv" "$rt"
}

# The old generic Value tree, for reference only.
phase_typed() {
    local csv=$out/rattle-typed.csv v case root op i; header "$csv"
    for v in avx512 portable; do
        log "rattle generic $v"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            for op in TypedHashTreeRoot TypedMarshal TypedUnmarshal Expand; do
                for i in $(seq 10); do sample "$csv" rattle-ssz-generic "$v" "$case" "$op" "$bins/main-$v" "$res" "$case" "$root" "$op"; done
            done
        done
    done
    kinds "$csv"
}

# Held-out Electra/Fulu inputs: ours (AVX-512 build) and libssz (both builds).
phase_heldout() {
    local csv=$out/heldout.csv case root v op i; header "$csv"
    for case in "${heldout_cases[@]}"; do
        root=$(jq -er .htr "$heldout/$case-meta.json"); log "heldout $case"
        ours "$csv" "$csv" avx512 "$case" "$bins/main-avx512" "$heldout" "$root" HashTreeRoot Marshal Unmarshal
        for v in native noavx; do for op in HashTreeRoot Marshal Unmarshal; do
            for i in $(seq 10); do sample "$csv" libssz "$v" "$case" "$op" "$rc/target-$v/release/libssz" "$heldout" "$case" "$root" "$op"; done
        done; done
    done
    kinds "$csv"
}

phase_forks() {
    local csv=$out/rattle-forks.csv v fork root; header "$csv"
    root=$(jq -er .htr "$res/state-mainnet-meta.json")
    for v in avx512 portable; do
        log "rattle forks $v"
        for fork in deneb electra fulu gloas; do
            taskset -c $cpu "$bins/main-$v" "$res" "fork-$fork" "$root" >> "$out/forks-validate.log" 2>&1 || log "FAILED validate fork-$fork $v"
            ours "$csv" "$csv" "$v" "fork-$fork" "$bins/main-$v" "$res" "$root" HashTreeRoot Marshal Unmarshal
        done
    done
    kinds "$csv"
}

# Packed and structs go to separate files: only the packed path exists at every commit.
phase_history() {
    local samples=5 csv=$out/rattle-history.csv st=$out/rattle-history-structs.csv b case root bin; header "$csv"; header "$st"
    for b in 5a547b8-portable 087f27a-portable a696062-portable 3057dac-portable cdf29cb-portable 41011f6-portable \
             47594ad-portable 000d5d5-portable cce7b00-portable 89935d8-portable 89935d8-avx512 0744c7e-avx512 49e2648-avx512 \
             a460880-avx512 226cb8a-avx512 bc0539e-avx512 94def69-avx512 5e893fe-portable 5e893fe-avx512 \
             f80370a-portable f80370a-avx512 aafe555-avx512 bba4519-portable bba4519-avx512 bc903aa-avx512 \
             0ebda3d-portable 0ebda3d-avx512; do
        bin=$hist/$b; [ -x "$bin" ] || { log "history: no binary for $b"; continue; }
        log "history $b"
        for case in "${cases[@]}"; do
            root=$(jq -er .htr "$res/$case-meta.json")
            ours "$st" "$csv" "${b#*-}@${b%%-*}" "$case" "$bin" "$res" "$root" HashTreeRoot Marshal Unmarshal
        done
    done
    kinds "$csv" "$st"
}

# Paired, interleaved rounds (pair.py). VERSION: the rattle-ssz commit of main-avx512.
pair() { log "pair $1: ${*:4}"; python3 "$out/pair.py" "$out/second-machine/pairs-$1.csv" "${VERSION:?set VERSION to the rattle-ssz commit}" "${@:2}" 2>>"$out/stderr.log" || { log "FAILED pair $1"; failures=$((failures + 1)); }; }
D=Unmarshal E=Marshal R=HashTreeRoot
codec=rattle-ssz:$D,rattle-ssz-packed:$D,libssz-native:$D,libssz-noavx:$D,rattle-ssz:$E,rattle-ssz-packed:$E,libssz-native:$E,libssz-noavx:$E
roots=rattle-ssz:$R,rattle-ssz-packed:$R,libssz-noavx:$R
phase_ab() {
    mkdir -p "$out/second-machine"
    pair deneb 12 $codec,$roots "${cases[@]}"
    pair heldout 12 $codec,$roots electra-block-{0..4}
    pair heldout 8 $codec,$roots electra-state-{0..4}
}
phase_gloas() {
    mkdir -p "$out/second-machine"
    local all=$codec,$roots,dynamic-ssz:$D,dynamic-ssz:$E,dynamic-ssz:$R
    pair gloas 12 $all gloas-block-{0..4}
    pair gloas 8 $all gloas-state-{0..4} gloas-state-big
}
phase_silver() {
    mkdir -p "$out/second-machine"
    pair silver 12 $codec,$roots,silver:Accept,silver:Root,silver:AcceptRoot,silver:Encode fulu-block-live fulu-block-{0,2,4} gloas-block-{0,2,4}
    pair silver 8 $codec,$roots,silver:LoadRoot,silver:LoadBlsRoot,silver:Encode,silver:CachedRoot,silver:Change1Root,silver:Change1,silver:ChangeSlotRoot,silver:ChangeSlot {fulu,gloas}-state-{100k,sanity}
}
# Large states decoded and encoded with each call timed alone: with no root, and right after the root of another copy.
# main-avx512 must include bench-after-root.patch. libssz's native-codec hashes without AVX, off the clock (rust-build.sh).
phase_afterroot() {
    mkdir -p "$out/second-machine"
    local o jobs=
    for o in UnmarshalNoRoot UnmarshalAfterRoot MarshalNoRoot MarshalAfterRoot; do
        jobs+=rattle-ssz:$o,libssz-native-codec:$o,libssz-noavx:$o,
    done
    pair afterroot 12 "${jobs%,}" state-mainnet gloas-state-big
}

failures=0
phases=("$@"); [ ${#phases[@]} -eq 0 ] && phases=(go rust rattle typed heldout ab gloas silver afterroot forks history)
for p in "${phases[@]}"; do declare -F "phase_$p" >/dev/null || { echo "unknown phase $p" >&2; exit 2; }; phase_$p; done
log "phases done: ${phases[*]}; failed samples: $failures"
[ $failures -eq 0 ]
