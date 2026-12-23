# Statement changes

## Gloas at consensus-specs v1.7.0 (branch gloas-1.7, base f80370a, approved and merged)

The Gloas types changed in the specification, so our Gloas schemas did, and every theorem about them now speaks of the v1.7.0 types. `tools/theorems.py f80370a` lists 21 differences, all in Gloas. The types cause all of them:

- **Schemas.** `gloas_IndexedAttestation`, `gloas_Attestation`, `gloas_ExecutionPayloadBid`, `gloas_PayloadAttestation`, `gloas_BeaconBlockBody` and `gloas_BeaconState` are progressive containers, and most of their lists are progressive lists. `gloas_BuilderPendingWithdrawal` lost a field and `gloas_BuilderPendingPayment` gained one. The Rust structs' models follow.
- **Payload bid codec.** A bid now holds a list, so it may not encode. `ssz_encode` and `hash_tree_root` of `ExecutionPayloadBid` and `SignedExecutionPayloadBid` return a `Result`, with the contract every struct with a list has. Their `to_value`, which only containers of fixed fields have, is gone.
- **`forks_paths_exact`** (refine/Paths.antt), Gloas block, signed block and state only. It said EthLib gives a path an index exactly when our model does (`PathsExact`). Gloas now has progressive lists, which EthLib indexes past their limits, so the old statement is false for it. The new one (`PathsWithin`) says a path EthLib indexes is one of ours, at the same index, or one that names a position at or past a progressive list's limit. Electra and Fulu keep `PathsExact`.

New statements: the contracts of the new Gloas structs, `gloas_envelopes_covered` (refine/Progressive.antt), and the contracts of the progressive list codecs in src/structs.rt. The domain, well-formedness, root, path-agreement and state-binding theorems of Gloas keep their words.

## New: EthLib describes the same containers (branch gloas-1.7)

`deneb_described`, `electra_described`, `fulu_described` and `gloas_described` (refine/Beacon.antt) are new. No statement changed for them. The translated EthLib library now holds EthLib's consensus containers too, still at pin 91199f4, so tools/check-spec.sh needs a tree from the current tools/gen-ethlib.sh. The translator named three EthLib lemmas differently in the larger tree, and refine/Gindex.antt and refine/Inherit.antt follow.

## Deneb at consensus-specs v1.7.0 (branch gloas-1.7, approved and merged)

This corrects a schema definition. `deneb_BeaconBlockBody true`, the minimal preset's block body, held at most 32 blob commitments, as consensus-specs v1.5.0 had it. From v1.6.0-beta.0 on the bound is 4096, as on mainnet. The old schema gave every minimal Deneb block a root that today's specification does not, and it refused bodies with 33 or more commitments.

```
old: list_of (byte_vector 48) (cond minimal 32 4096)
new: list_of (byte_vector 48) 4096
```

Every theorem and contract about Deneb blocks keeps its words and now speaks of the corrected schema. No other Deneb bound differs between the v1.5.0 and v1.7.0 presets, and tools/forks.py gives Electra and Fulu the same schemas from v1.7.0 as before.

`deneb_block_resolves` and `deneb_state_resolves` (specs/ExprDeneb.antt) are back, since a cleanup had removed them while the docs still cited them. The first now asks for 4096 commitments in both presets.

## Audit fixes (branch statement-fixes, approved and merged)

Each one follows from an audit finding on branch `statement-fixes` (base ba3ebed). Four of them change what the library accepts or returns. The rest only make contracts say more.

`tools/theorems.py` flags these changes, and it should: the audit asked for them. All audit findings held up against consensus-specs v1.6.1, `ssz/simple-serialize.md`. In refine/, no theorem's statement changed.

### Four definitions now follow the specification

These are definitions, so every theorem that uses them keeps its text and now speaks of the corrected rule.

| Finding | Definition | Old | New |
| --- | --- | --- | --- |
| A1 | `default_of (union_of …)` | `none` | the first option's selector and its default |
| A2 | `compat_step` on two `union_of` | `options_agree rec ss ts` | `same_type ss ts` |
| A4 | `Valid (list_of s _)` | `Valid s` | `Valid s × (is_none_option s ≡ false)` |
| A4 | `Valid (vector_of s n)` | three conditions | the same, and `is_none_option s ≡ false` |
| A4 | `Valid (container ss)` | three conditions | the same, and `has_none ss ≡ false` |
| A5 | `json` and `read` on `union_of` | refused | selector below 128, then the option's document |

`fixed_err` follows `Valid`: a list, vector or container that holds None is `err_schema`. In refine/, the decision procedure `valid_ok` now answers false for None.

The specification does not settle two points, so these are our choices:

- A bare `Schema::None` stays valid, as the type of the option that holds it. It encodes as no bytes.
- `None` has no JSON document in either direction, because the specification does not say what its `data` is.

### Three helper theorems changed

**`compatible_union_options`** (specs/CompatUnion.antt) stated the old rule, so `compatible_legacy_unions` replaces it:

```
old: compatible (union_of (choices …)) (union_of (choices …)) ≡ options_agree compatible (choices …) (choices …)
new: compatible (union_of ss) (union_of ts) ≡ same_type ss ts
```

**`read_list_var` and `write_list_var`** (specs/StructsList.antt) took `Valid s` and now take `Valid (list_of s m)`. With `s = None` the old premise holds and the list no longer reads or writes, so the old statements are false.

The guard also flags `Doc` in specs/Json.antt. Only a comment inside it changed.

### Contracts that now say more

Each new contract implies the old one.

| Finding | Function | Added |
| --- | --- | --- |
| B1 | `DepositProof::new`, `roots` | `Some` exactly for 33 roots, and the value is those roots |
| B1 | `Bitlist::from_bytes`, `as_bytes` | `Some` exactly for a bitlist's bytes; the bytes are what `write_value` writes |
| B1 | `Bitvector::from_bytes`, `as_bytes`, `len`, `to_bits` | the same, with the count and the bits |
| B1 | `deneb_block`, `deneb_state`, `deneb_constants` | the result is a named shape or table in specs/ExprDeneb.antt |
| B2 | `ExtSchema::hash_tree_root`, `Err` | was `⊤`; now fits → encodes → `rootable` → the root-side value writes → `⊥` |
| B2 | `ExtValue::lowered`, `Err` | was `root ≡ true`; now also `rootable → ⊥` |
| B3 | the 63 generated `hash_tree_root` that return a `Result`, `Ok r` | was the root alone; now also `(write_value …).0` |
| A4 | trait `Variable::facts` | the schema is not None |

Two private contracts, `plan` and `plan_leaf` in src/packed.rt, gained the same fact as `Variable::facts`. The packed code is unchanged.

Two behaviors change without a weaker or different contract. `ValueDecoder::feed` returns `Error::Type` for a schema of another shape instead of dropping the bytes (B4). A generated union's `hash_tree_root` checks its size first, so it refuses a value that does not encode (B3).

### New theorems

- `compatible_reflexive` and `compatible_symmetric` (specs/CompatLaws.antt) cover legacy unions. The first holds for every valid schema, the second for every schema. Both assume only the shape that `Schema` can hold. The versions in refine/ stay as they were.
- `deneb_block_resolves` and `deneb_state_resolves` (specs/ExprDeneb.antt) prove what the doc claimed. For constants that give the names a preset's values, the shape resolves to that preset's schema. The state needs a `usize` above 2^40.

### Tests whose expectations changed

- `schemas_without_defaults` and `views_by_name` used a legacy union as a type without a default. They now use a compatible union.
- `refusals` in the JSON tests expected a legacy union to be refused. It now expects that of `None` and of an unknown selector.

# Statement change on hardening

Approved and merged. A size expression may now have at most 2000 parentheses open at once. The parser recurses once for each, so a line of 36,000 used to overflow the stack.

| Definition (specs/Expr.antt) | Old | New |
| --- | --- | --- |
| `eval env cs` | the parsed value | the same when `shallow 0 cs`, else `none` |

`max_nesting` (2000) and `shallow` are new. `shallow open cs` says that with `open` parentheses open before `cs`, no more than 2000 are ever open in it. The parser's own definitions, `sum` to `atom`, are unchanged.

No contract's text changed. The contracts of `eval`, `read_line`, `config_value`, `read_config_line`, `load_preset`, `load_config` and `Shape::resolve` all go through this definition. For text that nests deeper, `eval`, `config_value` and `resolve` now return `None`, the line readers return `Bad`, and the loaders count the line as skipped. For all other text the results are as before.

`tools/theorems.py` flags three names: `eval`, and in specs/ExprDeneb.antt `eval_word`, whose statement is unchanged and whose proof is new, and its private helper `eval_from`, which now also takes `shallow 0 cs ≡ true`.

# Statement change on packed-blocks

No theorem, contract or definition says less, and none says anything else.

`Packed` has a new private field, `tab`: the plan of its schema, for its root to follow. The model of `Packed` takes one argument for each field, so its text changed from `λ schema fixed_bytes fields size. …` to `λ schema fixed_bytes fields size tab. …`. What follows is the same, and `tab` doesn't occur in it: a record still stands for the same schema and bytes. `tools/theorems.py` flags `model of Packed` for this alone.

# Statement change on view-root

No theorem, contract or definition says less, and none says anything else.

To let the view root walk items of any `Kind`, the first impl block of `List` and `Vector` in src/borrowed.rt is now bounded by `T: Kind` instead of `T: At<'a>`. `At<'a>` extends `Kind`, so the bound is weaker: the same methods now apply to more item types. `get` moved to a second impl block that keeps `T: At<'a>`.

| Function (src/borrowed.rt) | Old impl bound | New impl bound |
| --- | --- | --- |
| `List::len`, `List::is_empty`, `List::as_bytes` | `T: At<'a>` | `T: Kind` |
| `Vector::len`, `Vector::as_bytes` | `T: At<'a>` | `T: Kind` |

The signatures and contracts of these five are unchanged word for word. `tools/theorems.py` keys a contract by its impl header, so it lists all five as gone.

## Cached states promise their lists' limits (branch proved-api, base origin/release)

A cached `BeaconState`'s model was its SSZ value, which says nothing of the limits that its lists were made with. So no caller could prove that a decoded state's lists had room for an item, and `clone` and `hash_tree_root` could have changed a limit without breaking their contracts. The same holds for the four forks.

The model is now `Cached.State` (specs/Cached.antt): the value (`Cached.plain`) and the list fields' limits in the order of the fields (`Cached.bounds`). Every contract that spoke of `self.now` as a value now says `Cached.plain self.now` and is otherwise in the same words. What is stronger:

- **`ssz_decode`** and `read_at`: on `Ok`, the state's limits are those of the preset that was passed.
- **`clone`, `hash_tree_root` and `settle`** keep their words, `copy ≡ old` and `self.new ≡ self.old`, which now cover the limits.
- **`read_list`, `progressive_read_list` and `read_bytes`** (src/cached.rt, private to the crate) promise the limit they were given.

`ssz_decode` has its promises in two clauses, `value` and `limits`, since a tactic loses sight of the limits beside the schema of 28 or more fields.

`tools/theorems.py` against origin/release lists 20 names: the model, `ssz_encode`, `ssz_decode`, `root` and `hash_tree_root` of each fork's cached state.

A state built by hand may still have other limits, as before: no contract asks for more. `src/contract_tests.rt` has a caller for each fork that decodes a state, clones it, takes its root and then proves that a vote fits. `List`, `ProgressiveList` and `Vector` promised their limits and lengths already.

## Views: stronger contracts (audit-2)

Every contract here says more than before; none says less. They close two gaps the audit found in the borrowed views.

**A view now keeps the preset it was read under.** Before, an accessor or `get` promised the field's value under `result.minimal` but never that `result.minimal` was the view's own preset. A nested view under the other preset met the contract and had another root: for Fulu's withdrawals, limits 4 and 16, the empty list is the same value under both, and the two roots differ.

`At<'a>` gains a ghost, `holds : Self → Bool → Type 0`: that a view holds preset `m`. It is `x.minimal ≡ m` for `List`, `Vector`, `View`, `Bytes`, `ByteList`, `BitVector` and `BitList`, `⊤` for `u64`, `u8`, `bool`, `[u8; N]` and `U256`, whose value no preset sets, and the inner list's for `Prog`.

| Contract | Added to its ensures |
| --- | --- |
| `At::at` (trait, src/borrowed.rt) | `× holds result minimal` |
| `View::field` (crate-private) | `× A-At.holds result self.now.minimal` |
| `List::get`, `Vector::get` | in `Some x`: `× T-At.holds x self.now.minimal`, which for a list, vector, view or byte or bit view is `x.minimal ≡ self.now.minimal` |
| Each generated accessor (src/borrowed/{deneb,electra,fulu,gloas}.rt) whose field the preset can set | `× (result.minimal ≡ self.now.minimal)`, or `result.inner.minimal` for a Gloas `Prog` |

**Three public functions had no contract.** Each now has one.

| Function (src/borrowed.rt) | New ensures |
| --- | --- |
| `U256::as_bytes` | `result.now ≡ self.now.bytes.now` |
| `as_bytes` of `Bytes`, `ByteList`, `BitVector`, `BitList` (the `leaf_view!` macro) | `result.now ≡ self.now.bytes.now` |
| `Prog::inner` | `result ≡ self.now.inner` |

Every public function in src/borrowed.rt and the generated views now has an `ensures`. `tools/theorems.py` lists the changed contracts, and does not list the three new ones, which had no theorem before.

## Native structs at any preset (branch presets, base cand at 816893e)

Additions only: `tools/theorems.py` against the base lists nothing changed or gone. What is new:

- **`Preset`** (src/preset.rt), its getters, `known`, `from_constants`, `constants` and `load`, and `NoPreset`.
- **The methods named `_with`** of each struct that a preset changes. Their contracts have the words of the methods with `minimal`, with the schema `X_with preset.now` in place of `X minimal`.
- **specs/Presets.antt**: `Numbers`, `Good`, `Named`, `Pinned` and `Fit`, the schemas `X_with`, and `X_is`, which says that `X_with (known minimal)` is `X minimal`.
- **refine/Presets.antt**: `*_covered_with`, that every such schema at every `Good` preset is in the domain of the theorems about EthLib.
- **`VariableIn<C>` and `CheckedIn<C>`** (src/structs.rt): `Variable` and `Checked` over any argument that a schema depends on. Each `Variable` is a `VariableIn<bool>`, and the consensus types are `VariableIn<Preset>` too.

- **`Sizes`** (src/structs/widths.rt, private to the crate): what has the numbers of a preset. The structs' code is generic over it. `Known(minimal)` gives constants, and a `Preset` its fields.

The bodies of the methods with `minimal` changed: they call that code at `Known(minimal)`, and those named `_with` call it at the preset.
