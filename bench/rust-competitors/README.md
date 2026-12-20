# Rust SSZ competitors

Benchmarks of the main Rust SSZ libraries on the Deneb fixtures that
`tools/bench.sh` runs rattle on: `block-mainnet`, `block-minimal`,
`state-mainnet` and `state-minimal` from
[pk910/ssz-benchmark](https://github.com/pk910/ssz-benchmark) at
`fbd020269a39962ce196a31262a2f8ab1efeac23`, directory `res/`.

```sh
bench/rust-competitors/run.sh <ssz-benchmark/res>   # CPU=1 COUNT=10 by default
```

It prints one `<library>,<case>,<op>,<ns>` line per run: every library, case
and operation, `COUNT` times, pinned with `taskset -c $CPU`. Each binary
also runs on its own with the arguments of `bench/src/main.rs`:
`target/release/<library> <res dir> <case> <htr hex> [HashTreeRoot|Marshal|Unmarshal]`.

## Libraries

| Binary | Library | Versions and commits |
|---|---|---|
| `lighthouse` | `ethereum_ssz` + `tree_hash` with Lighthouse's `types` | Lighthouse v8.3.3 (`57c2abc13078bf949e4d19df6178a644b064c32c`), `types` 0.2.1, with the revisions Lighthouse patches in: `ethereum_ssz` 0.10.4 (`974f78f421fbf70cba4e8f84e0fa28c23ad54f34`), `tree_hash` 0.12.1 (`e5ea1875edddf12438506c3751cbb313f9c52d08`), `ssz_types` 0.14.1 (`8955d22edc7633f26fe3b5ac933facb5121d717a`), `milhouse` 0.9.0 (`d67aabd2a7c405b3c16f4aaff159b137dc5b5e38`) |
| `ssz-rs` | `ssz_rs` with ethereum-consensus Deneb types | ethereum-consensus 0.1.1 at `5031d31e318dd861cf3373702c5d92f085d926e4` (main), and the `ssz_rs` 0.9.0 it pins, `84ef2b71aa004f6767420badb42c902ad56b8b72` |
| `grandine` | Grandine's `ssz` and `types` crates | Grandine 2.0.6 (`70a5c7ea6fbf07c22ecea09b7cdd71c3af93cbb0`) |
| `libssz` | lambdaclass libssz, with the Deneb types of its `spec-tests` crate | libssz 0.3.0 at `054c12e49980b77ad9c3fcca5693dd61962db0cb` (main) |

The release profile uses `lto = "fat"` and `codegen-units = 1`, and `run.sh`
builds with `-C target-cpu=native` unless `RUSTFLAGS` is set. Cargo.lock pins
everything else.

## What each operation measures

`harness/` holds `bench/src/main.rs`'s argument parsing, validation and
doubling loop, so every binary reads the fixture, checks that decoding and
then encoding gives back the exact bytes and that the root equals `htr`,
then doubles the iteration count until one batch takes a second and prints
`<Op> <iterations> <ns> ns/op`.

- **Unmarshal** decodes the bytes into the library's native Deneb type:
  `SignedBeaconBlockDeneb`/`BeaconStateDeneb` (Lighthouse),
  `deneb::{mainnet,minimal}::{SignedBeaconBlock,BeaconState}`
  (ethereum-consensus), `deneb::containers::SignedBeaconBlock`/
  `deneb::beacon_state::BeaconState` (Grandine), and the `spec-tests` Deneb
  containers (libssz).
- **Marshal** encodes the decoded value into a new `Vec`.
- **HashTreeRoot** computes the root of the decoded value; for blocks, the
  root of `message`, as `bench/src/main.rs` does.

### No tree-hash cache carries between HashTreeRoot iterations

Three of the eight value types memoise roots inside the value:

- Lighthouse `BeaconStateDeneb`: milhouse lists store each node's hash in the
  tree the first time it is computed.
- Grandine `BeaconState`: persistent lists store node hashes, and validators
  and sync committees are `Hc<T>`, which keeps its root once computed.
- Grandine `SignedBeaconBlock`: `message` is an `Hc<BeaconBlock>`.

For these, a second root of the same value costs 51 ns to 347 µs instead of
0.9 ms to 1.8 s. So `harness::measure_fresh` gives every HashTreeRoot call
a value decoded from the fixture bytes just before it, which has never been
hashed. The decode and the drop happen with the clock stopped: the loop
times each call with its own `Instant` and sums them, keeping the same
doubling rule and output line. A cached value is never reused, and no
cache from validation or from an earlier iteration survives.

ssz_rs, libssz and Lighthouse blocks keep no hash state (a second root costs
the same as the first), so they use the batch loop of `main.rs` unchanged.

## Differences from the libraries as shipped

- **Lighthouse uses the `fake_crypto` feature of its `bls` crate.** The
  fixtures hold random signature bytes, and Lighthouse's real `Signature`
  decoding rejects them (`BLST_BAD_ENCODING`), so the blocks cannot be
  decoded otherwise. With `fake_crypto` a signature decodes as 96 copied
  bytes, as in every other library here, rattle, and the Go libraries.
  Production Lighthouse also decompresses each signature point, which
  would make its block Unmarshal slower than measured here. States hold no
  signatures, and public keys are `PublicKeyBytes` either way.
- **Minimal blocks use MAX_BLOB_COMMITMENTS_PER_BLOCK = 32.** The fixture
  (and rattle) use 32, while Lighthouse and libssz use 4096 and
  ethereum-consensus uses 16 in their minimal presets. With 4096 the root
  differs; with 16 the fixture's 32 commitments do not decode. Each binary
  declares the minimal block with 32 through the library's own mechanism: a
  custom `EthSpec` (Lighthouse) and `Preset` (Grandine) that take everything
  else from `MinimalEthSpec`/`Minimal`, the `spec::SignedBeaconBlock`
  generic with 32 (ethereum-consensus), and a copy of libssz's minimal
  Deneb block structs with 32 (libssz).
- libssz publishes no consensus types. Its Deneb containers come from the
  unpublished `spec-tests` crate in its repository, the types it checks
  against the consensus spec tests, built with its public derives.
- Build-only adjustments: ethereum-consensus does not compile without its
  `serde` feature; Grandine's `types` needs a BLS backend, and `blst` is
  the one Grandine's binary uses; crates.io yanked `core2` 0.4.0, which
  ethereum-consensus reaches through `multihash`, so the workspace takes
  the same version from the core2 repository.

## target-cpu=native makes SHA-NI hashing pathologically slow on orbs

On the Amp orb used to build this (Intel Ice Lake-SP, model 106, under a
hypervisor), code that mixes AVX-encoded instructions with the
legacy-encoded SHA-NI `sha256rnds2` runs at about 6 µs per 64-byte SHA-256
instead of 60 to 100 ns. `target-cpu=native` makes LLVM emit AVX in the same
functions as the SHA-NI intrinsics of `sha2` and libssz, so roots get much
slower:

| HashTreeRoot of a fresh value | native | default x86-64 |
|---|---|---|
| libssz state-mainnet | 9.39 s | 72 ms |
| libssz block-mainnet | 21 ms | 0.68 ms |
| Lighthouse state-mainnet | 1.80 s | 189 ms |
| ssz_rs block-mainnet | 2.5 ms | 1.07 ms |
| Grandine state-mainnet | 120 ms | 124 ms |

Neither `-C target-feature=-avx512f` nor forcing `vzeroupper` fixes it;
`-C target-cpu=native -C target-feature=-avx` does, and keeps the other
native features. Run with that to compare on such machines:

```sh
RUSTFLAGS="-C target-cpu=native -C target-feature=-avx" bench/rust-competitors/run.sh <res>
```

## Libraries that cannot run these cases

- **Silver** (gattaca-com/silver, v0.1.0-alpha.30): its `silver_ssz` crate
  covers Fulu, Gloas and Heze only (`BodyFork` has no Deneb), and it is not
  a decode-to-value library: blocks stay as bytes behind zero-copy views
  with hand-written hash functions, and states decompose into Silver's own
  client state from the Fulu or Gloas layout. No case can run.
- **Ream** (ReamLabs/ream): `ethereum_ssz` with its own types, Electra
  `BeaconState` only.
- **ssz-merkle**: bundles Deneb mainnet block types but no `BeaconState`.
- **peam-ssz**: no consensus types.
