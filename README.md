<p align="center"><img src="site/assets/logo.png" width="200" alt="A panda with a rattlesnake around its neck like a scarf"></p>

# rattle-ssz

Ethereum's [Simple Serialize](https://github.com/ethereum/ssz-specs), with a machine-checked proof that the code does what the specification says.

It is written in [Rattle](https://github.com/anthropics/rattle), a dialect of Rust whose compiler checks proofs about the code. The specification is [EthLib](https://github.com/ethereum/EthLib), Ethereum's own SSZ in Lean, translated and checked again here. EthLib decides what encoding, decoding and hashing mean.

It is an experiment, and no client ships it yet. Lighthouse with rattle-ssz [followed mainnet and a testnet](docs/live-node.md) beside an unmodified node for a night, and no root differed.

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

For a network with its own preset, load its file. The same structs then take its sizes:

```rust
use rattle_ssz::preset::Preset;

// A name that the file lacks takes mainnet's number.
let devnet = Preset::load(&std::fs::read("devnet.yaml")?, &Preset::MAINNET)?;
let block = SignedBeaconBlock::ssz_decode_with(&bytes, &devnet)?;
let root = block.message.hash_tree_root_with(&devnet)?;
```

Cached states and reading without decoding, below, know mainnet and minimal only.

Or read a struct from a stream and write it to one, without its whole encoding in memory:

```rust
use rattle_ssz::io::{FromReader, ToWriter};

let block = SignedBeaconBlock::ssz_read_from(&mut FromReader::new(reader), length, false)?;
let mut sink = ToWriter::new(writer);
block.ssz_write_to(false, &mut sink)?;
sink.finish()?;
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

Other ways in: [cached lists and states](docs/cached-lists.md) that rehash only what changed, hashing on several threads, schemas built at run time (`Schema`, `Packed`), streaming, proofs and multiproofs, JSON, views across forks, and preset files.

rustc doesn't check the proofs, and the crate picks its SHA-256 instructions at run time from code that is tested, not proved. [docs/rustc-crate.md](docs/rustc-crate.md) says exactly what you trust there. The proved build uses Rattle's own compiler and runs on x86-64 Linux.

## How fast it is

On a server CPU with AVX-512, against [libssz](https://github.com/lambdaclass/libssz), the fastest rival: faster in 68 of 90 comparisons, level within 3% in 13 and slower in 9. Decoding a block takes 0.40 to 0.68 of its time, and hashing a state 0.68 to 0.86. libssz decodes most small states 4 to 12% faster. In Lighthouse a mainnet block is imported in 121 ms, against 187 with Lighthouse's own code, with a build from 22 December. Without AVX-512, the proved build hashes slower than libssz.

`site/` has every number, the slow ones too.

## What is proved

- For every beacon block and state from phase0 to Gloas, encoding, decoding and hashing give what EthLib gives on its own type of that name, and refuse what it refuses, for data under 4 GiB. [refine/Shipped.antt](refine/Shipped.antt) states it for all 52, one line each.
- Encoding undoes decoding and decoding undoes encoding. Each value has one encoding.
- SHA-256 is SHA-256, down to the AVX-512 machine code.
- Two values of one type with one root are equal, or you hold a SHA-256 collision.
- Proofs and multiproofs are EthLib's, and cached states and borrowed views are proved to agree with the plain ones.

[docs/what-is-proved.md](docs/what-is-proved.md) has every theorem by name, with its premises. [docs/ethlib-coverage.csv](docs/ethlib-coverage.csv) compares us with EthLib's own list, row by row. [docs/audit-2.md](docs/audit-2.md) is an AI agent's skeptical reading of the public statements.

**What you still trust.** Rattle: its checker with native arithmetic, its front end, and its models of x86 and Linux. The Lean translator, with [our patches](tools/translator-patches). Three axioms of classical mathematics, used only in the link to EthLib. Rattle's authors expect its logic to be consistent with them, but nobody has proved it. And EthLib itself, as the reading of the English specification. No proof covers speed, stack depth or memory use.

**Known problems** are in the [issues](https://github.com/parithosh/rattle-ssz/issues), and the inputs that take more time or memory than they should in [docs/what-is-proved.md](docs/what-is-proved.md#known-costs).

## Check it yourself

You need a built [Rattle at 3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) (its bootstrap takes a few hours), and EthLib translated by `tools/gen-ethlib.sh`. That script needs `antt-core`, which the bootstrap leaves out. In Rattle's `antt/`: `CARGO_TARGET_DIR=$PWD/../rattle/build/cargo cargo build --release -p antt-core`.

```sh
tools/check-spec.sh RATTLE ETHLIB_TREE       # the mathematics: must say "0 not" (none rejected), and name the same three axioms
bazel test --jobs=2 --override_module=rattle=RATTLE --define=processor=avx512 //:ssz_test //bench:deneb
                                             # the code: Rattle proves every contract. About 45 minutes and 40 GB; --jobs=1 needs less memory
tools/check-forks.sh VECTORS                 # Ethereum's official test vectors, from the consensus-specs v1.7.0 release; needs nightly Rust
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

## License

[Apache 2.0](LICENSE), as Lighthouse, `ethereum_ssz` and Rattle are. [NOTICE](NOTICE) names the code that comes from others.
