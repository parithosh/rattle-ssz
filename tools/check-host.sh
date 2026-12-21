#!/usr/bin/env bash
# Behavior only: rustc cannot check Rattle contracts.
set -euo pipefail
fixtures=$(realpath "${1:?pass the extracted fixtures/ssz directory}")
cd "$(dirname "$0")/../src"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 ../tools/vectors.py "$fixtures" > "$work/vectors.rs"
diff -u vectors.rs "$work/vectors.rs"
strip_contracts() {
    sed 's/^[ ]*ensures {.*};$/;/; /^[ ]*\(ensures\|requires\) {$/,/^[ ]*}$/d; /^#!\[dialect/d; /^[ ]*#\[total\]/d; /^[ ]*ghost /d; /^[ ]*ensures /d; /^[ ]*requires /d; /^[ ]*total_if /d; /^[ ]*panics_only_if /d; /^impl.* core::marker::Model /,/^}/d; /^impl Drop for /,/^}/d; /^[ ]*for "x86-64[^"]*" {$/,/^    }$/d; s/^\(pub(crate) \)\{0,1\}asm fn /\1fn /' "$1"
}
strip_contracts merkle.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/merkle.rs"
strip_contracts codec.rt > "$work/codec.rs"
strip_contracts deneb.rt > "$work/deneb.rs"
strip_contracts forks.rt > "$work/forks.rs"
strip_contracts sha256.rt > "$work/sha256.rs"
for m in gindex stream typed defaults json streaming expr views hashing hashing_toy compressed ext; do strip_contracts $m.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/$m.rs"; done
strip_contracts packed/hash.rt > "$work/hash.rs"
strip_contracts packed.rt | sed "s@^mod hash;@#[path = \"$work/hash.rs\"] mod hash;@" > "$work/packed.rs"
{
    echo '#![feature(portable_simd)]'
    strip_contracts lib.rt | sed -E "s@^(pub )?mod (merkle|codec|deneb|forks|sha256|packed|gindex|stream|typed|defaults|json|streaming|expr|views|hashing|hashing_toy|compressed|ext);@#[path = \"$work/\2.rs\"] \1mod \2;@"
} | rustc --edition 2024 --test --crate-name ssz - -o "$work/check"
"$work/check" --quiet
