# Audit of the statements, 22 December 2026

**No proof is wrong, and I found no wrong output from the released code. But three groups of public contracts are too weak: Rattle also proves wrong code against them.** They concern borrowed views and cached states (findings 2 to 4), and they are open on `release` at `1d480ee`. The largest gap that I found, that no refinement theorem spoke of EthLib's own beacon types, is closed for encoding, decoding and roots.

This is an audit of what the theorems say. I read `f6444af`, and then the changes up to `1d480ee`. The commit after it, `d05d868`, changes only the site. Line numbers in src/ are the same in both. "The site" is `tools/site/content.py`, which writes `site/`.

**Who did it.** An AI agent, in the same project as the agents that wrote the proofs, and with no part in writing them. That isn't an independent audit, and the site shouldn't call it one.

| | Finding | On `1d480ee` |
|---|---|---|
| 1 | No refinement theorem reached EthLib's own beacon types | Fixed for encoding, decoding and roots |
| 2 | A borrowed view may change the preset | Open |
| 3 | Some borrowed views promise nothing about their bytes | Open |
| 4 | A decoded or cloned cached state doesn't promise its limits | Open |
| 5 | README and the site say more than is proved | Open |
| 6 | The statement guard missed parts of the statements | Fixed, but for ghost members inside macros |
| 7 | "Summaries" isn't covered in full | Fixed |
| 8 | The list of what is trusted was too short | Fixed |
| 9 | Smaller claims | Mostly fixed |

## Serious

### 1. No refinement theorem reached EthLib's own beacon types

**Statement.** [refine/Embed.antt:72](../refine/Embed.antt), used by every theorem that takes `(ν : Naming)`, such as `writes_all`, `accepts_all`, `roots_all` and `beacon_state_root`:

```
Naming = ℕ → ml.Init.Prelude.List {0} String
```

**What is wrong.** A naming gives a container its field names from the number of its fields alone, so any two containers with two fields have the same names. EthLib's `BeaconState` holds a `Checkpoint` (`epoch`, `root`) and a `SyncCommittee` (`pubkeys`, `aggregate_pubkey`), and no naming fits both. For Gloas there was a second gap: EthLib gives its progressive lists no limit, and our types always have one.

**Evidence.** AnTT accepts this proof, which compares the names of fields 18 and 22:

```
pub no_naming : (ν : Naming) → desc ν (deneb_BeaconState false) ≡ E.deneb_mainnet_state → ⊥
```

**For a user.** The bytes and roots were right: names don't enter either. The claim "for any field naming" was empty for the types that matter.

**Fixed by `ed1e897`.** `described_matches` (refine/Described.antt:1265) proves that EthLib's `serialize`, `deserialize` and `hashTreeRoot` ignore names, and that a limit no value reaches changes nothing. refine/Shipped.antt states six facts for each of the 28 descriptions, at both presets. I read these statements as I read the rest, and they say what they should: the left side is EthLib's constant, and the only premises are on the value or the bytes.

**What is still open.** The theorems on per-node roots, `buildProof`, `buildMultiproof`, type paths, JSON, defaults and summaries still take a naming, so they don't reach EthLib's beacon types. Names matter for JSON and paths. The theorems on verifying proofs and on root binding don't take one. **Smallest fix:** say this in docs/what-is-proved.md.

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

**Evidence.** I gave both `as_bytes` functions the body `self.bytes.split_at(0).0`, which always returns an empty slice. **Rattle builds `//:ssz` and proves it.** Only the ordinary tests notice: the three view tests fail.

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

**Evidence.** I changed `read_list` to rebuild each list with its own length as its limit, so that every `push` on a list it decoded is refused. **Rattle builds `//:ssz` and proves it,** in the same build as the change of finding 3. Again only the tests notice: the four state tests fail. The changed body is:

```rust
match List::ssz_decode(bytes, limit) {
    Ok(it) => { let n = it.len(); let v = it.to_vec(); return Ok(List::from_slice(&v, n).unwrap()); }
    Err(e) => return Err(e),
}
```

**For a user.** `push` may refuse when a list is at its limit. After decoding, cloning or hashing a state, a caller can't prove that a `push` will succeed. The code keeps the limits.

**Smallest fix.** `ssz_decode` promises each list field's limit for the preset it was given. `clone` and `hash_tree_root` promise that the limits are unchanged. An invariant that allows either preset's limit isn't enough: a mainnet state with 32 votes could then be refused the next one, since the minimal preset's limit is 32.

## Claims that say more than the theorems

### 5. README and the site

- **README line 43: "Two values with one root are equal, or you hold a SHA-256 collision."** This is false without "of one type". The number 1 as a `uint8` and as a `uint64` has one root, and AnTT accepts the proof by computation. `hash_tree_root_binding` says "of one schema". **Smallest fix:** "Two values of one type with one root are equal, or …".
- **README line 44: "Cached states, borrowed views … keep the same promises."** Findings 2 to 4 are where they don't. **Smallest fix:** fix those, or name the gaps here.
- **README, "refuse what it refuses".** This holds, but ours refuses more: a value whose encoding reaches 4 GiB has a root in EthLib and none here. Decoding is compared for inputs under 4 GiB. **Smallest fix:** add "for data under 4 GiB".
- **The site's first page: "It covers the code that runs, down to the SHA-256 instructions."** That is true of a Rattle build. The Lighthouse node on the same page runs the Cargo crate, which `rustc` compiles, partly with SHA-256 kernels that are tested and not proved. The page says so further down. **Smallest fix:** "It covers the code that Rattle builds".
- **The site's first page: "An independent audit read our statements as a skeptic, and we fixed what it found."** It wasn't independent, as said above, and findings 2 to 4 are open. **Smallest fix:** "An AI agent that didn't write the proofs read our statements as a skeptic", with a link here.

### 6. The statement guard

`tools/theorems.py` printed "0 differ" for seven changes to what is proved: an empty contract on `PairHash::pair` or `Item::root`, another container's schema for a cached record or a borrowed view, a dropped invariant of `Packed`, one more axiom in check-spec.sh, and another EthLib commit. **It now catches all seven.**

It still misses a ghost member that a macro writes, because it looks for one indentation only. Changing the schema at src/structs.rt:176, which every unsigned integer gets, prints "0 differ". Whether such a tree would still prove, I didn't try. **Smallest fix:** accept any indentation.

### 7. "Summaries"

EthLib lets any value with the same root stand in for a container's field or a union's payload (`hashTreeRoot_container_congr`, `hashTreeRoot_union_congr`). `field_summary` and `union_summary` allow only the 32-byte root itself. **The table now marks the row partial, and the count is 18 of 27.** I compared the other 18 rows with the statements in EthLib's files. They hold within the limits that their notes give, and those of finding 1.

### 8. What is trusted

README and docs/what-is-proved.md now list, beside the three axioms, Rattle's own base, the checker's native arithmetic, and the Lean translator with our patches. **That list is right.** Two points deserve a reader's attention. The checker proves that the translated theorems hold, and nothing proves that they mean what the Lean ones mean. And Rattle says to rely on a library's contracts only from a program that has a verdict.

### 9. Smaller claims

- **Error kinds.** Native structs, cached states, `hash_tree_root`, streaming, JSON, extended types, defaults and `reencode` refuse for no stated reason. `Schema::encode`, `Schema::decode`, `unpack`, a borrowed view's `check` and the generalized-index functions do prove the kind. The docs now say so. 200,000 mutated inputs each for two native structs showed no difference from the codec.
- **32-bit targets.** The crate doesn't compile for i686. The docs now say that it needs 64 bits.
- **Memory safety of the cached lists.** The docs no longer say that nothing below them is `unsafe`.
- **`Item`'s methods must be `#[total]`** for the lists' own promise to return. The docs now say so.
- **JSON, open.** docs/what-is-proved.md doesn't say in its JSON entry that a `Json` object here carries no field names.
- **`read_is_written`, open** (refine/Inherit.antt:1128). It assumes that the encoder accepts the value that was read. `typed_canonical` in specs/Lib.antt proves that, so nothing is lost, but this theorem alone is weaker than its name.

## What I checked and found sound

**Definitions against the specifications.**

- All 280 schemas (each container at each preset) equal the types of the Python specification generated from consensus-specs v1.7.0: limits, lengths, order and progressive layouts.
- The field names and order of 282 structs, cached states and views agree with it too, as does the position that each accessor reads.
- Offsets, bit lists, padding, the balanced and progressive trees, the length, layout and selector mix-ins, and the proof and multiproof definitions in specs/Lib.antt match ssz-specs, EIP-7916, EIP-7495 and EIP-8016. SHA-256 matches FIPS 180-4.

**Statements.**

- `typed_round_trip` and `typed_canonical` cover every schema, with premises that hold for every value of the Rust types.
- `hash_tree_root_binding` returns two different 64-byte messages, not only the word "collision". Its instances for the four beacon states have no premise left. `hash_tree_root_binding_native` doesn't use EthLib's types at all.
- Single proofs and multiproofs: `verify` accepts exactly when EthLib's verifier does. `prove` and `prove_many` return the nodes at EthLib's indices, in EthLib's order. `branch_sound` states openly that the caller must know that the index exists.
- Generalized indices: each function equals EthLib's at every input, and the code reports overflow exactly when the result doesn't fit 64 bits.
- `Packed` and `Prepared`: `unpack` accepts exactly what `decode` does, names the error's kind for every schema, and keeps the bytes. `encode`, `expand` and `hash_tree_root` are tied to those bytes.
- Native structs: each model lists every field in order. Each contract names its own container and preset, and both branches of the result say something.
- `List`, `Vector` and `ProgressiveList`: every operation says what it does to the items and the limit. That no kept hash is stale is an invariant of the type.
- The new record leaves (`9f41a7b`): no public contract changed. A kept hash over two records is tied to them by an invariant of the page, and a leaf that isn't full keeps none.
- Streaming, compressed input, typed access, views by name, defaults, extended types and unions: no vacuous premise and no empty error branch, apart from the error kinds in finding 9.

**Premises.** `Shared`, `Valid`, `NativeSchema` and `Widths` hold for every shipped block and state at both presets, by theorem. The main theorems have worked instances that show that their premises can be met.

**Panics and loops.** 73 of the 5,400 functions aren't marked total: 21 in the hash planner, all private to the crate, and 52 trait methods that have no body and leave the mark to each implementation. The planner's functions may panic only outside conditions that their callers prove.

**Trust.** src/, specs/, proofs/ and refine/ contain no axiom, `#[trusted]`, `extern` or admitted goal. The 16-lane SHA-256 instructions are proved against Rattle's x86 model. rustc-crate.md states plainly what tools/crate trusts.

**Tests.** `tools/check-spec.sh` admits every declaration and reports the three axioms, on `f6444af` (30,901) and with the new refinement theorems (31,126). On `f6444af`, whose src/ `1d480ee` doesn't change, `tools/check-host.sh` passes, and so does `tools/check-forks.sh` on the 17,826 official fixtures of all four forks.

## What I didn't check

- Rattle itself, its x86 model, and the translator's code beyond our patches' description.
- EthLib against the prose specification.
- That the assembly in the Cargo crate is the proved machine code. rustc-crate.md calls that translation trusted.
