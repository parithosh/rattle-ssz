# Audit of the statements, 22 and 23 December 2026

**No proof is wrong, and I found no wrong output from the released code.** Three groups of public contracts were too weak, so that Rattle also proved wrong code against them (findings 2 to 4). They are fixed, and Rattle now refuses that wrong code. What is left are limits that the docs state, and the wording of one theorem in finding 9.

This is an audit of what the theorems say. I read `f6444af` first, then the changes after it, up to `6c58b65`. The release, `6274fa8`, has the same code, model and proofs as that commit. Line numbers are those of `f6444af`. "The site" is `tools/site/content.py`, which writes `site/`.

**Who did it.** An AI agent, in the same project as the agents that wrote the proofs, and with no part in writing them. That isn't an independent audit. I read the statements that users and EthLib's readers rely on: public contracts, models and the theorems of refine/. I didn't read every lemma.

| | Finding | State |
|---|---|---|
| 1 | No refinement theorem reached EthLib's own beacon types | Fixed for encoding, decoding and roots |
| 2 | A borrowed view may change the preset | Fixed |
| 3 | Some borrowed views promise nothing about their bytes | Fixed |
| 4 | A decoded or cloned cached state doesn't promise its limits | Fixed |
| 5 | README and the site said more than is proved | Fixed |
| 6 | The statement guard missed parts of the statements | Fixed |
| 7 | The coverage table counted too much | Fixed |
| 8 | The list of what is trusted was too short | Fixed |
| 9 | Smaller claims | One open |
| 10 | Pages and docs that disagree with each other | Fixed |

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

**Fixed by `ed1e897`.** `described_matches` (refine/Described.antt:1265) proves that EthLib's `serialize`, `deserialize` and `hashTreeRoot` ignore names, and that a limit no value reaches changes nothing. refine/Shipped.antt states six facts for each of 52 descriptions: every block, signed block and state from phase0 to Gloas, and Gloas's payload envelopes, at both presets. I read these statements as I read the rest, and they say what they should: the only premises are on the value or the bytes. For Deneb to Gloas the left side is a constant that the translator made from EthLib. For the older forks it is one written in refine/Beacon.antt, which applies EthLib's own `SszType.desc` to EthLib's own fork and preset.

**What is still open.** The theorems on per-node roots, `buildProof`, `buildMultiproof`, JSON, defaults and summaries still take a naming, so they don't reach EthLib's beacon types. For paths, refine/Shipped.antt now states at all 52 descriptions that each path we index has EthLib's index, by EthLib's own field names. The converse, and which node a path selects, still use names that we make up. The theorems on verifying proofs and on root binding don't take one. docs/what-is-proved.md says so.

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

**Fixed.** All 349 accessors that return a view now have the old contract, word for word, and the preset beside it. `List::get` and `Vector::get` promise it through `holds`, a new ghost member of `At` that each kind of view defines as "its preset is the one it was read under". The accessors of the containers added since promise it too. I made `At::at` of a container's view always answer with the minimal preset, and **Rattle refuses it.**

### 3. Some borrowed views promise nothing about their bytes

**Statement.** src/borrowed.rt:247 (`U256::as_bytes`), 303 (`as_bytes` of byte vectors, byte lists, bit vectors and bit lists) and 984 (`Prog::inner`) have no `ensures`.

**What is wrong.** A body that returns an empty slice meets a contract that promises nothing. These methods are how a client reads such a field without copying the container, so nothing proved about the view reaches the bytes that it gets. `to_struct`, which copies, does have a contract.

**Evidence.** I gave both `as_bytes` functions the body `self.bytes.split_at(0).0`, which always returns an empty slice. **Rattle builds `//:ssz` and proves it.** Only the ordinary tests notice: the three view tests fail.

**For a user.** A payload's extra data and base fee, an attestation's bits and a signature, read through a view, are right in this code but not by theorem.

**Smallest fix.** `ensures { result.now ≡ self.now.bytes.now }` for `as_bytes`, and `ensures { result ≡ self.now.inner }` for `inner`.

**Fixed,** with these contracts. Every public function of the views now has one. Rattle refuses the empty slice for all four leaf views.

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

**Fixed.** A cached state's model is now its value and its lists' limits. `ssz_decode` promises the limits of the preset that it was given, and I compared them with each fork's schema, for every list field. `clone` and `hash_tree_root` keep their words, which now cover the limits. The other changed contracts are the old ones about the value alone. Rattle refuses the `read_list` above, and a `clone` that gives the Deneb state's votes their own length as the limit. A state that a caller builds by hand may still have other limits, and docs/statement-changes.md says so.

## Claims that say more than the theorems

### 5. README and the site

Five sentences said more than the theorems. **All five are corrected.** README said that two values with one root are equal, which is false without "of one type": the number 1 as a `uint8` and as a `uint64` has one root. It said that cached states and borrowed views keep every promise, and left out the 4 GiB limit. The site said that the proof covers the code that runs, where a live node ran the Cargo crate, and called this audit independent.

### 6. The statement guard

`tools/theorems.py` printed "0 differ" for seven changes to what is proved: an empty contract on `PairHash::pair` or `Item::root`, another container's schema for a cached record or a borrowed view, a dropped invariant of `Packed`, one more axiom in check-spec.sh, and another EthLib commit. **It now catches all seven.**

It now also catches a ghost member that a macro writes, such as the schema of every unsigned integer in src/structs.rt.

### 7. The coverage table

"Summaries" was counted in full, although EthLib lets any value with the same root stand in for a field or a union's payload, and our theorems allowed only the 32-byte root itself. The count went from 19 of 27 to 18.

The general form is now proved (`container_congruence`, `progressive_container_congruence` and `union_congruence` in specs/Summaries.antt). Other rows were completed too: `Schema::generalized_index` computes the index that two of them speak of, `Schema::fits` is the executable check that "Defaults" lacked, and refine/Addresses.antt derives shared addresses from compatibility. I read the new statements, and they say what the rows claim. **The count on `6c58b65` is 26 of 27,** 18 carried over from EthLib and 8 by our own proofs. The last one, how many hashes a tree takes, holds for our model only, because no contract counts steps.

Three more rows are full since the count of 23, and I read the statements behind them:

- **Compatibility.** `Schema::compatible_by_name` takes the field names, and `compatible_named_exact` ties its answer to EthLib's `isCompatible`. Its premise on names is what EthLib's own `wellFormed` asks. The check of a union's options still ignores names, so whoever builds such a union has to ask `compatible_by_name`. The table says so.
- **Value roots.** `Schema::value_root` gives EthLib's root to every value that fits its type, also past 4 GiB (`value_roots`).
- **Basic shapes and missing fields.** `Schema::from_named_json` refuses a document that lacks a field. That is our own proof about names that the caller supplies, and nothing ties the refusal to EthLib's `valueOf`. The table says so.

**One thing to know about that number:** several full rows hold under names that we make up, as finding 1 says.

### 8. What is trusted

README and docs/what-is-proved.md now list, beside the three axioms, Rattle's own base, the checker's native arithmetic, and the Lean translator with our patches. **That list is right.** Two points deserve a reader's attention. The checker proves that the translated theorems hold, and nothing proves that they mean what the Lean ones mean. And Rattle says to rely on a library's contracts only from a program that has a verdict.

### 9. Smaller claims

- **Error kinds.** Native structs, cached states, `hash_tree_root`, streaming, JSON, extended types, defaults and `reencode` refuse for no stated reason. `Schema::encode`, `Schema::decode`, `unpack`, a borrowed view's `check` and the generalized-index functions do prove the kind. The docs now say so. 200,000 mutated inputs each for two native structs showed no difference from the codec.
- **32-bit targets.** The crate doesn't compile for i686. The docs now say that it needs 64 bits.
- **Memory safety of the cached lists.** The docs no longer say that nothing below them is `unsafe`.
- **`Item`'s methods must be `#[total]`** for the lists' own promise to return. The docs now say so.
- **JSON.** docs/what-is-proved.md now says that a `Json` object here carries no field names, and that parsing the text is the caller's.
- **`read_is_written`, open** (refine/Inherit.antt:1128). It assumes that the encoder accepts the value that was read. `typed_canonical` in specs/Lib.antt proves that, so nothing is lost, but this theorem alone is weaker than its name.

### 10. Pages and docs that disagree with each other

None of these touched a theorem. The table shows what I found at `6c58b65`. **All eight are fixed.**

| Where | What it said | What is so |
|---|---|---|
| docs/evidence/parity/features.csv | No hashing on several threads; ready types from Deneb on; names in unions are the caller's to check | All three exist now |
| docs/client-swap.md | No node and no `beacon_chain`, `store` or `network` tests had run | They had. The report now says which version of the swap each test ran on |
| docs/client-swap.md | Links to three files that were only on the branch `client-swap` | The report describes the present swap, whose files are here |
| The site, overview and proofs page | 30,820 declarations, and bugs planted in "the published code", both from `33277dc` | Both now come from `6274fa8`: 33,099 declarations, and 16 planted bugs |
| The site, "Using it" | If a library disagrees with ours, "the bug is yours, or EthLib itself is wrong" | It could also be in what we trust. The page now says so |
| docs/client-api.md | All structs have the client traits and a tested twin | That was so from Deneb to Gloas only. It is now so for all 307 |
| The site, dynamic-ssz page | Size expressions follow "the same rules", proved | The proof is about our reading of the rules, for numbers below 2^128. The page now says so |
| The site, proofs page | The proof runs "down to the code that ships" | It runs down to the code that Rattle builds. rustc builds the Cargo crate |

I then read README, six of the docs and the site once more, as of `5eebff9`, and corrected these:

- README linked a page of the SSZ specification that no longer exists.
- docs/live-node.md pointed to the present swap and to files that aren't here. The nodes ran an older swap, which is on the branch `live-node` with all the samples.
- README and the site said that Lighthouse follows live networks. It did so for one night.
- The overview gave only the smallest of the factors by which dynamic-ssz is faster at Merkle proofs.
- The overview called 4,023 contracts "public functions". 349 of them are models of public types.
- docs/client-swap.md and the site didn't say that the times of the 75,000 writes are single measurements.

## What I checked and found sound

**Definitions against the specifications.**

- All 280 schemas (each container at each preset) equal the types of the Python specification generated from consensus-specs v1.7.0: limits, lengths, order and progressive layouts.
- The field names and order of 282 structs, cached states and views agree with it too, as does the position that each accessor reads.
- With the containers added since, all 478 schemas of consensus types agree in the same way, and so do the field names and positions of 480 structs, cached states and views. The specification has no Python for the builder API's types, so I compared those with builder-specs at `441cb56` by reading. `*_messages_covered` puts every new type in the domain of the theorems about EthLib. Those theorems aren't stated at EthLib's own descriptions of the new types, as they are for the 52 of finding 1.
- On `6c58b65`, all 560 schemas from phase0 to Gloas that have a type in the Python specification equal it, and 562 structs, cached states and views have its field names and positions.
- Offsets, bit lists, padding, the balanced and progressive trees, the length, layout and selector mix-ins, and the proof and multiproof definitions in specs/Lib.antt match ssz-specs, EIP-7916, EIP-7495 and EIP-8016. SHA-256 matches FIPS 180-4.

**Statements.**

- `typed_round_trip` and `typed_canonical` cover every schema, with premises that hold for every value of the Rust types.
- `hash_tree_root_binding` returns two different 64-byte messages, not only the word "collision". Its instances for the four beacon states have no premise left. `hash_tree_root_binding_native` doesn't use EthLib's types at all.
- Single proofs and multiproofs: `verify` accepts exactly when EthLib's verifier does. `prove` and `prove_many` return the nodes at EthLib's indices, in EthLib's order. `branch_sound` states openly that the caller must know that the index exists.
- Schema paths: `generalized_index` and `named_index` return the model's index, `Error::Type` exactly where the model has none, and `Error::Overflow` exactly where it needs more than 64 bits.
- Generalized indices: each function equals EthLib's at every input, and the code reports overflow exactly when the result doesn't fit 64 bits.
- `Packed` and `Prepared`: `unpack` accepts exactly what `decode` does, names the error's kind for every schema, and keeps the bytes. `encode`, `expand` and `hash_tree_root` are tied to those bytes.
- Native structs: each model lists every field in order. Each contract names its own container and preset, and both branches of the result say something.
- `List`, `Vector` and `ProgressiveList`: every operation says what it does to the items and the limit. That no kept hash is stale is an invariant of the type.
- The new record leaves (`9f41a7b`): no public contract changed. A kept hash over two records is tied to them by an invariant of the page, and a leaf that isn't full keeps none.
- Streaming, compressed input, typed access, views by name, defaults, extended types and unions: no vacuous premise and no empty error branch, apart from the error kinds in finding 9.
- `hash_tree_root_threads`: `hash_tree_root`'s contract, word for word, for every number of threads. It is proved never to panic, and not proved to end. The docs say so. The Cargo crate replaces Rattle's proved thread pool with one that isn't proved.
- `verify_overlapping` and `prove_overlapping`: `overlapping_sound` gives the same promise as `multiproof_sound`, and everything that `verify` accepts is accepted here. EthLib refuses such requests, so nothing relates the two.
- Types that contain themselves: `rec_round_trip` holds at every depth, and `deeper` says that a higher limit changes no bytes. That each value has one encoding is tested, not proved, and the docs say so.
- Chunks of another size: `tree_is` and `root_is` give SSZ's own tree and root at 32 bytes. Tag sizes: the code is proved against our transcription of dynamic-ssz's rules. The rules themselves are only tested against it.

**Premises.** `Shared`, `Valid`, `NativeSchema` and `Widths` hold for every shipped block and state at both presets, by theorem. The main theorems have worked instances that show that their premises can be met.

**Panics and loops.** Of all the functions in src/, 91 aren't marked total, leaving out tests: 21 in the hash planner, all private to the crate, 55 trait methods that have no body and leave the mark to each implementation, and 15 for roots on several threads, which are proved never to panic. The planner's functions may panic only outside conditions that their callers prove.

**Trust.** src/, specs/, proofs/ and refine/ contain no axiom, `#[trusted]`, `extern` or admitted goal. The 16-lane SHA-256 instructions are proved against Rattle's x86 model. rustc-crate.md states plainly what tools/crate trusts.

**Tests.** On `6c58b65`, `tools/check-spec.sh` admits all 33,099 declarations and reports the three axioms, `tools/check-host.sh` passes, and `tools/check-forks.sh` passes on all 49,708 official fixtures from phase0 to Gloas. `tools/theorems.py` finds none of the 6,794 statements it knew at `bdcdb70` changed. `tools/theorems.py` finds no difference between the statements of that commit and those on `main`. I didn't run the whole proof build of either. I ran it only on trees with wrong bodies in them.

## What I didn't check

- The derive macros and traits for a client's own types (tools/crate/client and tools/crate/derive). Nothing in them is proved, and client-api.md says so and lists what is trusted.
- Rattle itself, its x86 model, and the translator's code beyond our patches' description.
- EthLib against the prose specification.
- That the assembly in the Cargo crate is the proved machine code. rustc-crate.md calls that translation trusted.
