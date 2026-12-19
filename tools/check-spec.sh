#!/usr/bin/env bash
# Check the math alone with stage 0 AnTT, independently of Rattle's generated goals.
#   tools/check-spec.sh RATTLE [ETHLIB_TREE]
# RATTLE is the directory containing bootstrap.sh. ETHLIB_TREE is the translated EthLib library that
# tools/gen-ethlib.sh writes (default: $ETHLIB_TREE, else .amp/in/orb-backup/ethlib/tree); it is mounted as `ml`.
# specs/ is laid out as Bazel names it, the module Rattle.ssz.specs, beside core's Rattle.core.specs, so a child
# module writes `from package.Rattle.ssz.specs use x` in both checks. refine/ binds specs/ to EthLib.
# Only the axioms the Lean translation brings in are accepted.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
rattle=$(realpath "${1:?pass the directory containing bootstrap.sh}")
tree=${2:-${ETHLIB_TREE:-$here/.amp/in/orb-backup/ethlib/tree}}
[ -f "$tree/src/Lib.antt" ] || { echo "no translated EthLib at $tree; run tools/gen-ethlib.sh" >&2; exit 2; }
tree=$(realpath "$tree")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ln -s "$rattle" "$work/rattle"

# The library Rattle: Rattle.ssz.specs (this crate) and Rattle.core.specs.Numbers.Bits (what specs/ uses of core).
r=$work/Rattle/src
mkdir -p "$r/ssz" "$r/core/specs/Numbers"
cp -r "$here/specs" "$r/ssz/specs"
mv "$r/ssz/specs/Lib.antt" "$r/ssz/specs.antt"
cp "$rattle/library/core/specs/Numbers/Bits.antt" "$r/core/specs/Numbers/"
printf 'pub mod Numbers\n' > "$r/core/specs.antt"
printf 'pub mod Bits\n' > "$r/core/specs/Numbers.antt"
printf 'pub mod specs\n' > "$r/ssz.antt"
printf 'pub mod specs\n' > "$r/core.antt"
printf 'pub mod ssz\npub mod core\n' > "$r/Lib.antt"
printf '{"name": "Rattle", "mounts": {"RattleIeee": "../rattle/logic/semantics/ieee", "native": "../rattle/antt/lib/native", "std": "../rattle/antt/lib"}, "native-extensions": ["nat"]}\n' > "$work/Rattle/antt-project.json"

# The translated EthLib. Its project file names the antt/lib it was translated against; point it at this Rattle's.
mkdir "$work/ml"; cp -rL "$tree/src" "$work/ml/src"
printf '{"name": "ml", "mounts": {"std": "../rattle/antt/lib", "native": "../rattle/antt/lib/native"}, "native-extensions": ["nat"], "axioms": ["Prim.Axiom.ac", "Prim.Axiom.lem", "ml.Base.Choice.eps"]}\n' > "$work/ml/antt-project.json"

cp -r "$here/refine" "$work/src"
cat > "$work/antt-project.json" <<'JSON'
{
  "name": "Refine",
  "mounts": {"Rattle": "Rattle", "RattleIeee": "rattle/logic/semantics/ieee", "ml": "ml", "native": "rattle/antt/lib/native", "std": "rattle/antt/lib"},
  "native-extensions": ["nat"],
  "axioms": ["Prim.Axiom.ac", "Prim.Axiom.lem", "ml.Base.Choice.eps"]
}
JSON
"$rattle/build/cargo/release/antt" check --no-cache -j "${JOBS:-$(nproc)}" "$work"
