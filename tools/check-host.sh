#!/usr/bin/env bash
# Behavior only: rustc cannot check Rattle contracts.
#   tools/check-host.sh FIXTURES [aarch64|riscv64]
# With an architecture, the same tests run there under qemu-user (needs its cross gcc and `rustup target add`).
set -euo pipefail
fixtures=$(realpath "${1:?pass the extracted fixtures/ssz directory}")
cd "$(dirname "$0")/../src"
POOL=$PWD/../tools/crate/pool.rs
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 ../tools/vectors.py "$fixtures" > "$work/vectors.rs"
diff -u vectors.rs "$work/vectors.rs"
strip_contracts() {
    sed 's/^[ ]*ensures {.*};$/;/; /^[ ]*\(ensures\|requires\) {$/,/^[ ]*}$/d; /^#!\[dialect/d; /^[ ]*#\[total\]/d; /^[ ]*#\[partial\]/d; /^[ ]*#\[never_panics\]/d; s/use pool::Pool;/use crate::pool::Pool;/; s/use std::algebra::/use crate::pool::algebra::/; /^[ ]*ghost /d; /^[ ]*ensures /d; /^[ ]*requires /d; /^[ ]*total_if /d; /^[ ]*panics_only_if /d; /^impl.* core::marker::Model /,/^}/d; /^impl\(<[^>]*>\)\{0,1\} Drop for /,/^}/d; /^#\[keyed_by(/d; /^[ ]*for "x86-64[^"]*" {$/,/^    }$/d; s/^\(pub(crate) \)\{0,1\}asm fn /\1fn /; /^[ ]*prove! /d; s/ + Drop>/>/g' "$1"
}
strip_contracts merkle.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/merkle.rs"
strip_contracts codec.rt > "$work/codec.rs"
strip_contracts deneb.rt > "$work/deneb.rs"
strip_contracts forks.rt > "$work/forks.rs"
strip_contracts sha256.rt > "$work/sha256.rs"
for m in preset gindex paths stream typed defaults json streaming expr tags views chunked chunked_toy recursive overlap flat hashing hashing_toy flow_toy contract_tests compressed ext; do strip_contracts $m.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/$m.rs"; done
strip_contracts packed/hash.rt > "$work/hash.rs"
for f in phase0 altair bellatrix capella deneb electra fulu gloas examples widths flow; do strip_contracts structs/$f.rt > "$work/structs_$f.rs"; done
strip_contracts structs.rt | sed -E "s@^(pub|pub\(crate\)) mod (phase0|altair|bellatrix|capella|deneb|electra|fulu|gloas|examples|widths|flow);@#[path = \"$work/structs_\2.rs\"] \1 mod \2;@" > "$work/structs.rs"
for f in cached/*.rt; do strip_contracts $f > "$work/cached_$(basename $f .rt).rs"; done
strip_contracts cached.rt | sed -E "s@^(pub(\(crate\))?) mod ([a-z]+);@#[path = \"$work/cached_\3.rs\"] \1 mod \3;@" > "$work/cached.rs"
for f in phase0 altair bellatrix capella deneb electra fulu gloas; do strip_contracts borrowed/$f.rt | sed '/^#\[keyed_by(/d' > "$work/borrowed_$f.rs"; done
strip_contracts borrowed.rt | sed '/^#\[keyed_by(/d' | sed -E "s@^pub mod (phase0|altair|bellatrix|capella|deneb|electra|fulu|gloas);@#[path = \"$work/borrowed_\1.rs\"] pub mod \1;@" > "$work/borrowed.rs"
strip_contracts packed.rt | sed "s@^mod hash;@#[path = \"$work/hash.rs\"] mod hash;@" > "$work/packed.rs"
{
    echo '#![feature(portable_simd)]'
    echo "#[path = \"$POOL\"] mod pool;"
    strip_contracts lib.rt | sed -E "s@^(pub )?mod (merkle|codec|deneb|forks|sha256|packed|preset|gindex|paths|stream|typed|defaults|json|streaming|expr|tags|views|chunked|chunked_toy|recursive|overlap|flat|hashing|hashing_toy|flow_toy|contract_tests|compressed|ext|structs|cached|borrowed);@#[path = \"$work/\2.rs\"] \1mod \2;@"
} > "$work/lib.rs"
case "${2:-}" in
    "") flags=() run=() ;;
    aarch64) flags=(--target aarch64-unknown-linux-gnu -C linker=aarch64-linux-gnu-gcc) run=(qemu-aarch64 -L /usr/aarch64-linux-gnu) ;;
    riscv64) flags=(--target riscv64gc-unknown-linux-gnu -C linker=riscv64-linux-gnu-gcc) run=(qemu-riscv64 -L /usr/riscv64-linux-gnu) ;;
    *) echo "unknown architecture $2" >&2; exit 2 ;;
esac
rustc --edition 2024 --test --crate-name ssz "${flags[@]}" - -o "$work/check" < "$work/lib.rs"
"${run[@]}" "$work/check" --quiet
if [ -z "${2:-}" ]; then
    # Roots of long lists of small items, in 60 MB of address space.
    (ulimit -v 60000; MALLOC_ARENA_MAX=1 "$work/check" --quiet --test-threads=1 long_lists_of_ --skip in_a_tree --skip that_change)
    # A tree keeps 48 bytes for each of its nodes, so these two take 72 MB.
    for t in in_a_tree that_change; do (ulimit -v 76000; MALLOC_ARENA_MAX=1 "$work/check" --quiet "$t"); done
fi
