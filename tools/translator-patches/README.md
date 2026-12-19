# Lean-to-AnTT Translator Patch for EthLib SSZ

This folder holds the reproducible patch to Rattle's Lean-to-AnTT translator (`antt/mathlib/tools/translate` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`) used to translate `ethereum/EthLib` commit `91199f423de1e2ebb9704e51bc6d4ee575b17f89` (Lean `v4.36.0`) into AnTT with zero new axioms.

## What the patch changes

Upstream `tr` rejects inductives nested through `List` (`EthLib.Serialization.Ssz.Desc` via `container`/`progressiveContainer`/`compatibleUnion`, and `EthLib.Serialization.Ssz.Value` via `seq`). `nested-list-inductives.patch` adds support for non-parametric `List`-nested inductives:

- Emits a mutual `data` pair `(T, T-list)` with conversions `to_list`/`of_list` and cubical round-trip/coherence paths (`to_of`, `of_to`, `of_to_of`).
- Emits wrapper constructors taking `List T` and calling `of_list`, while keeping `ctor_literal` off for `List`-nested types so signatures and terms use the wrappers.
- Emits `T.rec`, `T.rec-go_list`, `T.rec_1`, `T.rec_1-go_eq`, and cubical 2-step `iota` lemmas at arbitrary universe levels `u` with no new axioms.
- Marks non-`Prop` iota reduction on `List`-nested constructors as hard (`Hard::Other`) so `paths.rs` supplies the `iota` path lemmas automatically.
- Loads extra repair entries from `<BASE>/REPAIR.txt` at runtime (`REPAIR-ssz.txt` lists the 23 `Def` helpers of `Desc`/`Value`: `ctorElim`, `noConfusion`, `brecOn.go`, `brecOn_1.go`, and `._f`).

## Reproducing the translation and double-kernel check

```sh
# 1. Copy upstream translator (dereferencing kernel.rs symlink) and apply patch
cp -rL "$ANTT/mathlib/tools/translate" "$WORK/tr-nested"
patch -d "$WORK/tr-nested" -p1 < tools/translator-patches/nested-list-inductives.patch
cargo build --release --manifest-path "$WORK/tr-nested/Cargo.toml"

# 2. Prepare base directory with the 23 SSZ Def repair entries
cp -r "$ANTT/mathlib/tools/translate/base" "$WORK/base-min"
cat tools/translator-patches/REPAIR-ssz.txt >> "$WORK/base-min/REPAIR.txt"

# 3. Translate the Lean 4.36.0 dump of EthLib's SSZ spec + deterministic non-Json/non-Typed proofs
TR_THREADS=16 TR_OV="$WORK/overrides.dump" \
  "$WORK/tr-nested/target/release/tr" run "$WORK/ssz-proofs.dump" "$WORK/out" "$WORK/base-min"

# 4. Verify with AnTT + antt-core (both kernels)
PATH="$RATTLE/build/cargo/release:$PATH" \
  python3 "$ANTT/mathlib/tools/check.py" "$WORK" "$ANTT" --all
```

## Scope and exclusions

- Included: all 134 non-Json, non-RandomOracle, non-Typed modules of `EthLib.Serialization.Ssz.*` and `EthLib.Serialization.Proofs.Ssz.*` (17,796 declarations across 387 modules, 31,915 items checked by both `antt-core` kernels, including 1,619 public `EthLib.Serialization.Ssz.*` theorems).
- Excluded by design: `RandomOracle` / `BranchRandomOracle` / `LayoutRandomOracle` / `MultiproofRandomOracle` (superseded by deterministic collision-extraction binding proofs); `Codec/Json*` (deferred); `Typed/*` (deferred).
- Axioms reported by `antt-core`: `Prim.Axiom.ac`, `Prim.Axiom.lem`, `ml.Base.Choice.eps` (with `ml.Base.Choice.eps_exists` checked from `ac` and `lem`).
