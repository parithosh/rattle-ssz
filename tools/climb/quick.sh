#!/usr/bin/env bash
# Fast local checks for a worker's tree. Only `nanoclimb-eval` gives the official verdict and score.
#   quick.sh spec              check-spec on this tree (about 30 s; must report 0 not)
#   quick.sh trial [GOAL]      Rattle's contract trial on this tree: proves every goal, or only GOAL (1-3 min)
#   quick.sh test              host tests and fixture vectors, contracts stripped (about 30 s)
#   quick.sh bench CASE OP     host-rustc timing of one case, contracts stripped: a proxy, not the score
#                              CASE: block-mainnet|block-minimal|state-mainnet|state-minimal
#                              OP: HashTreeRoot|Marshal|Unmarshal
set -euo pipefail
tree=$(pwd)
climb=${CLIMB_HOME:-/home/user/climb}
rattle=${RATTLE:-/home/user/rattle/rattle}
scratch=${TMPDIR:-/tmp}/quick; mkdir -p "$scratch"
source "$HOME/.cargo/env"
case "${1:-}" in
spec)
    TMPDIR=$scratch tools/check-spec.sh "$rattle" "$climb/ethlib/tree" > "$scratch/spec.txt" 2>&1 || true
    rg -v '0 rejected, 0 with holes' "$scratch/spec.txt" | rg ':[0-9]+:[0-9]+: |libraries checked|axiom:|rejected' | sed 's@.*/tmp\.[A-Za-z0-9]*/@@' | head -60
    ;;
trial)
    # One unpacked kit is shared read-only; each tree gets its own sources and state (a few MB).
    shared=$climb/devkit/ssz.dev.runfiles
    kit=$scratch/dev/ssz.dev.runfiles
    rm -rf "$scratch/dev"; mkdir -p "$kit/_main"
    for e in "$shared"/*; do [ "$(basename "$e")" = _main ] || ln -s "$e" "$kit/"; done
    for e in "$shared"/_main/*; do case $(basename "$e") in src|specs|proofs) ;; *) ln -s "$e" "$kit/_main/" ;; esac; done
    for d in src specs proofs; do cp -r "$tree/$d" "$kit/_main/$d"; done
    (cd "$kit/_main" && RATTLE_DEV_STATE=$scratch/dev-state bash "$climb/devkit/ssz.dev" ${2:+--only "$2"}) 2>&1 | tail -60
    ;;
test)
    tools/check-host.sh "$climb/fixtures/ssz" 2>&1 | tail -30
    ;;
bench)
    work=$scratch/bench; rm -rf "$work"; mkdir -p "$work"
    strip() { sed '/^[ ]*\(ensures\|requires\) {$/,/^[ ]*}$/d; /^#!\[dialect/d; /^[ ]*#\[total\]/d; /^[ ]*ghost /d; /^[ ]*ensures /d; /^[ ]*requires /d; /^[ ]*total_if /d; /^[ ]*panics_only_if /d; /^impl.* core::marker::Model /,/^}/d; /^impl Drop for /,/^}/d; /^[ ]*for "x86-64[^"]*" {$/,/^    }$/d; s/^\(pub(crate) \)\{0,1\}asm fn /\1fn /' "$1"; }
    strip src/merkle.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/merkle.rs"
    for m in codec deneb forks sha256 gindex stream typed defaults json; do strip src/$m.rt > "$work/$m.rs"; done
    strip src/packed/hash.rt > "$work/hash.rs"
    cp src/lanes.rs "$work/lanes.rs"
    strip src/packed.rt | sed "s@^mod hash;@#[path = \"$work/hash.rs\"] mod hash;@" > "$work/packed.rs"
    { echo '#![feature(portable_simd)]'
      strip src/lib.rt | sed -E "s@^(pub )?mod (merkle|codec|deneb|forks|sha256|packed|gindex|stream|typed|defaults|json);@#[path = \"$work/\2.rs\"] \1mod \2;@" | sed '/^#\[cfg(test)\]$/d; /^mod [a-z_]*tests;$/d; /^mod vectors;$/d'
    } > "$work/lib.rs"
    flags=(-C opt-level=3 -C target-cpu=native -C codegen-units=1 --edition 2024)
    rustc "${flags[@]}" --crate-type rlib --crate-name ssz "$work/lib.rs" -o "$work/libssz.rlib" 2> "$work/build.txt" || { tail -30 "$work/build.txt"; exit 1; }
    rustc "${flags[@]}" --extern ssz="$work/libssz.rlib" bench/src/main.rs -o "$work/deneb" 2>> "$work/build.txt" || { tail -30 "$work/build.txt"; exit 1; }
    root=$(jq -er .htr "$climb/res/$2-meta.json")
    "$work/deneb" "$climb/res" "$2" "$root" "$3"
    ;;
*)
    sed -n '2,9p' "$0"; exit 2
    ;;
esac
