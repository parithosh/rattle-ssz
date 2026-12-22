#!/usr/bin/env bash
# Regenerates the translated EthLib SSZ library that tools/check-spec.sh mounts as `ml`.
#   tools/gen-ethlib.sh RATTLE WORK
# RATTLE is a checkout of anthropics/rattle at 3237c149 (antt/ and rattle/ beside each other, antt and
# antt-core built in rattle/build/cargo/release). WORK is an empty folder or an earlier run of this script.
# Needs elan, git, cargo, python3. Steps: clone ethereum/EthLib at 91199f42 and build the deterministic
# SSZ proofs with Lean 4.36.0; dump them with Rattle's Dump.lean; translate with Rattle's translator plus
# tools/translator-patches; check with Rattle's check.py --all, which must pass. The library is WORK/tree.
# With them goes translator-patches/BeaconDescs.lean, EthLib's descriptions of the beacon containers.
# Left out, by name: Proofs.Ssz.*RandomOracle* and Proofs.Ssz.Typed.* (item 13). The JSON codec (Codec.Json*) is in.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
root=$(realpath "${1:?pass the rattle checkout (with antt/ and rattle/)}")
mkdir -p "${2:?pass a work folder}"; work=$(realpath "$2")
ethlib_rev=91199f423de1e2ebb9704e51bc6d4ee575b17f89
tr_src=$root/antt/mathlib/tools/translate
patches=$here/tools/translator-patches
export PATH=$HOME/.elan/bin:$root/rattle/build/cargo/release:$PATH
command -v elan >/dev/null || { echo "install elan first" >&2; exit 2; }
elan toolchain install leanprover/lean4:v4.36.0 >/dev/null
lean=$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin/lean; leanc=$(dirname "$lean")/leanc
export LEAN_SYSROOT=$("$lean" --print-prefix)

echo "== EthLib $ethlib_rev"
co=$work/EthLib
[ -d "$co/.git" ] || git clone -q https://github.com/ethereum/EthLib "$co"
git -C "$co" checkout -q "$ethlib_rev"
mods=$(python3 - "$co" <<'PY'
import re, sys
text = open(sys.argv[1] + "/EthLib/Serialization/Proofs/Ssz.lean").read()
mods = re.findall(r'^public import ([A-Za-z0-9_.]+)', text, re.M)
print(" ".join(m for m in mods if "RandomOracle" not in m and ".Typed." not in m))
PY
)
(cd "$co" && lake exe cache get Mathlib.Algebra.Order.BigOperators.Group.Finset Mathlib.Data.Nat.Log \
    Batteries.Data.List.Basic Batteries.Data.List.Lemmas >/dev/null && lake build $mods \
    EthLib.Consensus.Containers.Block EthLib.Consensus.Containers.State EthLib.Consensus.Containers.Bid)
# The beacon containers' descriptions, as constants of their own.
cp "$here/tools/translator-patches/BeaconDescs.lean" "$co/BeaconDescs.lean"
(cd "$co" && lake env "$lean" -o .lake/build/lib/lean/BeaconDescs.olean BeaconDescs.lean)

echo "== translator"
rm -rf "$work/tr" "$work/base" "$work/lean"; mkdir -p "$work/lean"
cp -rL "$tr_src" "$work/tr"
patch -s -d "$work/tr" -p1 < "$patches/nested-list-inductives.patch"
patch -s -d "$work/tr" -p1 < "$patches/nested-inductives.patch"
cargo build --release --quiet --manifest-path "$work/tr/Cargo.toml" --target-dir "$work/target"
cp -rL "$tr_src/base" "$work/base"
cat "$patches/REPAIR-ssz.txt" >> "$work/base/REPAIR.txt"
(cd "$tr_src/lean" && "$lean" -c "$work/lean/Dump.c" Dump.lean && "$leanc" -O2 -o "$work/lean/dump" "$work/lean/Dump.c" dump.c)
(cd "$work/base" && "$lean" -o "$work/lean/TrOv.olean" TrOv.lean)

echo "== dump"
LEAN_PATH=$work/lean:$co/.lake/build/lib/lean
for p in "$co"/.lake/packages/*/; do LEAN_PATH+=:${p}.lake/build/lib/lean; done
export LEAN_PATH LEAN_STACK_SIZE_KB=2000000; ulimit -s hard
"$work/lean/dump" "$work/overrides.dump" -a TrOv
"$work/lean/dump" "$work/ssz.dump" $(printf -- '-m %s ' $mods BeaconDescs)

echo "== translate"
rm -rf "$work/out"; mkdir "$work/out"
TR_THREADS=${JOBS:-$(nproc)} TR_OV=$work/overrides.dump "$work/target/release/tr" run "$work/ssz.dump" "$work/out" "$work/base"
[ ! -s "$work/out/fail.tsv" ] || { echo "the translator failed on $(wc -l < "$work/out/fail.tsv") items: $work/out/fail.tsv" >&2; exit 1; }

echo "== check"
touch "$work/.mathlib-antt"
python3 "$root/antt/mathlib/tools/check.py" "$work" "$root/antt" --all
echo "translated EthLib: $work/tree (pass it to tools/check-spec.sh, or set ETHLIB_TREE)"
