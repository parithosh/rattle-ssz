# What is proved, theorem by theorem

This is the long version, for a reviewer. The [README](../README.md) has the short one, and [audit-2.md](audit-2.md) is a skeptic's reading of these statements with what we did about it.

The codec handles booleans, unsigned integers through 256 bits, byte and bit
sequences, vectors, lists, containers, progressive layouts and tagged unions.
`hash_tree_root` uses SHA-256. `prove` and `prove_many` take generalized indices.
`Schema` carries no field names, so a compatible union's options are checked by
type and layout alone: the caller checks that fields at one slot share a name,
and `Schema::compatible_by_name` answers that for two types.
It has no Go code generation. [src/tags.rt](../src/tags.rt) has dynamic-ssz's tag
expressions.

For schemas without legacy unions, `schema.unpack(&bytes)`
returns an owned `Packed` record. It validates offsets, sizes, booleans and bit
padding, stores fixed fields contiguously, and splits out variable children.
`record.encode()` rebuilds the offsets in a fresh buffer. `record.expand()`
materializes the editable `Value`. `record.hash_tree_root()` batches independent
pairs across subtrees in eight SIMD lanes, or sixteen with AVX-512, without
retaining a tree between calls.

## What Rattle proves

The [executable contracts](../src/lib.rt) refer to [AnTT specifications](../specs/Lib.antt).
The [invariants](../proofs/Invariants.antt) and [proofs](../proofs/Lib.antt) connect
the loops to the mathematical recurrences.

- The [recursive codec](../src/codec.rt) accepts exactly the schema/value and
  schema/byte pairs specified by `write_value` and `read_value`. On success
  it produces the specified bytes or typed value. `typed_round_trip` proves
  decoding recovers every successfully encoded native value. `typed_canonical`
  proves encoding recovers every accepted byte string. These cover nested
  containers, lists, vectors, progressive wrappers and tagged unions. The
  contracts distinguish rejection from success. A schema is refused when the
  fixed part of any type in it reaches 2^32 bytes, even where the specification
  would encode a value of it, such as an empty list of such a type. When `encode` refuses a
  valid schema, its error is the kind the model's `encode_err` names, which
  `refuses_or_outside` (refine/Codec.antt) ties to EthLib's refusal. The one
  exception is written into that statement: an integer variant of the wrong
  width, or a bit list of 2^32 packed bytes or more. For every schema,
  `encode` and `decode` refuse with the kind the total models
  `encode_refusal` and `decode_refusal` name (specs/Refusal.antt), which
  check the schema itself first (`fixed_err`, in EthLib's `wellFormed`
  order) and reduce to `encode_err` and `decode_kind` on valid schemas.
  When `decode` refuses a valid schema, its error is the kind `decode_kind`
  names, and
  `refusals_all` ties `decode_kind` to EthLib's refusal for inputs under
  4 GiB.
- The [packed codec](../src/packed.rt) accepts exactly the same bytes as `decode`
  for `Packable` schemas (no legacy unions; compatible unions and progressive
  types included). `unpack` refuses with the kind `pack_refusal` names
  (specs/Refusal.antt), for every schema; a legacy union is refused as
  `Error::Schema` where it is reached. A packed compatible union keeps its
  bytes whole and its option is laid out again at each `hash_tree_root`, so
  `variable` does not reach inside it. On the covered domain the packed
  verdict is EthLib's (`covered_packable`, on the covered domain the verdict is EthLib's
  `unpack_refusals`, `unpack_accepts` in refine/Packed.antt). Every successful
  `unpack` preserves the schema and input bytes. `encode` rebuilds those bytes,
  `expand` produces the recursive decoder's value, and `variable` selects the
  requested variable child in declaration order or returns `None` out of range.
  Integer and byte-vector runs bypass the field table by `repeated_rows`.
- Little-endian integers round-trip at any byte width within the unsigned range.
  Every accepted byte string re-encodes identically. The executable contracts
  cover `uint8` through `uint128`, exact-length byte arrays (including the
  `uint256` representation), and the two canonical boolean encodings.
- The shared helpers check four-byte offsets, field slices, element counts and
  bitlist lengths. The decoder's `framed` check accepts exactly the end offsets
  that partition the payload, including empty fields. For nested mixed layouts
  with resolved counts and serialized leaves, AnTT proves round-trip and
  canonical re-encoding. `exact_layout` proves that the recursive header and
  offset checks accept exactly the encodings of well-formed layouts.
- The executable bit packer and unpacker follow the low-bit-first model.
  AnTT proves round-trip, recovery of the bitlist length from the delimiter,
  and canonical re-encoding for valid final bytes, including byte boundaries.
- For every pair of 32-byte nodes, scalar `pair` computes the local FIPS 180-4
  model, including big-endian conversion, schedule expansion, 64 rounds per
  block, feed-forward and the padding block for a 512-bit message. The
  [eight-lane implementation](../src/sha256.rt) proves the same result for each
  lane of `pairs` with `padding()`, from input bytes through `extract`.
- The [hash planner](../src/packed/hash.rt) lists a tree's nodes as rows, and the
  pairs to hash as jobs. It batches the jobs so that independent work fills the
  lanes beside the longest chain. That order is only a hint: `finish` hashes a
  job once its children's rows are final, and falls back to the plan's own
  order. `partial_step` and `runs_agree` prove that any such order gives the
  same rows, so a scheduling mistake can cost time but never change a root.
- Starting with a sound plan and valid input references, adding leaves, pairs,
  length mix-ins and cached zero roots preserves earlier results. `reduce`
  computes the reference root for any sequence of represented subtrees.
  `bytes` matches reduction of the specification's padded chunks, including
  the shortcut for repeated chunks with a partially filled final subtree.
- For a power-of-two field count, `refresh` returns the same root as a full
  reduction given correct field references, change flags and prior cache.
  The proof covers the first row with no prior cache and later rows where
  either, both or neither child changed. `row_spans` computes contiguous,
  in-bounds ranges for valid fixed rows. `row_field` marks a field unchanged
  exactly when a previous row exists and the complete byte slices agree.
- `rows` establishes those cache conditions for every field and row. `visit`
  connects cached rows, ordinary children and direct byte paths to the same
  tree model. For every successful `unpack`, `Packed::hash_tree_root` proves
  that the recursive decoder accepts the original bytes, the decoded value
  re-encodes identically, and the packed root equals `build_tree`'s root for
  that value. This also covers empty lists whose item type is never visited.
  A record of up to 1 MiB keeps the plan of its schema that `unpack` made, and
  `walk` follows it to the same root in less time.
- `Schema::tree` puts all of a value's nodes in [one table](../src/flat.rt), a row for each with its hash and where its
  children are, and hashes the table sixteen pairs at a time. `Steps` in [specs/Flat.antt](../specs/Flat.antt) says what
  each step adds: every node that was there keeps its tree, and the new one has the tree that it should. A node that
  comes again in the next item, or in the other half of a list, shares the row. The place to look for it is a guess,
  which the code checks. `roomy` in [specs/Room.antt](../specs/Room.antt) proves that a value which fits its type and is
  short enough encodes, so `tree` need not write the encoding to know.
- The [tree contracts](../src/merkle.rt) show that `tree` and `hash_tree_root`
  accept exactly what `encode` accepts and match `build_tree`. This covers
  basic packing, composite children, selector and length mixing, zero padding,
  progressive reduction and placement of inactive fields. `prove`
  succeeds exactly for reachable non-root indices. Its leaf matches the tree
  lookup and its sibling fold reaches the root. `Proof::from_bytes` preserves
  node order and accepts exactly 32-byte nodes. `verify` checks the fold,
  requiring a non-root starting index and a final index of 1.
- `prove_many` succeeds exactly when `Feasible` holds: indices must be reachable
  non-root nodes and reduce to one root without duplicate or parent collisions.
  The returned leaves match the requested order, and `Witness` implies the
  verifier's `Collect` condition for the tree root. `MultiProof::verify` checks
  leaf counts, the descending sibling fold and exact consumption of helpers.
- [Overlapping multiproofs](../src/overlap.rt): `prove_overlapping` and
  `verify_overlapping` also take the root, an index twice, and an index above
  another. A claim that the other claims already determine must equal what they
  hash to. `prove_overlapping` fails only for an empty request or an index
  without a node, and its proofs satisfy the verifier. `overlapping_sound` binds
  the leaves as `multiproof_sound` does, and `collect_same_of` shows that
  whatever `verify` accepts is accepted here
  ([specs/Overlap.antt](../specs/Overlap.antt)). EthLib refuses such requests,
  so nothing relates these two functions to it.
- `collect_paths` extracts a branch for every accepted multiproof leaf.
  `branch_sound` and `multiproof_sound` bind the leaves to genuine tree
  positions or constructively extract an explicit 64-byte SHA-256 `Collision`
  (`collision_distinct_64`), with no collision-resistance assumption.
  `shape_required` shows why a root alone cannot establish the tree shape.
  Both public verifiers reject index 1, following the stricter v0.2.0 fixtures.
- `root_binding` proves that two admissible values of one well-formed schema
  with equal `hash_tree_root` are equal or yield an explicit 64-byte SHA-256
  `Collision` (every wire length in `write_value` is below 2^32, so all mixed
  counts fit in the 64-bit length mix-in). `progressive_layout_binding` proves
  that two valid progressive containers with equal roots have equal active-field
  masks or yield a `Collision`.
- [`Schema::generalized_index`](../src/paths.rt) turns a schema path (field,
  element, length, active fields, selector or union payload) into its
  generalized index. Its contract: the index is the model's
  `get_generalized_index`; `Error::Type` means that the schema has no such
  part, and `Error::Overflow` that the index needs more than 64 bits.
  `Schema::named_index` does the same for paths that name fields, with the
  names of `views::Names`.
- AnTT's `get_generalized_index` maps schema paths to mathematical indices.
  `schema_multiproof_sound` connects the resulting directions to tree lookup.
  Callers still need to establish actual list membership and the active union
  selector. An index can identify a packed chunk or a padding position.
  `deep_list_present` exhibits a valid position at 2^64, which
  `generalized_index` refuses as an overflow. A `u64` proof has at most 63 siblings.
- The [Deneb constructors](../src/deneb.rt) produce the signed block and state
  schemas for both presets in [consensus-specs v1.7.0](https://github.com/ethereum/consensus-specs/tree/v1.7.0).
  [The extractor](../tools/deneb.py) reads ordered container fields and preset
  bounds from that checkout. Its alias translations are trusted. Use a 64-bit
  target for the validator registry limit. The benchmark's
  `block-minimal` fixture comes from an older minimal preset, which held 32
  blob commitments a block instead of 4096. The benchmark builds that schema
  at run time from constants ([src/expr.rt](../src/expr.rt)), and runs only the
  packed path on it: the native structs hold v1.7.0's bound.
- The [generalized-index API](../src/gindex.rt) computes depth, sibling, parent,
  child, concatenation, path, branch and multiproof helper indices over `u64`.
  `refine/Gindex.antt` proves each model function equal to EthLib's
  `Merkle/Gindex.lean` function at every input, including
  `getHelperIndices`. The executable returns `Err(Overflow)` exactly when the
  result is at least 2^64, and `Err(Length)` where EthLib refuses the request
  (index 0, the root, or an empty, repeated or nested multiproof request).
- [Typed access](../src/typed.rt): `Rooted` keeps a decoded container or composite
  vector/list with its tree. Getters follow paths of field indices. `set`
  replaces one field and rehashes only that path, and `updated_root` proves
  the cached root equals `build_tree`'s root for the updated value.
- [Streaming](../src/stream.rt): `Encoder` writes the encoding to a sink in any
  chunk sizes, and `Decoder` accepts chunks until `finish`. `encode_chunks`
  and `decode_chunks` prove the result equals `write_value` and `read_value`
  on the whole buffer, for every chunking. This is chunked I/O, not
  constant memory: the decoder buffers the whole input and decodes it in
  `finish`.
- [Decoding a stream](../src/streaming.rt): `StreamDecoder` keeps values instead of
  bytes, and `finish` returns what `decode` returns for every byte fed. Once a list
  or vector holds more items than its limit, a complete part is no valid value or an
  offset can't be right, no more bytes can make the frame valid (`Refused` in
  [specs/Streaming.antt](../specs/Streaming.antt)). The decoder looks for that every
  16 KiB, and right after the most bytes that a list or vector of fixed-size items can
  have. Then it drops what it holds and only counts, and `finish` refuses. That it does so only when `decode`
  refuses is proved; that it finds each such frame early is tested. It misses three
  kinds until later: a bad fixed-size field, such as a `bool` of 2, in a container that also
  has variable-size ones, and a union's unknown selector, both until `finish`, and a list's
  bad offset until the stream gets to it. `ValueDecoder` takes the schema at each call, so it goes on
  storing: a caller with one schema can ask its `refused`.
- [Native structs through a stream](../src/structs/flow.rt): `ssz_write_to` writes a struct to any `Sink` and
  `ssz_read_from` reads one from any `Source`, for every container with variable-size parts, with a `_with`
  form over a `Preset`. The sink gets exactly the bytes of `ssz_encode`, or none if the value has no
  encoding. A read takes the next `len` bytes of the source and gives what `ssz_decode` gives of them,
  or refuses where that refuses or the source ends early. After a refusal nothing is promised of where the source stands. Both hold for any sink
  and source that keep the contract of their trait. Neither has the whole encoding in memory: they buffer
  64 KiB, or a fixed part, one item, a byte list or a bit list if that is longer. That bound is tested, not proved. The
  packaged crate's `io::ToWriter` and `io::FromReader` put these traits on `std::io`; they are tested, not proved.
  Cached states and structs with our derive macros don't stream.
- [Packed records through a stream](../src/packed.rt): `record.write_to(&mut sink)` sends exactly the record's bytes, in
  pieces of up to 64 KiB, or one field's bytes if they are more. `schema.unpack_from(&mut source, len)`, and the same on a
  prepared schema, takes the next `len` bytes and gives the record that `unpack` gives of them. It refuses, for a schema
  that `unpack` reads, only where `read_value` refuses or the source ends early. The record keeps the bytes that it took,
  so they are in memory once. These are the faster streams for a schema known only at run time.
- Progressive types (EIP-7916, EIP-7495): progressive lists, bit lists and
  byte lists, and progressive containers. An unbounded progressive type is a
  limit of `usize::MAX`; `unbounded_list`, `unbounded_bit_list` and
  `unbounded_byte_list` prove such a limit admits, writes, roots and reads
  exactly as an unbounded one would. The packed path accepts progressive
  types, and `Packed::hash_tree_root` equals `build_tree`'s root for them too.
  Their trees follow the current EIP-7916: each binary subtree is the left
  child and the rest of the spine the right. consensus-specs v1.6.1's
  simple-serialize.md still has the two in the other order.
- Legacy unions hold data at distinct selectors up to 127, or `None` at
  selector 0 with at least one option after it. Only the first option may have
  selector 0. The specification numbers options from 0 without gaps; explicit
  selectors with gaps are our extension. `None` encodes as the selector byte
  alone and roots as `mix_in_selector(zero_chunk, 0)` (`union_none_wire_root`).
  `None` stands nowhere else: a list, vector or container that holds it is
  refused as `Error::Schema`. A bare `Schema::None` is that option's own type,
  and encodes as no bytes. EthLib has no legacy unions, so these stay proved
  against the local model only.
- Compatible unions (EIP-8016) are `Schema::CompatibleUnion`: selectors 1 to
  127, distinct, no `None` option, options pairwise compatible under the
  spec's rules for types and layout slots (`Valid`; the rules for field names
  are the caller's to check), wire = selector byte then the option's bytes,
  root = `mix_in_selector(option root, selector)`. The codec, tree and default
  contracts cover them, and the ssz-specs v0.2.0 fixtures pass. They are in
  `Shared` and map to EthLib's `compatible_union` (`compat_desc_chain`), so
  every refinement theorem above covers them: the encoder
  (`step_compatible_union`), decoder (`verdict_compatible_union`), roots
  (`roots_all`), per-node roots and proofs (`nodes_all`), defaults, JSON and
  the headline binding. `compatible_refines` shows our compatibility rule
  implies EthLib's `isCompatible` on valid schemas, given one name per field
  slot (`Slotted`, which the canonical naming meets); progressive-container
  fields are named by slot, as EIP-8016 compares them. `compatible_back` is
  the converse, so on valid schemas the two rules give one answer
  (`compatible_exact`; `compatible_exact_covered` with progressive byte
  lists). Validity matters: `converse_fails` shows a `Shared`
  union of a bool and a uint16, which is not `Valid`, that EthLib finds
  compatible with itself and our rule does not. Compatibility isn't
  transitive: `compatible_not_transitive` has EthLib's three containers. Our
  rule is symmetric on every schema (`compatible_symmetric`) and reflexive on
  every valid one (`compatible_reflexive`, both in
  [specs/CompatLaws.antt](../specs/CompatLaws.antt)). A legacy union is
  compatible only with itself, option for option. Compatible unions have no
  default.
- `Schema::compatible_by_name` compares two types with their field names, which
  `compatible` can't see. Its answer is that of EthLib's `isCompatible` at the
  two descriptions (`compatible_named_exact`,
  [refine/NamedCompat.antt](../refine/NamedCompat.antt)): two containers are
  compatible only if their fields have the same names, and two progressive
  containers only if each slot they share has one name and no name is at two
  slots. The names must meet what EthLib asks of them. The names in EthLib's
  own descriptions of the 52 beacon types do
  ([refine/Shipped.antt](../refine/Shipped.antt)). Validation of a compatible
  union's options still ignores names.
- [The forks' constructors](../src/forks.rt) produce, from phase0 to Gloas and
  for both presets, every container of
  [consensus-specs v1.7.0](https://github.com/ethereum/consensus-specs/tree/v1.7.0)
  that has `ssz_static` fixtures: blocks and states, what validators sign, what
  the network carries (sidecars, columns, aggregates), and the light client's
  types. They also produce the blinded blocks and the builder API's types of
  [builder-specs](https://github.com/ethereum/builder-specs) at 441cb56.
  Of the 152 containers of phase0, Altair, Bellatrix and Capella, 41 differ from
  Deneb's; the others are Deneb's own, under their fork's name. The builder
  types are Deneb's to Gloas's only.
  [The extractor](../tools/forks.py) reads both; its translation is trusted. A
  progressive list without a limit takes `usize::MAX`.
  `tools/check-forks.sh` runs 49,708 fixtures over both presets, byte for byte
  and with their expected roots: 387 containers, and 19 bare lists that Gloas
  adds. They go through the native structs, the borrowed views, and the packed
  and recursive paths. 86 of them, lists one item past their limit, must be
  refused. No fixture holds a builder type. A blinded block has the full
  block's root, so the script blinds every block fixture from Deneb to Fulu and
  expects the official root. The generic codec is the only reference for the
  other builder types. `*_messages_covered` and `*_blocks_covered`
  ([refine/Messages.antt](../refine/Messages.antt)) prove that each of these
  schemas is valid and in the domain of the theorems about EthLib.
- Native structs at any preset. [`Preset`](../src/preset.rt) holds the 38 numbers of
  consensus-specs v1.7.0 that a beacon container's limits and lengths depend on, and every
  struct whose schema a preset changes has `ssz_decode_with`, `ssz_encode_with`,
  `ssz_append_with` and `hash_tree_root_with`, the states from Deneb on also
  `hash_tree_root_threads_with`. Each contract is that of the method with `minimal`, at the
  schema `X_with preset` of [specs/Presets.antt](../specs/Presets.antt). `X_is` proves that
  at mainnet's and the minimal preset's numbers this is the schema `X minimal`, and the
  code of both kinds of method is one, proved once. `Preset::load` and `Preset::from_constants` give
  the numbers that the proved loader read for each name (`Named`). They refuse, and prove that
  they refuse nothing else: a file without a name, a line that doesn't load, a bound past
  `usize`, a vector without an item, a vector of 2^22 items or more (`Good`), so that every
  fixed part stays short of 2^32 bytes, and another value for the three names that size a Rust
  array (`Pinned`): `BYTES_PER_LOGS_BLOOM`, `FIELD_ELEMENTS_PER_BLOB` and
  `FIELD_ELEMENTS_PER_CELL`. `*_covered_with`
  ([refine/Presets.antt](../refine/Presets.antt)) puts each type at each such preset in the
  domain of the theorems about EthLib. `tools/check-presets.sh` compares the structs with the
  run-time schemas of the same file. Borrowed views and cached states still take `minimal`.
- [Cached lists](../src/cached.rt): `List`, `Vector` and `ProgressiveList` keep
  their trees' hashes and share them with their clones, so a root after a
  change hashes only what changed. Their contracts are a plain list's, and
  `hash_tree_root` also promises that the value is unchanged. No node can hold
  a hash that isn't its own: that is a type invariant. `cached::fulu` and the
  other forks from Deneb on have a `BeaconState` made of them. The lists take any type that
  implements `Item`. [docs/cached-lists.md](cached-lists.md) says what
  that asks of it.
- Roots on several threads. A large state's root can use several cores, with the
  same contract: `state.hash_tree_root_threads(false, 8)?`.
  `BeaconState::hash_tree_root_threads(minimal, threads)`
  of the native structs, from Deneb to Gloas, has `hash_tree_root`'s contract
  word for word. It returns the root of `build_tree` for that value, and refuses
  exactly the values that don't write. The contract holds for every thread
  count and every schedule. `threads` counts the calling thread, 256 is the most
  that it uses, and with 0 or 1 it calls `hash_tree_root`. In a proved build the
  pool also starts two spare threads, which sleep while the others work. If the system
  refuses a thread, the others do its work, down to the calling thread alone.
  [src/cached/threads.rt](../src/cached/threads.rt) cuts the validators,
  balances, inactivity scores, participation flags and randao mixes into runs of
  4,096 chunks or records. `crown_tree` and `spined_step`
  ([specs/Threads.antt](../specs/Threads.antt)) prove that the runs' roots make
  the list's root. The threads are those of `Pool`, from Rattle's own compiler
  (`compiler/pool`), whose `map` Rattle proves to have a sequential loop's
  contract. **It is proved never to panic, but not to end.** `hash_tree_root` is
  proved to do both. Rattle's scoped threads promise no end, so a
  `#[total]` function can't call this one. The fallback when the system refuses a
  thread is tested, not proved: a contract says what a call returns, whatever
  threads there were. [docs/evidence/threads](evidence/threads/README.md) has that test and the timings.
- [Defaults](../src/defaults.rt): `default_value` returns the schema's default
  value, whose encoding is `zero_encoding`, and errs exactly when the schema
  has none. A legacy union defaults to its first option's default. `is_zero`
  holds exactly when a value is that default.
  `Schema::fits` says whether a value is one of the type: integers of the
  type's width, arrays and lists within their bounds, a value for each field, a
  selector that the union has. [refine/Fits.antt](../refine/Fits.antt) shows
  that it answers what EthLib's `Value.fits` answers (`fits_exact_covered`), so
  it accepts what EthLib's `Fits` admits (`fits_iff_covered`), and that every
  default passes (`default_passes_covered`).
  `default_refines` proves the default equals EthLib's `Desc.default` of the
  embedded schema on every valid schema of the `Shared` domain, and
  `default_fits` that it fits that type (EthLib's `default_fits`). Fitting is
  shape only; `default_value` also checks that the default encodes
  (`IsDefault` includes `write_value`'s acceptance), and errs where it
  overflows the offset space. Compatible unions have no
  default on either side: where one is reached, `default_value` errs and
  EthLib's `Desc.default` refuses with `no_default` (`default_none_refines`).
- [JSON](../src/json.rt): `to_json` and `from_json` follow the SSZ specification's
  mapping, except that a `Json` object here carries no field names, since a
  `Schema` has none: its members are in field order. And `read_write` proves a written document reads back. A union of
  either kind is `{"selector": string, "data": …}`. A legacy union's `None`
  option is refused in both directions, because the specification does not say
  what its data is.
  `from_named_json` reads a document whose objects name their members, in any
  order, with the names of `views::Names`. It refuses an object that lacks a
  declared field (`missing_refused`, `inner_refused`), or that has a member
  no field names (`undeclared_refused`). Parsing JSON text is the caller's.
- [Extended types](../src/ext.rt), opt-in as in dynamic-ssz's
  `WithExtendedTypes`: `ExtSchema` adds `int8` to `int64`, `float32`,
  `float64`, big integers and optional values beside `Schema`, which is
  unchanged. Each maps onto a standard schema
  ([specs/Ext.antt](../specs/Ext.antt)): a signed integer is the unsigned one
  of its width holding its two's complement, a float the unsigned one holding
  its IEEE 754 bits (NaN payloads included), a big integer a byte list of its
  sign byte and minimal big-endian magnitude, an optional `Union[None, T]`.
  `encode`, `decode` and `hash_tree_root` are `Schema`'s after the mapping;
  a big integer's root is dynamic-ssz's (its payload's length, then the
  payload, as a byte vector). A value that encodes has a root unless a
  big integer's payload reaches 2^32 bytes (`rootable`) or the schema with 32
  bytes for each big integer is too large, as `Vector(BigInt(8), 2^27)` is. `ext_round_trip` and `ext_canonical` carry the
  standard round trip and canonicality through the mapping. These types are
  not SSZ, so EthLib says nothing of them; the tests check bytes and roots
  against dynamic-ssz.
- [Sizes by dynamic-ssz's tags](../src/tags.rt): `tags::Tagged` is a schema of any
  type whose sizes are a number, an expression over named constants, or both,
  where the number stands in when a constant is missing or the result is 0.
  An expression is an exact fraction, rounded up once at the end, with `%` and
  `NAME:8` defaults ([specs/Tags.antt](../specs/Tags.antt)). That differs from
  [src/expr.rt](../src/expr.rt), which rounds each division down, as
  consensus-specs presets do: `7/2*2` is 7 here and 6 there. A numerator or
  denominator from 2^128 up is refused, where dynamic-ssz goes on.
  Two rarer differences: a carriage return counts as a blank here, and
  dynamic-ssz first looks up the whole text as one constant's name, so a
  constant called `A*2` would win over the product.
  `ceiling_reaches` and `ceiling_least` say what rounding up means. The rest
  of the contract is our transcription of dynamic-ssz's rules, tested against it.
- Views of progressive types: `views::reencode_view` and `project_view` take a
  value over by field name to a schema with progressive containers and lists.
  A progressive value holds the same parts as a plain one, so `plain` takes the
  progressive layouts off for the projection only.
- [Types that contain themselves](../src/recursive.rt): `recursive::Recursive` is
  a schema with `This` where the type itself stands, and `encode`, `decode` and
  `hash_tree_root` take the depth that the caller allows. They go level by level
  through `Schema`'s functions, with the values inside a level as their bytes
  or their roots ([specs/Recursive.antt](../specs/Recursive.antt)).
  `rec_round_trip` proves that what is written reads back, at every depth, and
  `deeper` that a higher limit never changes the bytes. No theorem relates a
  `Recursive` to a single `Schema`, as an endless type has none, and that each
  accepted encoding is the only one for its value is tested, not proved. These
  types are not SSZ.
- [Chunks of another size](../src/chunked.rt): `Schema::hash_tree_root_chunked`
  merkleizes with a caller's hash over chunks of 32 to 65,536 bytes, such as
  Keccak with 40-byte digests. `tree_is` and `root_is`
  ([specs/Chunked.antt](../specs/Chunked.antt)) prove that over 32-byte chunks
  it is SSZ's own tree, and `hash_tree_root_with`'s root under any hash. Other
  sizes are not SSZ. There are no proofs over such trees yet, only roots.
- Storage bounds ([specs/Alloc.antt](../specs/Alloc.antt)) bound what `decode`,
  `unpack`, `tree` and `hash_tree_root` return. `decode_storage`: fewer than
  `3 + 3 × (schema_size + 1) × n` value constructors. `unpack_storage`: fixed
  bytes, child slots and child wire lengths total at most n. `tree_storage`:
  fewer than `(650 + 2 × height) × (3 + 3 × (schema_size + 1) × n) + 4n`
  materialized nodes, where `height` is the schema's padded depth (at most 65
  for `u64` limits). `hash_storage`: the root is exactly 32 bytes. Rattle does not model allocator capacity,
  temporaries or the heap, so these are bounds on returned storage, not on
  heap bytes or peak memory.

### Against EthLib's spec

[EthLib](https://github.com/ethereum/EthLib/tree/91199f423de1e2ebb9704e51bc6d4ee575b17f89)'s
SSZ spec and its deterministic proofs, translated into AnTT by Rattle's Lean
translator (with [these patches](../tools/translator-patches/) for nested
inductives, including Lean's `Json`), are mounted as `ml`. [refine/](../refine/) states theorems over our
model and EthLib's definitions together. It adds exactly three axioms,
those of the translation: `Prim.Axiom.lem`, `Prim.Axiom.ac` and
`ml.Base.Choice.eps`. You also trust:

- Rattle's own base: its checker, its front end, its models of x86 and Linux,
  and its build. Its `docs/THREAT_MODEL.md` lists them, with the known holes.
- The checker's native arithmetic (`"native-extensions": ["nat"]` in
  tools/check-spec.sh), which answers for large numbers.
- The Lean translator's reading of EthLib, with our patches. The checker
  proves that the translated theorems hold. Nothing proves that they mean
  what the Lean ones mean.
- For the Cargo crate, `rustc`, LLVM and everything in tools/crate, as
  [rustc-crate.md](rustc-crate.md) says.

In detail:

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
  `fulu_described` and `gloas_described` ([refine/Beacon.antt](../refine/Beacon.antt))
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
  ([refine/Described.antt](../refine/Described.antt)) proves that EthLib's
  `serialize`, `deserialize` and `hashTreeRoot` read no field name, and that
  a limit no value reaches changes nothing. So
  [refine/Shipped.antt](../refine/Shipped.antt) states, at EthLib's own
  descriptions such as `E.deneb_mainnet_state`, what we write, read, refuse
  and root, for every block, signed block and state from phase0 to Gloas and
  Gloas's payload envelopes, at both presets: 52 types. The descriptions of the
  forks before Deneb are constants in [refine/Beacon.antt](../refine/Beacon.antt). The theorems below on
  per-node roots, `buildProof`, `buildMultiproof`, JSON, defaults and
  summaries still name fields by our rule, not by EthLib's names. For paths,
  the same module states at each of the 52 descriptions that every path we
  index has EthLib's index, by EthLib's field names (`Indexes`).
- `to_le_list`: EthLib's little-endian bytes are ours at every width.
- `Schema::value_root` roots a value without serializing it, so it takes values
  too long for the 4 GiB that offsets reach. `value_roots`
  ([refine/Fits.antt](../refine/Fits.antt)) shows that EthLib's
  `hashTreeRoot` gives each value that fits its type that root.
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
  `getGeneralizedIndex` gives the same path the same index;
  `path_gindex_described` says so at any description of the type, by the names
  in it. It covers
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
  every union option hangs at node 2. [refine/Addresses.antt](../refine/Addresses.antt)
  derives it from compatibility: in two progressive containers that EthLib
  finds compatible, the fields of one name have one generalized index
  (`compatible_field_address`), and any two options of a valid union are
  compatible and share their node (`union_options_share`).
- Summaries: `list_summary` and `container_summary` (EthLib's
  `hash_tree_root-list_summary` and `-container_roots`) show EthLib's root
  of the summary value is our root of the full value, as do
  `vector_summary`, `progressive_list_summary`,
  `progressive_container_summary` and `field_summary` (one field replaced by
  its root), each with an instance at a shipped type. `union_summary` does the
  same for a compatible union's payload. `container_congruence`,
  `progressive_container_congruence` and `union_congruence`
  ([specs/Summaries.antt](../specs/Summaries.antt)) let any value with the
  same root stand in, as EthLib's `hashTreeRoot_container_congr` and
  `hashTreeRoot_union_congr` do.
- JSON: `Schema::to_json` in [src/json.rt](../src/json.rt) produces the model's
  document; `maps` ties that document to EthLib's `jsonOf`, and
  `round_trip` reads it back with EthLib's `valueOf`, for types EthLib's
  `Desc.wellFormed` accepts. `Schema::from_json`
  accepts exactly the model reader's documents; `read_sound` shows each is
  what `to_json` writes for the value read, `read_write` that every written
  document reads back, and `reads` that EthLib's `valueOf` reads each
  accepted document as our value, again for well-formed types. The reader is stricter than EthLib: it
  refuses uppercase hex.
- Participation flags in JSON: the shipped states of Altair to Fulu have their two
  epoch participation fields as byte lists, so `to_json` writes them as hex, where
  consensus-specs and the beacon API have a list of decimal strings. The default
  follows EthLib: its `BeaconState` has byte lists there, and the theorems of
  [refine/Shipped.antt](../refine/Shipped.antt) say that our schemas are
  EthLib's own types. For the specification's JSON, take the state's schema through
  `forks::participation_as_numbers`, and decode and call `to_json` or `from_json`
  with the result. `views::reencode_view` then also carries the two fields to Gloas.
  [refine/Flags.antt](../refine/Flags.antt) proves that the bytes and the root
  stay the same (`participation_writes`, `participation_tree`), that both schemas
  read the same inputs (`participation_reads`), and that a field's document is the
  list of its numbers (`flags_document`).

Excluded from the translation, by name: EthLib's random-oracle proofs and
its typed layer. The collision-extraction theorems above return an explicit
SHA-256 collision instead; they do not carry EthLib's random-oracle
probability bounds. Its JSON codec is translated.
[docs/ethlib-coverage.csv](ethlib-coverage.csv) maps each of EthLib's
proven-property groups to the theorems here that cover it.

These proofs establish functional correctness against the local model.
They do not verify its transcription from Ethereum's specifications, the
compiler or cryptographic security. [Rattle's totality checks](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md#L21-L27)
allow resource exhaustion and do not bound physical memory or stack use.

Two cases to know about, measured with `rustc` on x86-64. A schema nested
tens of thousands deep overflows an 8 MiB stack in `decode` (near 45,000
levels; near 2,700 on 512 KiB), so don't build schemas from untrusted
input without a depth limit. A size expression with 2,000 open
parentheses, the most `eval` accepts, needs about 0.7 MB of stack, so
don't load configuration on a thread with less.
A reader measured more: `hash_tree_root` overflows 512 KiB near 770 levels,
`decode` overflows 2 MiB on a flat container of about 45,000 fields, and
`tags::read_size` needs about 1.3 MB for its 2,000 parentheses. Depth costs `unpack`,
and so `Schema::hash_tree_root`, little time: 200 nested one-item vectors take 0.2 ms.

`decoded_size_not_wire_only` proves why a decoded-size bound must account for
the schema: arbitrarily many nested singleton containers still encode one
boolean in one byte. For every successful `decode`, `decoded_node_bound`
bounds the number of value constructors and sequence cells by
`2 + 3 × (schema_size + 1) × input_bytes`. This counts each byte or bit
buffer as one value. It does not measure buffer contents, temporary storage,
allocator capacity or peak heap bytes.

Which functions promise the kind of an error: `Schema::encode`,
`Schema::decode`, `Packed`'s `unpack`, a borrowed view's `check` and the
generalized-index functions. The native structs, cached states,
streaming decoders, JSON, extended types and defaults promise only that they
refuse exactly what the model refuses.

## Independent checks

AnTT checks literal bytes and roots for a high-bit uint64, a one-bit bitlist,
a tagged uint64, a progressive container and a container with equal offsets.
It also checks the SHA-256 digest of 64 zero bytes by reduction.

Extract Ethereum’s [SSZ v0.2.0 reference vectors](https://github.com/ethereum/ssz-specs/releases/tag/v0.2.0)
and run `tools/check-host.sh /path/to/fixtures/ssz` with Python 3.11+ and
nightly Rust (`nightly-2026-08-15`, for `portable_simd`).
It checks the 384 serialization cases, 37 single proofs and 10 multiproofs.
The host check uses `rustc` on the Rust-dialect code without the Rattle annotations.
It tests behavior only. It does not check the contracts or run the Rattle compiler.

The `uint64` cases include 0-, 7- and 9-byte invalid inputs.
The vector for `1` expects `0x0100000000000000`, catching a pair of big-endian
functions that would still round-trip.

For a mixed-byte example, the archived [Ethereum consensus vectors](https://github.com/ethereum/consensus-spec-tests/tree/bc5c1a7fb2a8871aaffd4b16ee4dd9c72bb81908/tests/general/phase0/ssz_generic/uints/valid/uint_64_random_0)
pair `14354624986284130233` with `0xb97f69f75edf35c7` after Snappy decompression.

## Rattle build

Use [Rattle revision 3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
and follow the [bootstrap guide](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
(4–6 hours on 12 cores with 32 GiB RAM). With Bazelisk installed as `bazel`,
run the local Rattle tests from this repository:

```sh
tools/gen-ethlib.sh "$HOME/rattle" /tmp/ethlib   # about 10 minutes; needs elan
tools/check-spec.sh "$HOME/rattle/rattle" /tmp/ethlib/tree
bazel test --override_module=rattle="$HOME/rattle/rattle" //:ssz_test //bench:deneb
```

A Rattle crate that depends on this one needs `logic = "@rattle//compiler:front_logic"`
in its rule, as [bench/BUILD.bazel](../bench/BUILD.bazel) has. That is the logic that the
thread pool is proved in, and a crate shares it with those above it.

## Known costs

No proof covers time or memory. A fuzz target gives every public function a budget for both, relative to its input, and
these went over it on 27 December 2026. None gives a wrong result. Decoding, encoding and hashing the native structs of
blocks and states stayed within budget.

Bytes or values from a stranger can cause these under an ordinary schema:

- `StreamDecoder` stores what follows a bad fixed-size field, such as a `bool` of 2, in a container that also has
  variable-size fields. 4 MB of small numbers after it peak at about 300 MB, and `finish` refuses. The same bytes after a
  good field peak at as much, so a limit on the length of a stream bounds both.
- `StreamDecoder` finds a list's bad offset only when it gets there: 54 MB for 2 MB of byte lists whose last offset is bad,
  against 13 MB in `decode`.
- `tree` and `Rooted` keep the root of every node. A list of many tiny lists takes about 1.4 KB an item there, 48 bytes for
  each level of an item's limit, and 200 bytes more while it hashes. `value_root`, `hash_tree_root_with` and `hash_tree_root_chunked` take less than 100 bytes an item.

These need an unusual schema, or thousands of names:

- Compatible unions or one-item vectors, nested many levels deep, in `unpack`, `hash_tree_root`, `tree`, `Rooted`, and
  `ValueDecoder` for a caller who asks `refused` very often. Vectors 70 deep around 1 MB also in the roots under
  another hash, which encode the value first.
- `ValueEncoder` on lists or vectors nested many levels deep: 3 to 9 ms for 400 bytes at 100 levels.
- Progressive containers with 256 places, in `tree`, `Rooted`, `hash_tree_root_chunked` and packed records.
- `ExtSchema::hash_tree_root` of big integers and `Recursive::hash_tree_root` of empty lists allocate about 21 KB an item in
  all, though they don't hold it.
- `project_view` and `project_strict` build the default of a missing field before they refuse.
- `from_named_json`, `project_view`, `reencode_view`, `eval`, `read_size` and `config_value` take quadratic time in the
  number of fields or names.

Limit the length of the input, and don't take schemas, presets or field names from strangers.

## Platforms

A proved binary runs on x86-64 Linux only, which is Rattle's one target. The
default build needs x86-64-v3 (Haswell or Zen and later). Add
`--define=processor=avx512` for the 16-lane SHA-256 kernel, on a processor with
AVX-512 VBMI2, VNNI and VPOPCNTDQ.

The source isn't tied to x86. Each machine-code kernel has a body in plain
Rattle, proved against the same contract, and the contracts hold for 32-bit and
64-bit `usize`. The generated beacon limits need a 64-bit one, so the crate
builds for 64-bit targets only. With its annotations stripped, the crate builds with `rustc`
elsewhere, and passes the same tests on ARM64 and RISC-V 64 under qemu:

```sh
tools/check-host.sh /path/to/fixtures/ssz aarch64   # or riscv64
```

There, `rustc` and LLVM are trusted in place of Rattle's verified compiler.

## What a change may not touch

`tools/theorems.py BASE CANDIDATE` compares two trees' public contracts, models,
`refine/` theorems and every definition that those rest on, word for word and with
the module that each name in them comes from, and
also trait contracts, ghost members, type invariants, the check scripts and the
theorems this file names. The proof checkers show that a tree proves what it
states. This shows that it still states the same. It can't say whether a
change that it lists is a good one: a reviewer reads those.

## Compare the four Deneb fixtures

Use the [SSZ benchmark suite](https://github.com/pk910/ssz-benchmark/tree/fbd020269a39962ce196a31262a2f8ab1efeac23)
with `jq` and `taskset`. The standalone Rattle executable checks every byte and
the metadata root before timing. Signed blocks commit to the message only.
Each sample runs for at least one second, then checks the final result.

```sh
git clone https://github.com/pk910/ssz-benchmark "$HOME/ssz-benchmark"
git -C "$HOME/ssz-benchmark" checkout fbd020269a39962ce196a31262a2f8ab1efeac23
suite="$HOME/ssz-benchmark"
GOTOOLCHAIN=go1.25.0 CGO_ENABLED=1 BENCH_CPUS=1 BENCH_COUNT=10 "$suite/scripts/run-benchmarks.sh"
CPU=1 COUNT=10 tools/bench.sh "$suite/res" > "$suite/rattle.txt"
python3 tools/bench-results.py "$suite" "$suite/rattle.txt" > "$suite/comparison.csv"
```

The [Orb 1 baseline](../bench/orb1.csv) records ten samples per supported case,
sorted by mean ns/op within each case (lower is better). The reference orb
has 16 logical CPUs, 32 GiB RAM and an Intel Xeon at 2.60 GHz with SHA-NI and
AVX2. All eight entries ran sequentially on logical CPU 1. Use the same orb
for comparisons. If the machine changes, rerun the entire suite before
comparing. The script above writes a new comparison outside this repository.

The seven Go entries use the suite's pinned stable dependencies. Only FastSSZ
v2 and both DynamicSSZ modes include minimal fixtures. Reader and writer
operations have separate rows and no Rattle equivalent. Missing rows mean
unsupported cases, never zero time.

Compare mean ns/op on the same core, as the suite does. Unmarshal produces a packed record,
not an expanded `Value` or Go struct. Marshal allocates a fresh output. Hashing
starts from the decoded record and recomputes the root on every call. Encoding a
full mainnet state (16.8 MB) right after hashing it takes about twice as long as
encoding it alone, and so does a plain copy of its bytes: the root pushes them out
of the CPU's cache. The
[published charts](https://pk910.github.io/ssz-benchmark/) run Go benchmarks
on separate hardware. Their parser requires `B/op` and `allocs/op`, which the
Rattle runner does not measure. This runner neither uploads nor ranks results there.
