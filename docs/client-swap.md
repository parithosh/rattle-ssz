# Lighthouse on rattle-ssz

Lighthouse v8.3.3 now runs its SSZ and tree hashing on us, and keeps its own structs, its derives and its state. **The
change to Lighthouse is 31 lines added and 12 removed**, in eight files. A real mainnet block takes 48 ms
instead of 98 on one core, and 32 empty slots with an epoch's processing 0.64 s instead of 1.24. Every Lighthouse test I
ran on this version passes, and both clients compute the same states. One `beacon_chain` test
[fails with an earlier version](#tests).

[The client API](client-api.md) is what makes this possible, and says what is proved and what is only tested.

## What changed in Lighthouse

Five crates take the places of upstream's through `[patch.crates-io]`: `ethereum_ssz`, `ethereum_ssz_derive`,
`tree_hash`, `tree_hash_derive` and `milhouse`. A sixth, `ssz_types`, is upstream's with a patch. Every
`#[derive(Encode, Decode, TreeHash)]` in Lighthouse and in its dependencies then writes calls to us, and no value is
copied into a struct of ours.

| Part | Lines |
|---|---|
| [lighthouse.patch](../client-swap/lighthouse.patch), without its lock file and a bench | +31 −12 |
| [The four crates with upstream's names](../client-swap/shims) | 28, which only re-export the [client crate](client-api.md) |
| [milhouse's interface over our lists](../client-swap/milhouse/src/lib.rs) | 572, and three files of milhouse's own, unchanged |
| [ssz_types.patch](../client-swap/ssz_types.patch) | +89 −286. Optional: with it, a list's items hash together with what is around them |

The lines in Lighthouse are:

- Seven that point Cargo at the crates, and one for `bytemuck`.
- Eight that let a list see participation flags and public keys as plain bytes. They only make it faster.
- Four in the state transition: three `drop`s, because our writing iterator gives its items back when it goes, and one
  type.
- Four in the state, which leave phase0's pending attestations on milhouse. Our lists take items of one width only.

`client-swap/setup.sh DIR` fetches the pinned sources, applies the patches and packages our crates.

### How milhouse's calls map onto our lists

| Lighthouse calls | What runs |
|---|---|
| `get`, `push`, `get_mut` | ours of the same name |
| `apply_updates`, before every root | `hash_tree_root(&mut self)`, which finds the hashes and keeps them |
| `tree_hash_root(&self)` | `root(&self)`, which then only reads the kept hash |
| `clone` | ours: the clone shares the whole tree |
| `iter_cow` over numbers | `to_vec`, then `assign` if something was written |
| `iter_cow` over records, `get_cow` | `get`, and `get_mut` for the few that change |
| `rebase_on` | `assign` on a clone of the other list, so that what is equal is shared |
| `iter` | `run`, which gives the items that lie together in memory |
| `pop_front` | ours of the same name |

## Tests

These are Lighthouse's own tests, unchanged, with the v1.7.0-beta.4 vectors it pins. "Fake" is its `fake_crypto` build,
the only one with `ssz_static`, whose random signatures aren't curve points. The unmodified results are of the same
commit, vectors and machine.

| Suite | Unmodified | On rattle-ssz |
|---|---|---|
| `types` unit and integration tests | 341 of 341 | 341 of 341 |
| Spec tests, mainnet, fake crypto | 142 of 142 | 142 of 142 |
| Spec tests, mainnet, real signatures | 80 of 80 | 80 of 80 |
| Spec tests, minimal, fake crypto | 161 of 161 | 161 of 161 |
| Fork-choice compliance, minimal, one group of six | 1 of 1 | 1 of 1 |
| `store` unit tests | not run | 19 of 19 |

**No wrong result turned up.** `cargo check --workspace --all-targets` also passes, so all of Lighthouse compiles on the
derives, its tests and benches included.

To compare the two side by side, one program built against each client reads the same vectors, and changed copies of
them, and prints for each whether it was accepted and a digest of its encoding and root. All 181,040 lines agree. A
second one makes the same 361,775 random edits to our lists and to milhouse's and compares length, items, bytes and
both roots after each. The state after a real mainnet block, and the state 32 slots and an epoch later, are byte for
byte the unmodified client's.

Lighthouse pins the vectors of v1.7.0-beta.4. The final v1.7.0 limits Gloas's bit lists, which that draft didn't, and
Lighthouse's `ProgressiveBitList` has no limit. A client on v1.7.0 needs
[our type with one](client-api.md#attributes), or one of its own.

Another run, before the derives and with the same lists, covered the rest of the node. Lighthouse's `network` tests
pass. One `beacon_chain` test fails, because it expects a write to a list to wait until it is applied, and ours
applies at once. Without that one check it passes. Two nodes, one plain and one on our lists, followed
mainnet and the Hoodi testnet with equal block and state roots, as [live-node.md](live-node.md) reports.

Not run: `network`, `beacon_chain` and the nodes with the derives, the other five compliance groups, and the minimal preset
with real signatures.

## Times

One orb: 2 vCPUs of an Intel Xeon at 2.60 GHz with SHA-NI and AVX-512, 4 GB of RAM, nothing else running, default
builds on stable Rust. **Our roots ran the proved AVX-512 instructions, assembled by LLVM, and a trusted SHA-NI kernel
for small batches.** Both clients find the processor's instructions at run time.

`lcli transition-blocks` on mainnet's Fulu state at slot 15,922,912 (2.4 million validators) and the real block after
it, median of fourteen runs:

| | Lighthouse, 1 core | On rattle-ssz, 1 core | Lighthouse, 2 cores | On rattle-ssz, 2 cores |
|---|---|---|---|---|
| Process the block, writes included | 26.2 ms | **14.8 ms** | 26.9 ms | **15.1 ms** |
| State root after it | 42.2 ms | **4.7 ms** | 33.5 ms | **4.9 ms** |
| Signatures, the same code in both | 29.0 ms | 27.6 ms | 27.5 ms | 25.2 ms |
| Whole block | 98.2 ms | **47.6 ms** | 87.6 ms | **45.9 ms** |
| Decode the state, two runs | 919 ms | 435 ms | 1,100 ms | 506 ms |
| Peak memory | 2,962 MB | 2,641 MB | 2,963 MB | 2,659 MB |

Lighthouse hashes its lists in parallel. Our cached lists hash on one thread; only our plain states can use several.

The block changes 21,011 participation flags, 529 balances and 2 validators, and Lighthouse calls `get_mut` up to three
times for each flag. Our writes reach the tree at once, while milhouse collects them in a map and applies them as part
of the root.

`lcli skip-slots` over 32 empty slots, the last with an epoch's processing, takes **0.64 s against 1.24**, median of
fifteen on two cores.

Ten mainnet blocks, one core. Each is measured three times, and the medians are over the blocks:

| | Lighthouse | On rattle-ssz | Our own struct |
|---|---|---|---|
| Decode | 175 µs | 175 µs | 10.3 µs |
| Encode | 255 µs | **6.1 µs** | 5.6 µs |
| Root | 4.00 ms | **0.83 ms** | 0.73 ms |

Decoding is as slow as before because Lighthouse's signature type decompresses its curve point as it decodes. Without
that, in the `fake_crypto` build, two of these blocks decode in 9 to 18 µs in either client. Our struct keeps the bytes.

A state with no hash kept, one core, one measurement of each:

| | Validators | Lighthouse | On rattle-ssz |
|---|---|---|---|
| Decode | 16,384 | 27.1 ms | 3.3 ms |
| Encode | 16,384 | 12.6 ms | 3.1 ms |
| Root | 16,384 | 87.7 ms | 44.3 ms |
| Decode | 2.4 million | 773 ms | 340 ms |
| Encode | 2.4 million | 898 ms | 408 ms |
| Root | 2.4 million | 5.0 s | 2.2 s |

The same state's root again, with nothing changed, takes 0.21 ms against 0.33.

After 75,000 writes spread over a list of 2.4 million items, one core, our lists behind milhouse's interface against
milhouse's own, one measurement of each:

| | milhouse: writes | root after them | Ours: writes | root after them |
|---|---|---|---|---|
| Participation flags | 10.8 ms | 46.5 ms | 8.9 ms | **6.6 ms** |
| Balances | 51.3 ms | 140 ms | 30.5 ms | **36.8 ms** |
| Validators | 210 ms | 449 ms | 153 ms | **239 ms** |

One operation is slower on ours: a walk that writes to every validator takes 289 ns for each, against 175.

[client-api.csv](evidence/client-swap/client-api.csv) has the medians with their ranges, and
[client-api-raw.txt](evidence/client-swap/client-api-raw.txt) the output it comes from. In each table both clients ran in
the same session.

## A second client: Ream

[Ream](https://github.com/ReamLabs/ream) (56ce009) uses `ethereum_ssz` 0.10.4 and `tree_hash` 0.12.1 from crates.io, and
keeps its state in `ssz_types`' plain lists, not `milhouse`'s. **It needs four lines in its `Cargo.toml` and no other change**: the four crates with
upstream's names. Of its 227 consensus spec tests, 222 pass, and the same 222
pass with upstream's crates. The other five need files that I didn't download: four of KZG, one of shuffling.

The whole run takes 166 s of processor time on rattle-ssz and 335 on upstream's crates. Other builds shared the machine,
so take that as a rough figure.

## A third client: Anchor

[Anchor](https://github.com/sigp/anchor) (573088f), SSV's client, builds with five `[patch.crates-io]` lines changed and no
Rust source: the four shims, and `ssz_types` with our patch. Anchor already patches those five crates, so the lines are
replaced, not added. All 1,030 tests of its workspace pass, and the same 1,030 pass without the swap. One program built both
ways printed the same 189,200 lines of encodings, roots and refusals for the types that wrap a validator index. We didn't
run it as a node. Savid found that it didn't build before ([issue 6](https://github.com/parithosh/rattle-ssz/issues/6)).

## What blocks adoption now

Solved: traits, derives and error types for a client's own structs; cached, shared lists of its own records; Gloas at
v1.7.0; stable Rust; and hashing that finds the processor's instructions at run time. The derives also give a client
every container that rattle-ssz lacks.

What remains, most important first:

| | What a client needs | What I saw |
|---|---|---|
| 1 | **Published crates** | Everything installs from a script and by path. The crates have no version, no changelog, and names that a client must patch in |
| 2 | **Less trusted glue** | A derived container's field order, offsets and widths are tested and not proved. [The guide](client-api.md) lists all of it |
| 3 | **Kept roots for the sync committees** | Lighthouse's state root hashes both again every time. `Kept` does this for our own structs only |
| 4 | **Encoding a cached list into the caller's buffer** | It returns a new `Vec`, which is copied again |
| 5 | **Lists of items of varying size** | Phase0's pending attestations stay on milhouse |
| 6 | **A run on a server ARM processor** | The kernel for ARM's SHA instructions is measured on an Apple M6 only |
