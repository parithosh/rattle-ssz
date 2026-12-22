# rattle-ssz

Ethereum's [Simple Serialize](https://github.com/ethereum/consensus-specs/blob/master/ssz/simple-serialize.md), with a machine-checked proof that the code is right.

It is written in [Rattle](https://github.com/anthropics/rattle), a dialect of Rust whose compiler checks proofs about the code. The specification is [EthLib](https://github.com/ethereum/EthLib), Ethereum's own SSZ in Lean, translated and checked again here. What encoding, decoding and hashing mean is EthLib's word, not ours.

It is an experiment, not yet a production library. No client ships it. It does run inside one: Lighthouse with rattle-ssz follows live networks beside an unmodified node, and their roots agree.

## Use it

With ordinary stable Rust, as a Cargo crate:

```sh
tools/package-crate.sh ../rattle-ssz-crate      # then: rattle-ssz = { path = "../rattle-ssz-crate" }
```

```rust
use rattle_ssz::structs::fulu::SignedBeaconBlock;

let block = SignedBeaconBlock::ssz_decode(&bytes, false)?;   // false: mainnet, true: minimal
let root = block.message.hash_tree_root(false)?;
let again = block.ssz_encode(false)?;
```

Or check a block and read it where it lies, without decoding it:

```rust
use rattle_ssz::borrowed::fulu::SignedBeaconBlockView;

let view = SignedBeaconBlockView::check(&bytes, false)?;
let slot = view.message().slot();
```

Other ways in: [cached lists and states](docs/cached-lists.md) that rehash only what changed, schemas built at run time (`Schema`, `Packed`), streaming, proofs and multiproofs, JSON, views across forks, and preset files.

rustc doesn't check the proofs, and the crate picks its SHA-256 instructions at run time from code that is tested, not proved. [docs/rustc-crate.md](docs/rustc-crate.md) says exactly what you trust there. The proved build uses Rattle's own compiler and runs on x86-64 Linux.

## What is proved

- For every beacon block and state from Deneb to Gloas, encoding, decoding and hashing give what EthLib gives on its own type of that name, and refuse what it refuses. [refine/Shipped.antt](refine/Shipped.antt) states it for all 28, one line each.
- Encoding undoes decoding and decoding undoes encoding. Each value has one encoding.
- SHA-256 is SHA-256, down to the AVX-512 machine code.
- Two values with one root are equal, or you hold a SHA-256 collision.
- Cached states, borrowed views, proofs and multiproofs keep the same promises.

<<<<<<< HEAD
[docs/what-is-proved.md](docs/what-is-proved.md) has every theorem by name, with its premises. [docs/ethlib-coverage.csv](docs/ethlib-coverage.csv) compares us with EthLib's own list, row by row.
=======
- `hash_is_pair` and `pair_is_hash`: our `pair` is EthLib's
  `Sha256.hash` on every 64-byte input. `compress_is_compress` relates the
  compression functions at any state and block, and `lanes_are_sha256` and
  `results_are_sha256` carry this to each lane, and to every row that a plan
  hashes.
- `branch_refines`: a single proof verifies in our model exactly when
  EthLib's `verifyMerkleProof` returns `ok true` (`valid_branch_refines` for
  `isValidMerkleBranch`). `prove_verifies` shows every proof our tree
  produces verifies under EthLib, and `prove_agrees` that its siblings are
  exactly EthLib's branch nodes at `getBranchIndices`.
- `multiproof_refines`: a multiproof verifies in our model (`Collect`) exactly
  when EthLib's `verifyMerkleMultiproof` returns `ok true`, for every request;
  both sides reject the same malformed ones. `prove_many_agrees`: `prove_many`'s
  helpers are exactly EthLib's `getHelperIndices` nodes, in EthLib's order,
  and `prove_many_verifies` shows every multiproof it builds verifies under
  EthLib.
- `writes_all`: on every schema in the core domain `Shared` (no legacy
  unions, no progressive byte lists), our encoder's output equals EthLib's `serialize` of the embedded value, for
  any field naming. `deneb_shared` and `forks_shared` show every Deneb,
  Electra, Fulu and Gloas block, signed block and state schema is in that
  domain, including lists of containers.
- Progressive byte lists: EthLib types them as a progressive list of `uint8`,
  so `refine/Progressive.antt` maps each one to that form (`norm_schema`,
  `norm_value`) and proves our bytes and tree unchanged by the mapping. The
  shipped domain is `Covered s = Shared (norm_schema s)`, which contains every
  `Shared` schema and every progressive byte list; `writes_covered`,
  `default_covered` and `roots_covered` carry the encoder, default and root
  results to it. `gloas_envelopes_covered` puts Gloas's execution payload
  envelopes, whose transactions are progressive byte lists, in it.
- Beacon containers: `deneb_described`, `electra_described`,
  `fulu_described` and `gloas_described` ([refine/Beacon.antt](refine/Beacon.antt))
  show that EthLib's description of its own typed container
  (`SszType.desc (BeaconState mainnet .glamsterdam)` and the like) is the one
  our schema gives, for the block, signed block and state of every fork, and
  Gloas's payload envelopes, under both presets. Two things are matched by
  rule: field names come from EthLib, since our schemas have none, and a
  progressive list without a limit is our limit of `usize::MAX`.
  `tools/gen-ethlib.sh` translates EthLib's containers with the codec.
- `proof_binding` and `multiproof_binding`: two proofs that `Proof::verify`
  or `MultiProof::verify` accepts for one index set and root carry the same
  leaves, or yield a SHA-256 collision (EthLib's `MessageCollision`, equivalent
  to our `Collision`). `overlap_binding` extends this to two different
  requests: they agree on every index both claim, or yield a collision.
  `single_claim` shows `Proof::verify` and `MultiProof::verify` accept the
  same single claims. `helpers_exact`, `helpers_bound` and `helpers_cut`
  count a multiproof's helpers, from EthLib's helper-index theorems, and
  `helpers_run` bounds a run of `k` consecutive claims at depth `d` below by
  `d - log2 k` helpers.
- At EthLib's own beacon types: the refinement theorems below speak of a
  schema's type under a naming that knows only how many fields a container
  has, so their types have made-up names, and a limit where EthLib's
  progressive lists have none. `described_matches`
  ([refine/Described.antt](refine/Described.antt)) proves that EthLib's
  `serialize`, `deserialize` and `hashTreeRoot` read no field name, and that
  a limit no value reaches changes nothing. So
  [refine/Shipped.antt](refine/Shipped.antt) states, at EthLib's own
  descriptions such as `E.deneb_mainnet_state`, what we write, read, refuse
  and root, for every Deneb, Electra, Fulu and Gloas block, signed block and
  state and Gloas's payload envelopes, at both presets.
- `to_le_list`: EthLib's little-endian bytes are ours at every width.
- Roots: `roots_all` proves that our tree root equals EthLib's
  `hash_tree_root` of the embedded value for every `Shared` schema that is
  also `NativeSchema` and has SSZ's integer widths (`Widths`), given
  `PairIsSha` (discharged by `pair_is_sha`).
  `beacon_state_root` and the block, signed-block and state corollaries for
  Deneb, Electra, Fulu and Gloas take their domain premises from the
  computational checks, both presets.
- Per-node roots: `node_root_agrees` shows EthLib's `nodeRoot` at every
  generalized index where our tree has a node, zero-padding subtrees
  included, is our node's root. `build_proof_refines` and
  `build_multiproof_refines` show EthLib's `buildProof` and `buildMultiproof`
  return exactly our proof's siblings and our multiproof's helpers. Conversely,
  `node_root_answers_iff` shows EthLib's `nodeRoot` refuses at every index
  where our tree has no node, index 0 included, so it answers exactly where
  our tree has a node.
- Decoding: `reads_all` shows that what our decoder accepts, EthLib's
  `deserialize` accepts with the same value; `accepts_all` shows the
  converse; `refusals_all` shows that EthLib's refusals map to our model's
  `decode_kind`. Refusal kinds hold for inputs under 4 GiB: at or above that,
  we report `Overflow` first, while EthLib's bit lists can still accept.
  `read_fits` shows every decoded value fits its declared type (EthLib's
  `fits_of_deserialize`).
- Byte aliases: `byte_vector_encodes`, `byte_vector_decodes` and
  `byte_vector_tree` show a byte vector and a vector of `uint8` holding the
  same bytes encode, decode and build one tree alike, refusal kinds included;
  `byte_list_*` do the same for byte lists and lists of `uint8` (EthLib's
  `Codec/Aliases`, through `encodes_alike` and `decodes_alike`). Decoding
  refusal kinds hold for inputs under 4 GiB, as above.
- Merkleization cost: `hashes_cost` equates the number of forks in our
  model's `Tree` with EthLib's `subtree_cost`, giving `merkleize_cost` and
  `packed_cost` (fewer than 2·chunks + depth hashes) and `hashes_full`. It
  counts the model tree's hashes, not the `pair` calls the executable makes,
  which no contract counts. Zero subtrees count
  as free, as in EthLib's table. `padding` in `src/merkle.rt` reads a
  precomputed table, proved equal to `zero_root` up to depth 64
  (`specs/ZeroRoots.antt`), so it hashes nothing there. The packed path's
  own zero nodes in `src/packed/hash.rt` are still hashed.
- Encoded size: `encoded_representable`, `uint_size` and `representable_size`
  tie our output length to EthLib's `Representable`. `representable_size`
  derives EthLib's `Fits` from well-formedness. `writes_iff_representable`
  shows our encoder accepts a value of the declared shape exactly when a size
  within the four-byte offset bounds exists, so such a value is refused only
  by an offset overflow (EthLib's `representable_iff_serializes`).
- Well-formedness: `well_formed_ok` shows our descriptors pass EthLib's
  `Desc.wellFormed` given integer widths in {1,2,4,8,16,32} and distinct
  field names; `width_needed` and `names_needed` show both premises are
  necessary. Under the canonical naming, `deneb_formed` and `forks_formed`
  discharge it for every shipped schema.
- Headline: `hash_tree_root_binding` (refine/Statement.antt), stated with
  only our model and EthLib's SHA-256: two encodable values with one root are
  equal or yield two different 64-byte messages with one digest. Its premises
  are our own (`Shared`, `Valid`, `NativeSchema`, `Widths`); the proof goes
  through EthLib's `hash_tree_root_binding` under the canonical naming, and
  the Deneb, Electra, Fulu and Gloas state instances have no premise; an independent proof from
  our own `root_binding` is kept as `hash_tree_root_binding_native`.
- Round trip and canonicality through EthLib: `read_canonical` (EthLib's
  `deserialize_injective`), `read_is_written` (`serialize_of_deserialize`),
  `round_trip_ethlib` (`round_trip_of_encoding`) and `encoding_injective`
  (`serialize_injective_of_encoding`). `embed_inj` shows by induction on the
  schema that `embed` is injective on encodable values, without our own
  round trip.
- Type paths: `path_gindex` (refine/Paths.antt) shows that wherever our
  `get_generalized_index` gives a schema path an index, EthLib's
  `getGeneralizedIndex` gives the same path the same index. It covers
  container fields (named by the naming, by slot in a progressive
  container), packed basic elements (their chunk), vectors and lists of
  composites, byte and bit arrays, the length, layout and selector mix-ins,
  progressive lists and containers, and compatible-union options. Its
  premises are `Shared`, `Valid`, SSZ integer widths, distinct field names
  and progressive limits of at most 2^64. `path_gindex_back` is the
  converse under the canonical naming: every path EthLib indexes on one of
  our types is one of our paths with the same index, or it names a
  progressive list's position at or past its limit. EthLib ignores that
  limit, so it indexes positions our model refuses (`progressive_absent`).
  On schemas without progressive lists the two agree exactly
  (`path_gindex_iff`); `deneb_paths_exact` and `forks_paths_exact` give this
  for every shipped block and state up to Fulu, and `path_gindex_exact`'s two
  directions for Gloas's, which have progressive lists. Our progressive tree ends after 2^64
  chunks while EthLib's spine continues (`spine_cap`), hence the limit
  premise. `path_selects` carries EthLib's `PathSelects.reads` over: the node
  EthLib selects along one of our paths is our tree's node at our index.
  `progressive_element_index` and `progressive_element_depth` give the
  progressive case in EthLib's level arithmetic: the elements of spine level
  `l` sit at depth `3l + 2`. `progressive_field_address` and
  `union_option_address` show fields at one layout slot share an index and
  every union option hangs at node 2.
- Summaries: `list_summary` and `container_summary` (EthLib's
  `hash_tree_root-list_summary` and `-container_roots`) show EthLib's root
  of the summary value is our root of the full value, as do
  `vector_summary`, `progressive_list_summary`,
  `progressive_container_summary` and `field_summary` (one field replaced by
  its root), each with an instance at a shipped type. `union_summary` does the
  same for a compatible union's payload (EthLib's `hashTreeRoot_union_congr`).
- JSON: `Schema::to_json` in [src/json.rt](src/json.rt) produces the model's
  document; `maps` ties that document to EthLib's `jsonOf`, and
  `round_trip` reads it back with EthLib's `valueOf`, for types EthLib's
  `Desc.wellFormed` accepts. `Schema::from_json`
  accepts exactly the model reader's documents; `read_sound` shows each is
  what `to_json` writes for the value read, `read_write` that every written
  document reads back, and `reads` that EthLib's `valueOf` reads each
  accepted document as our value, again for well-formed types. The reader is stricter than EthLib: it
  refuses uppercase hex.
>>>>>>> ed1e897

**What you still trust.** Rattle: its checker with native arithmetic, its front end, and its models of x86 and Linux. The Lean translator, with [our patches](tools/translator-patches). Three axioms of classical mathematics. And EthLib itself, as the reading of the English specification. No proof covers speed, stack depth or memory use.

## Check it yourself

You need a built [Rattle at 3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) (its bootstrap takes a few hours), and EthLib translated by `tools/gen-ethlib.sh`.

```sh
tools/check-spec.sh RATTLE ETHLIB_TREE       # the mathematics: must say 0 not admitted, and name the same three axioms
bazel test --jobs=2 --override_module=rattle=RATTLE --define=processor=avx512 //:ssz_test //bench:deneb
                                             # the code: Rattle proves every contract. About 20 minutes and 25 GB
tools/check-forks.sh VECTORS                 # Ethereum's official test vectors, v1.7.0
python3 tools/theorems.py OLD_TREE NEW_TREE  # whether a change altered any public promise
python3 tools/evidence/tamper.py HEAD OUT    # plants bugs and shows that the checks catch them
```

## Where things are

| | |
|---|---|
| `src/` | the code, with its contracts |
| `specs/` | our model of SSZ |
| `refine/` | the proofs that the model is EthLib's |
| `proofs/` | the lemmas that tie the code to its contracts |
| `tools/` | generators for the beacon types, the checks, the crate |
| `docs/` | what is proved, cached states, the Lighthouse trial, statement changes |
| `site/` | the write-up, with every chart |
