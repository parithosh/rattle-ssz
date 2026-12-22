# Audit of the statements, 22 December 2026

**The proofs hold, but three groups of statements say less than readers will take from them.** The refinement theorems never speak of a type with EthLib's own field names. A borrowed view's accessor may return a view of the wrong preset. A decoded cached state doesn't promise its lists' limits. I found no wrong output from the code: in each case the code is right and the statement would also allow wrong code.

This is an audit of what the theorems say. Line numbers are those of `f6444af` on `release`. "The site" is `tools/site/content.py`, which writes `site/`.

## Serious

### 1. No refinement theorem reaches EthLib's own beacon types

**Statement.** [refine/Embed.antt:72](../refine/Embed.antt), used by every theorem that takes `(ν : Naming)`:

```
Naming = ℕ → ml.Init.Prelude.List {0} String
```

These include `writes_all` (refine/Codec.antt:1592), `reads_all`, `accepts_all` and `refusals_all` (refine/Decode.antt:2427, 2433, 2442), `roots_all` and `beacon_state_root` (refine/Merkle.antt:2687, 2696) and `path_gindex` (refine/Paths.antt:844).

**What is wrong.** A naming gives a container its field names from the number of its fields alone. So any two containers with two fields have the same names. EthLib's `BeaconState` holds a `Checkpoint` (`epoch`, `root`) and a `SyncCommittee` (`pubkeys`, `aggregate_pubkey`), and no naming fits both. "For every naming" therefore leaves out the types that the reader cares about. For Gloas there is a second gap: EthLib gives its progressive lists no limit, and `desc` always writes one, 2^64 − 1.

`deneb_described` and its three counterparts (refine/Beacon.antt:149, 180 and on) do show that EthLib's descriptions equal ours once names and limits are matched by rule. No theorem carries a result across that match.

**Evidence.** AnTT accepts this proof, which compares the names of fields 18 and 22:

```
pub no_naming : (ν : Naming) → desc ν (deneb_BeaconState false) ≡ E.deneb_mainnet_state → ⊥
```

**For a user.** The bytes and roots are right: names don't enter either, and 17,826 official fixtures pass. The claim is what fails. README line 302 says "for any field naming", and the site says "proved equal to EthLib's for every schema EthLib has".

**Smallest fix.** Prove that EthLib's `serialize`, `deserialize` and `hashTreeRoot` don't depend on names, and compose that with `deneb_described` and its counterparts. Or let a naming depend on the schema, and restate the theorems at EthLib's types. Gloas also needs its unlimited lists related to limited ones. Until then, the docs should say: "The refinement theorems are about our types under names that depend only on a container's field count. EthLib's beacon types have other names, and no theorem yet joins the two."

### 2. A borrowed view's accessor may change the preset

**Statement.** Every accessor in src/borrowed/ that returns a view, such as src/borrowed/fulu.rt:2513:

```
pub fn execution_payload(&self) -> View<'a, ExecutionPayloadFields>
    ensures { (specs.read_value (Forks.fulu_ExecutionPayload result.minimal) result.bytes.now).1
              ≡ Borrowed.field_value (specs.read_value (Forks.fulu_BeaconBlockBody self.now.minimal) self.now.bytes.now).1 9 }
```

`List::get` and `Vector::get` (src/borrowed.rt:677, 830) have the same gap.

**What is wrong.** `result.minimal` is free. The contract accepts a view of the other preset whenever the bytes read as the same value. `hash_tree_root` of the result is then promised under the wrong limits.

**Evidence.** AnTT accepts a proof for the `withdrawals` list of a Fulu payload, whose limit is 4 or 16. The empty list reads as one value under both limits and has two different roots:

```
pub same_value : (read_value (withdrawals true) []).1 ≡ (read_value (withdrawals false) []).1
pub other_root : root_of true ≡ root_of false → ⊥
```

**For a user.** Nobody can prove that `block.body().execution_payload().hash_tree_root()` is the payload's root. The code does pass the preset on.

**Smallest fix.** Add `result.minimal ≡ self.now.minimal` to `At::at` and to each accessor that returns a view, and the same for the item that `get` returns.

### 3. Some borrowed views promise nothing about their bytes

**Statement.** src/borrowed.rt:247 (`U256::as_bytes`), 303 (`as_bytes` of byte vectors, byte lists, bit vectors and bit lists) and 984 (`Prog::inner`) have no `ensures`.

**What is wrong.** A body that returns an empty slice meets a contract that promises nothing. These methods are how a client reads such a field without copying the container, so nothing proved about the view reaches the bytes that it gets. `to_struct`, which copies, does have a contract.

**Evidence.** There is no `ensures` to read. I haven't yet confirmed with a build that Rattle accepts `as_bytes` with the body `self.bytes.split_at(0).0`.

**For a user.** A payload's extra data and base fee, an attestation's bits and a signature, read through a view, are right in this code but not by theorem.

**Smallest fix.** `ensures { result.now ≡ self.now.bytes.now }` for `as_bytes`, and `ensures { result ≡ self.now.inner }` for `inner`.

### 4. A decoded or cloned cached state doesn't promise its lists' limits

**Statement.** src/cached/fulu.rt:622, and the same in the other three forks:

```
pub fn ssz_decode(bytes: &[u8], minimal: bool) -> Result<BeaconState, Error>
    ensures { let r = specs.read_value (Forks.fulu_BeaconState minimal) bytes.now in
              elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }
```

**What is wrong.** `v` here is the state's SSZ value, which has no limits in it. `clone` (`copy ≡ old`, line 271) and `hash_tree_root` (`self.new ≡ self.old`, line 657) compare the same value. Three helpers drop the limit on the way: `read_list`, `progressive_read_list` and `read_bytes` (src/cached.rt:1590, 1665, 1702). `List` and `ProgressiveList` themselves do promise it.

**Evidence.** By reading only, so far. I haven't yet confirmed with a build that Rattle accepts a `read_list` that rebuilds each list with its own length as the limit.

**For a user.** `push` may refuse when a list is at its limit. After decoding, cloning or hashing a state, a caller can't prove that a `push` will succeed. The code keeps the limits.

**Smallest fix.** `ssz_decode` promises each list field's limit for the preset it was given. `clone` and `hash_tree_root` promise that the limits are unchanged. An invariant that allows either preset's limit isn't enough: a mainnet state with 32 votes could then be refused the next one, since the minimal preset's limit is 32.

## Claims that say more than the theorems

### 5. The statement guard misses parts of the statements

README line 518 says of `tools/theorems.py`: "This shows that it still states the same." The site says that it "stops any theorem from changing unnoticed". It prints "0 differ" for each of these changes:

- `PairHash::pair` promises nothing
- `Item::root` promises nothing
- a cached record gets another container's schema
- a borrowed view gets another container's schema
- `Packed` loses its invariant that its bytes were accepted
- `tools/check-spec.sh` accepts one more axiom
- `tools/gen-ethlib.sh` pins another EthLib commit

As a control, `List::len` promising nothing is caught. **Smallest fix:** say that the script covers the contracts of public functions, the models of public types and the statements it lists, and that a reviewer must read changes to traits, ghost members, invariants and the check scripts.

### 6. "19 of 27 groups in full" should be 18

The "Summaries" row of [ethlib-coverage.csv](ethlib-coverage.csv) is marked `inherited`. EthLib's `hashTreeRoot_container_congr` and `hashTreeRoot_union_congr` let any value with the same root stand in for a field or a union's payload. `field_summary` (refine/Inherit.antt:1517) and `union_summary` (refine/Coverage.antt:534) allow only the 32-byte root itself. **Smallest fix:** mark the row `partial`, for 18 in full and 6 in part.

I compared the other 18 rows with the statements in EthLib's files. They hold within the limits that their notes give. Finding 1 applies to every one of them that takes a naming.

### 7. README's list of what is trusted is too short

README line 280 says that refine/ "rests on exactly three axioms", and the site's tile adds "and nothing else". The site's own last section lists more. These are trusted too:

- **Rattle's trusted base:** its checker, its front end, its models of x86 and Linux, and its build. Rattle's `docs/THREAT_MODEL.md` has the list and the known holes. It also says to rely on a library's contracts only from a program that has a verdict.
- **The checker's native arithmetic** (`"native-extensions": ["nat"]` in tools/check-spec.sh). It answers for large numbers in the check of refine/ and EthLib.
- **The Lean translator's reading of EthLib,** with our two patches, which decide how `Desc`, `Value` and `Json` are translated, and the 28 names in REPAIR-ssz.txt. The checker proves that the translated theorems hold. Nothing proves that they mean what the Lean ones mean, as Rattle's `antt/mathlib/README.md` says of its own translation.
- **For the Cargo crate:** `rustc`, LLVM and everything in tools/crate, as [rustc-crate.md](rustc-crate.md) says.

**Smallest fix:** put this list in README beside the three axioms, and remove "and nothing else".

### 8. The cached lists' safety claim is false for the packaged crate

[cached-lists.md](cached-lists.md) line 70 says that a wrong `Item` "can't corrupt memory, since these lists and the hashing below them contain no `unsafe`". In the crate that `tools/package-crate.sh` writes, the hashing uses the `unsafe` intrinsics of tools/crate/kernels.rs and the assembly of tools/crate/avx512.py. I know of no way for an `Item` to misuse them. **Smallest fix:** drop the reason and point to rustc-crate.md.

### 9. The crate doesn't build for 32-bit targets

README line 504 says that "the contracts hold for 32-bit and 64-bit `usize`". The packaged crate fails to compile for i686, with 473 errors for literals such as 2^40 that don't fit a 32-bit `usize`. **Smallest fix:** say that it needs a 64-bit target.

### 10. Native structs don't say why they refuse

The site says that "when EthLib refuses, ours refuses with the same kind of error", and then that the native structs and the packed record "give the same verdict". For `Schema::decode` and `Packed` the kind is proved. The native structs' contracts end in `Err e ↦ (r.0 → ⊥)`: they refuse, for no stated reason. The same holds of cached states, `hash_tree_root` and `tree`, the streaming decoders, JSON, extended types, defaults and `reencode` (src/views.rt:181), whose doc gives `Error::Type` a meaning. 200,000 mutated inputs each for Fulu's `Attestation` and the minimal `BeaconBlock` showed no difference from the codec. **Smallest fix:** write that the native structs "accept and refuse the same bytes", and list which functions prove their error kinds.

### 11. The library doesn't compute an index from a schema

The site tells a light client to compute an index "from the schema with our generalized-index functions". The coverage table says that the library has no function for schema paths, and that is right. `get_generalized_index` is a definition in specs/. **Smallest fix:** say that the caller supplies the index.

### 12. Small ones

- README's JSON bullet doesn't say that a `Json` object here carries no field names. The coverage table does.
- cached-lists.md doesn't say that each method of an `Item` must be `#[total]`. The lists' own promise not to panic or loop assumes it. src/hashing.rt says this for `PairHash`.
- `read_is_written` (refine/Inherit.antt:1128) assumes that the encoder accepts the value that was read. `typed_canonical` in specs/Lib.antt proves that, so nothing is lost, but the theorem alone is weaker than its name.
- refine/Inherit.antt:1546 says "No schema we ship is progressive". Gloas has them.
- refine/Codec.antt:1590 and 3107 say "without unions". Compatible unions are in the domain now, and only legacy unions are out.

## What I checked and found sound

**Definitions against the specifications.**

- All 280 schemas (each container at each preset) equal the types of the Python specification generated from consensus-specs v1.7.0: limits, lengths, order and progressive layouts.
- The field names and order of 282 structs, cached states and views agree with it too, as does the position that each accessor reads.
- Offsets, bit lists, padding, the balanced and progressive trees, the length, layout and selector mix-ins, and the proof and multiproof definitions in specs/Lib.antt match ssz-specs, EIP-7916, EIP-7495 and EIP-8016. SHA-256 matches FIPS 180-4.

**Statements.**

- `typed_round_trip` and `typed_canonical` cover every schema, with premises that hold for every value of the Rust types.
- `hash_tree_root_binding` returns two different 64-byte messages, not only the word "collision". Its instances for the four beacon states have no premise left. `hash_tree_root_binding_native` needs no naming, so finding 1 doesn't touch it.
- Single proofs and multiproofs: `verify` accepts exactly when EthLib's verifier does. `prove` and `prove_many` return the nodes at EthLib's indices, in EthLib's order. `branch_sound` states openly that the caller must know that the index exists.
- Generalized indices: each function equals EthLib's at every input, and the code reports overflow exactly when the result doesn't fit 64 bits.
- `Packed` and `Prepared`: `unpack` accepts exactly what `decode` does, names the error's kind for every schema, and keeps the bytes. `encode`, `expand` and `hash_tree_root` are tied to those bytes.
- Native structs: each model lists every field in order. Each contract names its own container and preset, and both branches of the result say something.
- `List`, `Vector` and `ProgressiveList`: every operation says what it does to the items and the limit. That no kept hash is stale is an invariant of the type.
- The new record leaves (`9f41a7b`): no public contract changed. A kept hash over two records is tied to them by an invariant of the page, and a leaf that isn't full keeps none.
- Streaming, compressed input, typed access, views by name, defaults, extended types and unions: no vacuous premise and no empty error branch, apart from the error kinds in finding 10.

**Premises.** `Shared`, `Valid`, `NativeSchema` and `Widths` hold for every shipped block and state at both presets, by theorem. The main theorems have worked instances that show that their premises can be met.

**Panics and loops.** 73 of the 5,400 functions aren't marked total: 21 in the hash planner, all private to the crate, and 52 trait methods that have no body and leave the mark to each implementation. The planner's functions may panic only outside conditions that their callers prove.

**Trust.** src/, specs/, proofs/ and refine/ contain no axiom, `#[trusted]`, `extern` or admitted goal. The 16-lane SHA-256 instructions are proved against Rattle's x86 model. rustc-crate.md states plainly what tools/crate trusts.

**Tests.** On `f6444af`, `tools/check-spec.sh` admits all 30,901 declarations and reports the three axioms. `tools/check-host.sh` passes, and so does `tools/check-forks.sh` on the 17,826 official fixtures of all four forks.

## What I didn't check

- Rattle itself, its x86 model, and the translator's code beyond our patches' description.
- EthLib against the prose specification.
- That the assembly in the Cargo crate is the proved machine code. rustc-crate.md calls that translation trusted.
