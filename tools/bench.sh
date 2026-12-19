#!/usr/bin/env bash
# Use the upstream Deneb bytes and roots, keeping fixture I/O outside the timer.
set -euo pipefail
res=$(realpath "${1:?pass the ssz-benchmark/res directory}")
cd "$(dirname "$0")/.."
bazel build --override_module=rattle="${RATTLE:-$HOME/rattle/rattle}" //bench:deneb
for case in block-mainnet block-minimal state-mainnet state-minimal; do
    root=$(jq -er .htr "$res/$case-meta.json")
    for op in Marshal Unmarshal HashTreeRoot; do
        for ((i=0; i<${COUNT:-10}; i++)); do
            taskset -c "${CPU:-1}" bazel-bin/bench/deneb "$res" "$case" "$root" "$op"
        done
    done
done
