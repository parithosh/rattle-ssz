# Your own types over rattle-ssz

A client keeps its own structs and derives SSZ for them. The traits and attributes are `ethereum_ssz`'s and
`tree_hash`'s, so most code written for those compiles unchanged. One gap is known: `derive(TreeHash)` needs the trait on a field's
own type, where upstream also reaches it through `Deref`. A small `impl TreeHash` on the wrapper gets around it
([issue 6](https://github.com/parithosh/rattle-ssz/issues/6)). The crates build for 64-bit targets only.

```rust
#[derive(Encode, Decode, TreeHash)]
struct Attestation<E: EthSpec> {
    aggregation_bits: BitList<E::MaxValidatorsPerCommittee>,
    data: AttestationData,
    signature: AggregateSignature,
}

let attestation = Attestation::<Mainnet>::from_ssz_bytes(&bytes)?;
let root = attestation.tree_hash_root();
```

`tools/package-crate.sh OUT` writes three crates for stable Rust 1.88 or later: `OUT` is rattle-ssz itself, `OUT/client`
has the traits, and `OUT/derive` the macros. There are two ways to use them.

## Port a client that uses `ethereum_ssz` and `tree_hash`

Put the four packages in [client-swap/shims](../client-swap/shims) in place of upstream's, for the client and all its
dependencies at once. They have upstream's names and hand everything to rattle-ssz-client:

```toml
[patch.crates-io]
ethereum_ssz = { path = "shims/ethereum_ssz" }
ethereum_ssz_derive = { path = "shims/ethereum_ssz_derive" }
tree_hash = { path = "shims/tree_hash" }
tree_hash_derive = { path = "shims/tree_hash_derive" }
ssz_types = { path = "ssz_types" }    # upstream's, with client-swap/ssz_types.patch
```

`ssz_types` works without its patch. With it, a list's items hash together with everything around them.

## Start from nothing

The derived code names the traits as `ssz::…` and `tree_hash::…`. Cargo doesn't allow one package under two names, so
give the crate both in the root of each crate that derives:

```rust
extern crate rattle_ssz_client as ssz;
extern crate rattle_ssz_client as tree_hash;
use rattle_ssz_derive::{Decode, Encode, TreeHash};
```

## Attributes

| On | Attribute | Meaning |
|---|---|---|
| Struct | `ssz(struct_behaviour = "transparent")` | Encoded as its one field that isn't skipped |
| | `tree_hash(struct_behaviour = "progressive_container", active_fields(1, 0, 1))` | EIP-7495's tree |
| Enum | `ssz(enum_behaviour = "transparent")`, `tree_hash(enum_behaviour = "transparent")` | The value in it, for a type with a variant to each fork |
| | `"union"`, `"compatible_union"` with `ssz(selector = "1")` on each variant | A selector and the value |
| | `ssz(enum_behaviour = "tag")` | One byte |
| Field | `ssz(skip_serializing, skip_deserializing)`, `tree_hash(skip_hashing)` | Left out, and taken from `Default` |
| | `ssz(with = "module")` | `module::encode` and `module::decode` do the work |

**Give Gloas's bit lists their limit.** `ssz::ProgressiveBitList` is upstream's type and has none, so it accepts any
length. The consensus specs limit both of Gloas's: `AggregationBits` to 131,072 bits, 8,192 under minimal, and
`CellsBitList` to 4,096. A client must refuse a longer one, so declare the field with ours:

```rust
#[derive(Encode, Decode, TreeHash)]
#[tree_hash(struct_behaviour = "progressive_container", active_fields(1, 1, 1, 1))]
struct Attestation {
    aggregation_bits: ssz::LimitedProgressiveBitList<typenum::U131072>,
    …
}
```

It holds a `BitList<N>` and has its methods. In `ssz_types`, a `ProgressiveVariableList<T>` without its second argument
has no limit either. A port that keeps upstream's types keeps what they accept: Lighthouse v8.3.3 follows
v1.7.0-beta.4, which had no limit on these bit lists, so its decoder accepts any length with and without rattle-ssz.

A type with its own codec implements the traits by hand, as before. `TreeHash` has one method more than upstream's,
`tree_hash_node`, which plans the type's tree as part of the tree around it, so that all of a block's pairs hash in
batches. Its default is right for every type; derived types and lists override it.

Three more methods have right defaults and exist for speed in cached lists. The derives write the first two.

| Method | Worth writing by hand for |
|---|---|
| `TreeHash::tree_hash_schema` | A byte vector: `Some(Schema::ByteVector(48))` for a public key. Without it, records that hold one are hashed one at a time. A wrong schema gives a wrong root |
| `Encode::ssz_put` | Nothing, usually. It writes into a slice, and the default goes through a buffer |
| `Encode::ssz_raw` | A wrapper of a `u8` or `u64`, such as participation flags: a cast of the slice to bytes |

## rattle-ssz's own types as fields

A client can also hold rattle-ssz's proved types. They run rattle-ssz's proved functions, with no copy.

```rust
#[derive(Clone, Encode, Decode, TreeHash)]
struct MyState {
    finalized: rattle_ssz::structs::fulu::Checkpoint,               // the same under both presets
    header: ssz::Mainnet<rattle_ssz::structs::fulu::BeaconBlock>,   // this one isn't, so `Mainnet` or `Minimal` says which
    balances: ssz::cached::List<u64, 1_099_511_627_776>,            // keeps its hashes, and shares them with its clones
}
```

All 307 structs, from phase0 to Gloas, have the traits, and `ssz::cached` has `List`, `Vector` and `ProgressiveList` with the limit in the type.
A list holds a client's own type after one line:

```rust
#[derive(Clone, PartialEq, Encode, Decode, TreeHash)]
struct Validator { … }
ssz::list_item!(Validator);

let mut validators = ssz::cached::List::<Validator, 1_099_511_627_776>::from_ssz_bytes(&bytes)?;
```

The type needs a fixed length. For a type of a third crate, wrap it: `List<Held<B256>, N>`.
[client-swap/milhouse](../client-swap/milhouse) does that for every item type of one length and gives the lists
`milhouse`'s interface, so a client that has `milhouse` changes little in its state. Items whose length varies panic
there; Lighthouse needed four changed lines for them ([client-swap.md](client-swap.md)). `PartialEq` of an item must
compare every encoded field, because `set` skips a write of an equal item.

`tree_hash_root` takes `&self`, so it uses the hashes that a list keeps but can't keep new ones. Call the list's
`hash_tree_root` first, or every root of the whole value hashes the changed parts again.

rattle-ssz's structs hold plain `Vec`s, so a value can break its list's limit. Encoding or hashing such a value panics.

## Errors

`DecodeError` has upstream's variants. Unlike upstream's it implements `Display`, `std::error::Error` and `Eq`.
rattle-ssz's own `Error` implements `Display`, `std::error::Error`, `Clone`, `Copy` and `Eq`.

Three things differ on purpose:

- Encoding panics when an offset would pass 4 GiB. Upstream writes offsets that wrap. When only the last field passes
  it, the bytes are written, and then don't decode.
- An enum with `enum_behaviour = "tag"` decodes from exactly one byte. Upstream ignores bytes after it.
- A list of items of no length, such as `Vec<[u8; 0]>`, doesn't decode. Upstream reads an empty one.

Some malformed inputs give another variant of `DecodeError` than upstream's.

## What the macros leave unproved

**No code in the client and derive crates is proved.** They call these functions, which are:

| For | Proved in rattle-ssz |
|---|---|
| Splitting a container that has a field of varying size | `parse_fields`: accepts exactly the well-formed headers and offsets, with no byte left over |
| Counting a list's items | `list_count`: against the limit, for items of either kind |
| Splitting a list of items of varying size | `parse_fields` again |
| Bit lists and bit vectors | Which bytes are one |
| Hash tree roots | Packing, padding, merkleization, progressive trees, length mix-ins, and that no order of hashing changes the root |

**This is trusted:**

| Glue | A mistake in it would |
|---|---|
| The derived code visits the fields in order, each with its own type and width | Give another container's bytes or root |
| `ContainerEncoder` and the list encoder write each offset | Give wrong bytes |
| Containers and items of one width are checked for length, then cut in order | Accept or read the wrong bytes |
| Lists pass their own limit to the tree, and their own length to the mix-in | Give a wrong root |
| Numbers, booleans and byte arrays are read, written and packed | Give a wrong value |
| The bit field types, which are upstream's own code, and `LimitedProgressiveBitList` around one | Give wrong bits, or accept too many |
| Each field's type has the specification's limit, which the client writes | Accept what must be refused |
| `glue.rs` opens the proved functions, with one loop of its own that splits long lists into parts | Give a wrong root |
| `tree_hash_schema` says how a record's bytes hash. The derive leaves it out if a field has an `ssz` attribute or is skipped, and its width is checked | Give a wrong root from a cached list |
| `list_item!` and `Held` pass a type's traits on to the proved lists | Give wrong bytes or a wrong root |
| Codecs that a client writes by hand | Anything |

## How the glue is tested

rattle-ssz has 307 containers as proved structs, each for two presets.
[twins.py](../tools/crate/twins.py) reads their schemas and writes a derived twin of each.
[The test](../tools/crate/client/tests/containers.rs) gives both the same bytes: random values, the consensus specs'
vectors, and changed copies of both. The verdict, the bytes and the root must agree. Each input also goes through the
proved struct as a field of a derived type, and twins of a fixed length go into cached lists that are then edited. Some
changes take a list past its limit. A run with the v1.7.0 vectors, whose `ssz_limit` cases test Gloas's limits, covers
1,040,584 inputs, 422,933 of them refused by both.

```sh
cd OUT/client
SSZ_VECTORS=/path/to/consensus-spec-tests/tests SSZ_RUNS=40 cargo test --release --test containers
```

[The attributes](../tools/crate/client/tests/attributes.rs) have expected bytes and roots worked out by hand, since the
proved structs have no enums, skipped fields or gaps between active fields.

Fourteen mistakes put into the glue on purpose, one at a time, each fail these tests: among them an offset counted from
the wrong place, a list's limit left out, fields in the wrong order, a wrong schema, and the wrong preset.

A container added to `src/borrowed` gets its twin when `twins.py` runs again, and one added to `src/structs` its traits.
