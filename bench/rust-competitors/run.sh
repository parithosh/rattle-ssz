#!/usr/bin/env bash
# Runs every Rust competitor on every Deneb fixture and operation, COUNT times
# each, pinned to one CPU as tools/bench.sh pins rattle. Prints
# <library>,<case>,<op>,<ns> lines; fixture I/O stays outside the timer.
set -euo pipefail
res=$(realpath "${1:?pass the ssz-benchmark/res directory}")
cd "$(dirname "$0")"
# target-cpu=native unless RUSTFLAGS is set; see the README for orbs where
# native code makes SHA-NI hashing pathologically slow.
export RUSTFLAGS="${RUSTFLAGS--C target-cpu=native}"
libraries=(lighthouse ssz-rs grandine libssz)
# Build each library on its own so that Cargo does not unify one library's
# dependency features into another's.
for library in "${libraries[@]}"; do
    cargo build --quiet --release --locked -p "$library-bench"
done
for library in "${libraries[@]}"; do
    for case in block-mainnet block-minimal state-mainnet state-minimal; do
        root=$(jq -er .htr "$res/$case-meta.json")
        for op in Marshal Unmarshal HashTreeRoot; do
            for ((i=0; i<${COUNT:-10}; i++)); do
                taskset -c "${CPU:-1}" "target/release/$library" "$res" "$case" "$root" "$op" |
                    awk -v l="$library" -v c="$case" '$NF == "ns/op" { print l "," c "," $1 "," $3 }'
            done
        done
    done
done
