# Statement changes on statement-fixes

**Please approve these statement changes.** Each one follows from an audit finding on branch `statement-fixes` (base ba3ebed). Four of them change what the library accepts or returns. The rest only make contracts say more.

`tools/theorems.py` flags these changes, and it should: the audit asked for them. All audit findings held up against consensus-specs v1.6.1, `ssz/simple-serialize.md`. In refine/, no theorem's statement changed.

## Four definitions now follow the specification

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

## Three helper theorems changed

**`compatible_union_options`** (specs/CompatUnion.antt) stated the old rule, so `compatible_legacy_unions` replaces it:

```
old: compatible (union_of (choices …)) (union_of (choices …)) ≡ options_agree compatible (choices …) (choices …)
new: compatible (union_of ss) (union_of ts) ≡ same_type ss ts
```

**`read_list_var` and `write_list_var`** (specs/StructsList.antt) took `Valid s` and now take `Valid (list_of s m)`. With `s = None` the old premise holds and the list no longer reads or writes, so the old statements are false.

The guard also flags `Doc` in specs/Json.antt. Only a comment inside it changed.

## Contracts that now say more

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

## New theorems

- `compatible_reflexive` and `compatible_symmetric` (specs/CompatLaws.antt) cover legacy unions. The first holds for every valid schema, the second for every schema. Both assume only the shape that `Schema` can hold. The versions in refine/ stay as they were.
- `deneb_block_resolves` and `deneb_state_resolves` (specs/ExprDeneb.antt) prove what the doc claimed. For constants that give the names a preset's values, the shape resolves to that preset's schema. The state needs a `usize` above 2^40.

## Tests whose expectations changed

- `schemas_without_defaults` and `views_by_name` used a legacy union as a type without a default. They now use a compatible union.
- `refusals` in the JSON tests expected a legacy union to be refused. It now expects that of `None` and of an unknown selector.

# Statement change on hardening

**Please approve this statement change.** A size expression may now have at most 2000 parentheses open at once. The parser recurses once for each, so a line of 36,000 used to overflow the stack.

| Definition (specs/Expr.antt) | Old | New |
| --- | --- | --- |
| `eval env cs` | the parsed value | the same when `shallow 0 cs`, else `none` |

`max_nesting` (2000) and `shallow` are new. `shallow open cs` says that with `open` parentheses open before `cs`, no more than 2000 are ever open in it. The parser's own definitions, `sum` to `atom`, are unchanged.

No contract's text changed. The contracts of `eval`, `read_line`, `config_value`, `read_config_line`, `load_preset`, `load_config` and `Shape::resolve` all go through this definition. For text that nests deeper, `eval`, `config_value` and `resolve` now return `None`, the line readers return `Bad`, and the loaders count the line as skipped. For all other text the results are as before.

`tools/theorems.py` flags three names: `eval`, and in specs/ExprDeneb.antt `eval_word`, whose statement is unchanged and whose proof is new, and its private helper `eval_from`, which now also takes `shallow 0 cs ≡ true`.
