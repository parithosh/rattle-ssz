# Lighthouse on rattle-ssz

Lighthouse v8.3.3 runs its block and state decode, encode and tree hash for Deneb, Electra and Fulu through
rattle-ssz, and every Lighthouse test I ran passes. **It is correct enough to use, but no client could adopt it yet.**
Two things stand in the way: we have no cached state root, so the root after a real mainnet block takes 6.5 s instead
of 30 ms, and we have no way to work on a client's own types, so copying eats most of our speed.

The swap found one wrong result: our minimal-preset Deneb blocks follow an old preset.

## Lighthouse teaches more than Silver

"Silver" is [gattaca-com/silver](https://github.com/gattaca-com/silver). At commit 81d5b27 it does not use libssz:
the name appears in no manifest, lock file or source file, and in no past version of its lock file. It has its own
`crates/ssz` and `crates/hashing`. The remark may come from Gattaca's relay, `helix`, which gets
libssz through their fork of ethrex.

| | Lighthouse v8.3.3 (57c2abc) | Silver (81d5b27) |
|---|---|---|
| SSZ library | `ethereum_ssz`, `tree_hash`, `ssz_types`, `milhouse`, all behind traits | none; hand-written |
| Decode | owned structs from derive macros | functions that read fields at fixed offsets in the receive buffer |
| State | one struct per fork, lists in milhouse's shared trees | split over its own tiers; no struct mirrors the SSZ state |
| State root | cached in milhouse's nodes | cached in flat arrays with copy-on-write pages |
| Forks | phase0 to Heze | Fulu onwards |
| Place to swap | two derive macros | none: a swap would rewrite the client |

Silver never holds an SSZ value, so our structs would replace nothing there. What Silver could use from us is a
verified offset checker for borrowed buffers, which we don't have. Lighthouse has a seam to swap at
and tests that compare every type with the specification.

## How the swap works

`#[ssz(hook = "crate::rattle")]` on a container hands its `Encode`, `Decode` and `TreeHash` bodies to one module, with
the derived code as a closure. The module copies the value into our struct, or out of it, and calls ours.
`RATTLE_SSZ=upstream|shadow|swap` picks Lighthouse's code, both with a comparison, or ours.

It covers 49 types: every Deneb, Electra and Fulu type that `src/structs/` has. The other forks, blinded blocks,
Gnosis, light client types and network messages stay on Lighthouse's code, though they reach ours through the
containers they share, such as `Checkpoint`.

| Part | Lines |
|---|---|
| Adapter, [rattle.rs](../client-swap/rattle.rs) | 518 |
| of which: imports, modes and comparison | 142 |
| of which: one trait over our three method signatures | 41 |
| of which: type conversions, and the table of fields | 335 |
| [lighthouse.patch](../client-swap/lighthouse.patch) | +84 −21: 49 attributes, manifests, and the bench's options |
| [ethereum_ssz.patch](../client-swap/ethereum_ssz.patch), [tree_hash.patch](../client-swap/tree_hash.patch) | +70 −51, +33 −10 |

To repeat it: `client-swap/setup.sh DIR` fetches the pinned sources, applies the patches and packages our crate with
`tools/package-crate.sh`.

## One wrong result: Deneb on the minimal preset

Our minimal Deneb structs allow 32 `blob_kzg_commitments`, consensus-specs v1.5.0's number. The specification has had
4096 since v1.6.0-beta.0, and our Electra and Fulu structs follow it. So every minimal Deneb block gets a root the
current vectors reject, and a body with 33 commitments is refused.

The smallest input is the all-default body, 860 bytes with every list empty:

| Limit | Root |
|---|---|
| 32, ours | `8d7ab9dd0b24f639527634d2d55c6d8416bc5f4195ef8fbb9b42d9cc5fda7a1e` |
| 4096, specification | `9a93f48c8b8c444cc74b5ce82ea6354d15f4e9a4c254c5478cfde6ac19edaba9` |

The proof is sound, against the older preset. Mainnet is not affected. The adapter leaves the minimal Deneb block body,
block and signed block to Lighthouse, so the results below don't cover those three.

## Every client test I ran passes with us in place

Lighthouse's own tests, unchanged, with the v1.7.0-beta.4 vectors it pins. "Fake" is Lighthouse's `fake_crypto`
build, the only one with the `ssz_static` tests, because their random signatures aren't curve points.

| Suite | Unmodified | Compared side by side | Swapped |
|---|---|---|---|
| `types` unit and integration tests | 341 of 341 | 341 of 341 | 341 of 341 |
| Spec tests, mainnet, fake crypto | 142 of 142 | 142 of 142 | 142 of 142 |
| Spec tests, mainnet, real signatures | 80 of 80 | not run | 80 of 80 |
| Spec tests, minimal, fake crypto | 161 of 161 | 71 of 71 (`ssz_static` only) | 161 of 161 |
| Fork-choice compliance, minimal, one group of six | 1 of 1 | not run | 1 of 1 |

Side by side, the mainnet run compared 1,702,904 decodes, 74,932 encodings and 325,478 roots, and the minimal
`ssz_static` run 117,821 of each, with no difference beyond the one above. The spec tests include Lighthouse's state
transition: sanity, finality, random and fork-transition blocks, epoch processing and operations.
With milhouse's cached state root instead of ours, I reran the five sanity, finality, random and transition tests
with real signatures; they pass too.

The fuzzer in [compare](../client-swap/compare/src/main.rs) mutates spec vectors and requires both sides to accept
with equal values, bytes and roots, or both to refuse. Over four seeds, 8,405,416 mutated inputs across 190 preset, fork
and type combinations agree: 5.35 million accepted by both and 3.05 million refused by both. All 12,160 unmodified
vectors for our types agree. Three of the 190 are the minimal Deneb block types, where only the parts inside them run
through us.

Real blocks work too. Lighthouse, swapped, took mainnet's finalized Fulu state at slot 15,922,912 (341 MB) and applied
the next block with its signatures checked. The state it wrote is byte for byte the unmodified client's, and the block
after that applied on top of it.

I did not run a node, the `beacon_chain`, `store` or `network` tests, or the other five compliance groups. For the
minimal preset I did not run the build with real signatures.

## Times: our codec is fast, the copies and the missing cache are not

One orb: 2 vCPUs of an Intel Xeon at 2.60 GHz with SHA-NI, AVX2 and AVX-512, 4 GB of RAM, so the full-state runs lean on swap space. Each timed process was
pinned to one core with nothing else running. **Every number for us is the portable eight-lane code that `rustc`
builds**, not the proved AVX-512 machine code, which only the Rattle compiler emits. Lighthouse picks SHA-NI at run
time in every build, so naming the CPU changes our hashing and not theirs.

Signatures are real, so decoding a block includes decompressing them on both sides. "Our structs alone" is our
decode, encode and root without Lighthouse's types around them.

Real mainnet Fulu data; block rows are the median over ten signed blocks of 99 to 216 KB. The raw output is in
[evidence/client-swap](evidence/client-swap).

| | Lighthouse | Swapped | Our structs alone |
|---|---|---|---|
| Block decode | 173 µs | 178 µs | 10.4 µs |
| Block encode | 257 µs | 70 µs | 5.6 µs |
| Block root, default x86-64 build | 3.98 ms | 2.13 ms | 2.10 ms |
| Block root, `x86-64-v3` | 3.89 ms | 1.24 ms | 1.21 ms |
| Block root, `target-cpu=native` | 3.94 ms | 1.00 ms | 0.97 ms |
| State decode, 16,384 validators, 6.4 MB | 22.7 ms | 33.3 ms | 1.9 ms |
| State encode | 11.0 ms | 13.2 ms | 0.49 ms |
| State root from nothing, default build | 84.9 ms | 87.7 ms | 68.6 ms |
| State root from nothing, `native` | 84.7 ms | 52.0 ms | 34.0 ms |
| State decode, all of mainnet, 2.4 million validators, 341 MB | 0.73 s | 1.02 s | 0.16 s |
| State encode | 0.96 s | 0.62 s | 0.17 s |
| State root from nothing, default build | 4.65 s | 5.26 s | 4.07 s |
| State root from nothing, `native` | 4.68 s | 3.64 s | 2.30 s |

One hash of two nodes takes Lighthouse 131 to 135 ns. Ours takes 541 to 563 ns alone, and per node of a large tree
202 ns (default), 113 ns (`v3`) or 97 ns (`native`).

The structs-alone column flatters us: milhouse builds a tree on decode, and we fill a `Vec`. The swapped column pays
for both. Block encode in the swapped build falls in two groups, 10 to 13 µs for three blocks and 65 to 84 µs for
seven, repeatably and not by size. I did not find out why.

Lighthouse's own `types` bench, default build. It makes a phase0 state, which we don't have, so I start it from the
real Fulu state with its validators removed (`BENCH_STATE`) and apply pending changes before timing (`BENCH_APPLY`):

| 16,384 validators | Lighthouse | Swapped | Swapped, milhouse's state root |
|---|---|---|---|
| encode | 14.1 ms | 14.4 ms | 13.9 ms |
| decode | 25.3 ms | 29.2 ms | 29.4 ms |
| root, nothing changed | 0.36 ms | **79.3 ms** | 0.46 ms |
| root, 16 validators added | 0.78 ms | **85.2 ms** | 0.97 ms |

Without `BENCH_APPLY` every clone still has 16,384 pending pushes, so even "nothing changed" rebuilds those lists:
41.7 ms for Lighthouse, 89.2 ms swapped and 94.1 ms with milhouse's root. The last is slower than Lighthouse
because milhouse asks us for one validator at a time.

Lighthouse's `lcli transition-blocks`, default build, on the full mainnet state at slot 15,922,912 and the real block
after it (median of three runs):

| | Lighthouse | Swapped | Swapped, milhouse's state root |
|---|---|---|---|
| Process the block | 24.2 ms | 23.5 ms | 27.0 ms |
| State root after it | 29.8 ms | **6.52 s** | 33.7 ms |
| Whole run, with signatures | 79 ms | 6.58 s | 98 ms |

## What our API lacks for a client

**No cached or shared tree.** Our structs hold plain `Vec`s and recompute the root on every call. Lighthouse's lists
are milhouse trees: a clone shares every node, and each node keeps its hash. Our nearest thing, `Rooted`, works on the
dynamic `Value` and replaces one top-level field. On the 16,384-validator state, building it took 1.6 s, changing the
slot 6 to 8 µs, and changing one balance 6 to 25 ms, because the whole list is the unit.

**No derive macro, and no trait to implement.** The structs come from our generator and our schema list. A client with
its own types must copy every value both ways. That copy, not our codec, is where the time goes, and it is why 41 lines
of the adapter do nothing but unify signatures: some structs return `Vec<u8>`, some `Result`, some take the preset
flag, and `Attestation` changes from one to the other between Deneb and Electra. Each fork also has its own
`Checkpoint`, `Validator` and so on, so the adapter needs three conversions for one Lighthouse type.

**Only block and state types.** Fulu's `ssz_static` vectors name 60 types and we have 34. A client also needs
aggregates, light client types, sync messages, data columns, blinded blocks, signing data and network requests, plus
phase0 to Capella for history.

**Presets are a `bool` fixed at generation.** Gnosis can't be expressed, and an old preset goes unnoticed, as Deneb
shows.

**Nothing borrows.** `ssz_decode` copies all bytes and `ssz_encode` returns a new `Vec`; there is no "append to this
buffer" and no public size. A gossip path such as Silver's needs checked views over the received bytes.

**Errors say little.** `Error` has six kinds, with no field, offset or expected length. It implements neither
`Display` nor `std::error::Error`, nor `Clone`. Encoding and hashing can fail where the client's traits can't, so the
adapter has two `expect`s.

**One hash is slow, and there is no run-time CPU detection.** One pair costs us 541 to 563 ns against 131 to
135 ns for `ethereum_hashing`, which finds SHA-NI at run time. Our batches need the CPU named at compile time. This
hurts even when milhouse keeps the cache, because it asks for one validator's root at a time.

**Small types block generic code.** `Packed` is neither `Send` nor `Sync` because it holds an `Rc`. The structs lack
`Eq`, `Hash` and `Default`.

**Packaging.** `src/sha256.rt` uses `portable_simd`, so a stable build needs `RUSTC_BOOTSTRAP=rattle_ssz` in the
client's environment. That alone would stop a client from shipping it. Otherwise the crate has no dependencies and no
`unsafe`.

**`no_std` is close.** With `alloc` imports added and one `Rc` and two `BTreeMap` paths changed, it builds for
`riscv64imac-unknown-none-elf`. It doesn't build for 32-bit targets: limits such as 2^40 are `usize` literals. I
compiled this and did not run it.

**Compile time and size are fine.** Our crate takes 9.5 s to build in release mode on two cores. Rebuilding
Lighthouse's `types` crate took 24.8 and 27.9 s with the adapter, 26.3 and 27.2 s without. `lcli` grows from 35.4 to
37.4 MB stripped, about 6%.

## What to build next, in order

1. **A cached, shared list and vector**, with proved roots after updates, cheap clones and `Send + Sync`. Without it no
   client can take our state root. The alternative is a proved hasher that milhouse calls, which is less work and
   proves less.
2. **Traits and a derive macro** for the client's own types: `size`, `append(&mut Vec)`, `decode(&[u8])` and `root`,
   with limits as type parameters. This removes the copies, the preset flag and most of the missing types at once.
3. **Stable Rust and run-time CPU detection.** Use `core::arch` or a plain fallback instead of `portable_simd`, add a
   SHA-NI path for single pairs, and pick the kernel at run time. Ship the proved AVX-512 kernel as a linkable object,
   since a client won't build with Rattle.
4. **One spec version for every fork**, with the vectors of that version in CI. Fix minimal Deneb first; it is small,
   and it is the only wrong result here.
5. **The remaining containers**: network, light client and blinded types, then phase0 to Capella, then Gnosis.
6. **Checked borrowed views** over received bytes. This is what would interest Silver.
7. **Errors with a position**, `std::error::Error`, `Eq`/`Hash`/`Default`, and `Send + Sync` for `Packed`.
8. **`no_std` with 64-bit limits**, for zkVMs.
