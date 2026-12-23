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

Or keep your own structs. The derives have the names and attributes of `ethereum_ssz` and `tree_hash`, so a client on those can switch in its `Cargo.toml`:

```rust
#[derive(Encode, Decode, TreeHash)]
struct Attestation<E: EthSpec> {
    aggregation_bits: BitList<E::MaxValidatorsPerCommittee>,
    data: AttestationData,
    signature: AggregateSignature,
}
```

What the derives write is tested against the proved structs, not proved. [docs/client-api.md](docs/client-api.md) says how to use them and what is trusted, and [docs/client-swap.md](docs/client-swap.md) what Lighthouse needed.

Or keep your own structs, with the derive macros and traits of `ethereum_ssz` and `tree_hash`. The code they write is tested, not proved, and calls proved functions. [docs/client-api.md](docs/client-api.md) has the details.

```rust
#[derive(Encode, Decode, TreeHash)]
struct Status {
    finalized: rattle_ssz::structs::fulu::Checkpoint,
    head_slot: u64,
}
```

Other ways in: [cached lists and states](docs/cached-lists.md) that rehash only what changed, schemas built at run time (`Schema`, `Packed`), streaming, proofs and multiproofs, JSON, views across forks, and preset files.

rustc doesn't check the proofs, and the crate picks its SHA-256 instructions at run time from code that is tested, not proved. [docs/rustc-crate.md](docs/rustc-crate.md) says exactly what you trust there. The proved build uses Rattle's own compiler and runs on x86-64 Linux.

## What is proved

- For every beacon block and state from Deneb to Gloas, encoding, decoding and hashing give what EthLib gives on its own type of that name, and refuse what it refuses, for data under 4 GiB. [refine/Shipped.antt](refine/Shipped.antt) states it for all 28, one line each.
- Encoding undoes decoding and decoding undoes encoding. Each value has one encoding.
- SHA-256 is SHA-256, down to the AVX-512 machine code.
- Two values of one type with one root are equal, or you hold a SHA-256 collision.
- Proofs and multiproofs are EthLib's, and cached states and borrowed views are proved to agree with the plain ones. [The audit](docs/audit-2.md) lists where those two still promise too little.

[docs/what-is-proved.md](docs/what-is-proved.md) has every theorem by name, with its premises. [docs/ethlib-coverage.csv](docs/ethlib-coverage.csv) compares us with EthLib's own list, row by row.

**What you still trust.** Rattle: its checker with native arithmetic, its front end, and its models of x86 and Linux. The Lean translator, with [our patches](tools/translator-patches). Three axioms of classical mathematics. And EthLib itself, as the reading of the English specification. No proof covers speed, stack depth or memory use.

## Check it yourself

You need a built [Rattle at 3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) (its bootstrap takes a few hours), and EthLib translated by `tools/gen-ethlib.sh`.

```sh
tools/check-spec.sh RATTLE ETHLIB_TREE       # the mathematics: must say 0 not admitted, and name the same three axioms
bazel test --jobs=2 --override_module=rattle=RATTLE --define=processor=avx512 //:ssz_test //bench:deneb
                                             # the code: Rattle proves every contract. About 26 minutes and 32 GB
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
