# Lean-to-AnTT Translator Patch for EthLib SSZ

This folder holds the reproducible patch to Rattle's Lean-to-AnTT translator (`antt/mathlib/tools/translate` at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`) used to translate `ethereum/EthLib` commit `91199f423de1e2ebb9704e51bc6d4ee575b17f89` (Lean `v4.36.0`) into AnTT with zero new axioms.

## What the patch changes

Upstream `tr` rejects inductives nested through `List` (`EthLib.Serialization.Ssz.Desc` via `container`/`progressiveContainer`/`compatibleUnion`, and `EthLib.Serialization.Ssz.Value` via `seq`). `nested-list-inductives.patch` adds support for non-parametric `List`-nested inductives:

- Emits a mutual `data` pair `(T, T-list)` with conversions `to_list`/`of_list` and cubical round-trip/coherence paths (`to_of`, `of_to`, `of_to_of`).
- Emits wrapper constructors taking `List T` and calling `of_list`, while keeping `ctor_literal` off for `List`-nested types so signatures and terms use the wrappers.
- Emits `T.rec`, `T.rec-go_list`, `T.rec_1`, `T.rec_1-go_eq`, and cubical 2-step `iota` lemmas at arbitrary universe levels `u` with no new axioms.
- Marks non-`Prop` iota reduction on `List`-nested constructors as hard (`Hard::Other`) so `paths.rs` supplies the `iota` path lemmas automatically.
- Loads extra repair entries from `<BASE>/REPAIR.txt` at runtime (`REPAIR-ssz.txt` lists the 23 `Def` helpers of `Desc`/`Value`: `ctorElim`, `noConfusion`, `brecOn.go`, `brecOn_1.go`, and `._f`).

`nested-inductives.patch`, applied on top, adds every other non-parametric inductive type in `Type` that Lean nests through other inductive types, such as `Lean.Json` through `Array`, `List`, `Std.TreeMap.Raw`, `Std.DTreeMap.Raw` and `Std.DTreeMap.Internal.Impl`. It reads the auxiliary types C_k and their constructors off the motives and minor premises of `T.rec`, so it needs no table of containers:

- Emits one mutual `data` block `(T, T-aux1, …, T-auxn)`, where `T-auxk` has the constructors of C_k with `T-auxj` for each field of type C_j, and its codes (`vcode`, `vinj`, `coded`) as for any data block.
- For each auxiliary, children first: `to{k}`, `of{k}` and the round-trip paths `to_of{k}`, `of_to{k}`, `of_to_of{k}`. Containers that AnTT has as records (`Array`, `TreeMap.Raw`, `DTreeMap.Raw`) go through their fields; data containers (`List`, `Impl`) through `elim`.
- `T.rec` and `T.rec-go{k}` eliminate the block and transport along `of_to{k}` at a constructor with a nested field. `T.rec_k` eliminates C_k itself, so the iota rules of the auxiliaries hold by computation. `T.rec_k-go_eq` and `T.rec_k-iota{c}` prove the remaining iota rule of each such constructor `c` of `T`, which `paths.rs` follows as for List-nested types.
- Types nested through `List` alone keep the translation of `nested-list-inductives.patch` unchanged.

`REPAIR-ssz.txt` also lists the `Def` helpers of `Spelling` (List-nested, in `Codec/Json.lean`) and `Lean.Json.ctorElim` and `Lean.Json.noConfusion`.

## Reproducing the translation and double-kernel check

```sh
# 1. Copy upstream translator (dereferencing kernel.rs symlink) and apply patch
cp -rL "$ANTT/mathlib/tools/translate" "$WORK/tr-nested"
patch -d "$WORK/tr-nested" -p1 < tools/translator-patches/nested-list-inductives.patch
patch -d "$WORK/tr-nested" -p1 < tools/translator-patches/nested-inductives.patch
cargo build --release --manifest-path "$WORK/tr-nested/Cargo.toml"

# 2. Prepare base directory with the 28 SSZ and JSON Def repair entries
cp -r "$ANTT/mathlib/tools/translate/base" "$WORK/base-min"
cat tools/translator-patches/REPAIR-ssz.txt >> "$WORK/base-min/REPAIR.txt"

# 3. Translate the Lean 4.36.0 dump of EthLib's SSZ spec + deterministic non-Typed proofs, JSON included
TR_THREADS=16 TR_OV="$WORK/overrides.dump" \
  "$WORK/tr-nested/target/release/tr" run "$WORK/ssz-proofs.dump" "$WORK/out" "$WORK/base-min"

# 4. Verify with AnTT + antt-core (both kernels)
PATH="$RATTLE/build/cargo/release:$PATH" \
  python3 "$ANTT/mathlib/tools/check.py" "$WORK" "$ANTT" --all
```

## Scope and exclusions

- Included: all non-RandomOracle, non-Typed modules of `EthLib.Serialization.Ssz.*` and `EthLib.Serialization.Proofs.Ssz.*`, with the JSON codec and its proofs (`Codec/Json`, `Proofs/Ssz/Codec/Json{Hex,Laws,HexCase,RoundTrip,Total}`): 20,016 declarations across 409 modules, 35,635 items checked by both `antt-core` kernels.
- Excluded by design: `RandomOracle` / `BranchRandomOracle` / `LayoutRandomOracle` / `MultiproofRandomOracle` (superseded by deterministic collision-extraction binding proofs); `Typed/*` (deferred).
- Axioms reported by `antt-core`: `Prim.Axiom.ac`, `Prim.Axiom.lem`, `ml.Base.Choice.eps` (with `ml.Base.Choice.eps_exists` checked from `ac` and `lem`).
