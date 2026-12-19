#!/usr/bin/env bash
# Check the math alone with stage 0 AnTT, independently of Rattle's generated goals.
#   tools/check-spec.sh RATTLE [ETHLIB_TREE]
# RATTLE is the directory containing bootstrap.sh. ETHLIB_TREE is the translated EthLib library that
# tools/gen-ethlib.sh writes (default: $ETHLIB_TREE, else .amp/in/orb-backup/ethlib/tree); it is mounted as `ml`.
# Every module under specs/ is checked. The accepted axioms are exactly those the Lean translation brings in.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
rattle=$(realpath "${1:?pass the directory containing bootstrap.sh}")
tree=${2:-${ETHLIB_TREE:-$here/.amp/in/orb-backup/ethlib/tree}}
[ -f "$tree/src/Lib.antt" ] || { echo "no translated EthLib at $tree; run tools/gen-ethlib.sh" >&2; exit 2; }
tree=$(realpath "$tree")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/core/src/Numbers" "$work/spec"
cp -r "$here/specs" "$work/spec/src"
cp -r "$here/refine" "$work/src"
# The tree's project file names the antt/lib it was translated against; point it at this Rattle's.
mkdir "$work/ml"; cp -rL "$tree/src" "$work/ml/src"
printf '{"name": "ml", "mounts": {"std": "../rattle/antt/lib", "native": "../rattle/antt/lib/native"}, "native-extensions": ["nat"], "axioms": ["Prim.Axiom.ac", "Prim.Axiom.lem", "ml.Base.Choice.eps"]}\n' > "$work/ml/antt-project.json"
tree=$work/ml
cp "$rattle/library/core/specs/Numbers/Bits.antt" "$work/core/src/Numbers/"
printf 'pub mod Numbers\n' > "$work/core/src/Lib.antt"
printf 'pub mod Bits\n' > "$work/core/src/Numbers.antt"
ln -s "$rattle" "$work/rattle"
# specs/ is the crate's own model (what the Rust contracts name, as Rattle.ssz.specs); refine/ binds it to EthLib.
cat > "$work/spec/antt-project.json" <<'JSON'
{
  "name": "Spec",
  "mounts": {"Rattle.core.specs": "../core", "native": "../rattle/antt/lib/native", "std": "../rattle/antt/lib"},
  "native-extensions": ["nat"]
}
JSON
cat > "$work/antt-project.json" <<JSON
{
  "name": "Refine",
  "mounts": {"Rattle.ssz.specs": "spec", "Rattle.core.specs": "core", "ml": "$tree", "native": "rattle/antt/lib/native", "std": "rattle/antt/lib"},
  "native-extensions": ["nat"],
  "axioms": ["Prim.Axiom.ac", "Prim.Axiom.lem", "ml.Base.Choice.eps"]
}
JSON
cat > "$work/core/antt-project.json" <<'JSON'
{
  "name": "Core",
  "mounts": {"RattleIeee": "../rattle/logic/semantics/ieee", "native": "../rattle/antt/lib/native", "std": "../rattle/antt/lib"},
  "native-extensions": ["nat"]
}
JSON
"$rattle/build/cargo/release/antt" check --no-cache -j "${JOBS:-$(nproc)}" "$work"
