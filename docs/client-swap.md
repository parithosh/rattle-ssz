# Lighthouse on rattle-ssz

Lighthouse v8.3.3 now keeps its beacon state in our proved cached lists, and every Lighthouse test I ran passes. **The
root after a real mainnet block takes 12 ms, against 31 ms on Lighthouse's own lists and 6.5 s in my first run.** The
whole block, signatures included, takes 57 ms against 82, and a slot with an epoch's processing 0.78 s against 1.15.
Nothing is copied per block.

The state root no longer blocks adoption. Stable Rust and hashing that finds the CPU at run time come next.

## How the swap works now

Lighthouse v8.3.3 (57c2abc) reaches every list of its state through one crate, `milhouse`. I replaced that crate with
[one of the same name](../client-swap/milhouse/src/lib.rs) over our `cached::List`, `Vector` and `ProgressiveList`.
Lighthouse keeps its own `BeaconState`, and its writes go straight into our trees.

| Lighthouse calls | What runs |
|---|---|
| `get`, `push`, `get_mut` | ours of the same name |
| `apply_updates`, before every root | `hash_tree_root(&mut self)`, which finds the hashes and keeps them |
| `tree_hash_root(&self)` | `root(&self)`, which then only reads the kept hash |
| `clone` | ours: the clone shares the whole tree |
| `iter_cow` over numbers | `to_vec`, then `assign` if something was written |
| `iter_cow` over records, `get_cow` | `get`, and `get_mut` for the few that change |
| `rebase_on` | `assign` on a clone of the other list, so that what is equal is shared |
| `iter` | `get` for each item, since our lists have no iterator |
| `pop_front` | `to_vec` and `from_slice`: the list is built again |

Phase0's two lists of pending attestations stay on milhouse, because our lists take items of one width only. The
state's few other fields, its container root and its offsets still use Lighthouse's derived code.

Blocks and the smaller containers, 46 types, go through `src/structs/`, as in the first run:
`#[ssz(hook = "crate::rattle")]` hands a container's three trait bodies to [rattle.rs](../client-swap/rattle.rs), which
copies the value into our struct and calls it. `RATTLE_SSZ=upstream|shadow|swap` picks Lighthouse's code, both with a
comparison, or ours. For a state, `shadow` compares the cached lists with our plain struct.

| Part | Lines |
|---|---|
| [milhouse's interface over our lists](../client-swap/milhouse/src/lib.rs) | 668, and three files of milhouse's own, unchanged |
| [rattle.rs](../client-swap/rattle.rs) | 648: 142 for modes and comparison, 41 to unify our method signatures, 332 of conversions, 133 for the lists' items |
| [lighthouse.patch](../client-swap/lighthouse.patch), without its lock file | +97 −26, three places of it in the state transition |
| [ethereum_ssz.patch](../client-swap/ethereum_ssz.patch), [tree_hash.patch](../client-swap/tree_hash.patch) | +70 −51, +33 −10 |

`client-swap/setup.sh DIR` fetches the pinned sources, applies the patches and packages our crate. The crate, packaged
by `tools/package-crate.sh` from 811553e, passes all 555 of our tests.

### Why not our `BeaconState` itself

Lighthouse can't hold `cached::fulu::BeaconState`. Its lists hold our `Validator`, `Checkpoint` and so on, while
Lighthouse hands out references to its own; it calls `validators()` alone in about 150 places. One macro writes its
state for nine forks, with a getter for each field, and seven caches live beside the fields.

Our lists are generic, so they fit where our state doesn't. What the state adds over its lists is `Kept`, for the sync
committees and the payload header. A client can't use that by itself: it has no public way to take the root it keeps.

## Every client test I ran passes

These are Lighthouse's own tests, unchanged, with the v1.7.0-beta.4 vectors it pins. "Fake" is its `fake_crypto` build,
the only one with `ssz_static`, whose random signatures aren't curve points. The unmodified results are from the first
run: same commit, vectors and machine.

| Suite | Unmodified | Swapped | Compared side by side |
|---|---|---|---|
| `types` unit and integration tests | 341 of 341 | 341 of 341 | 341 of 341 |
| Spec tests, mainnet, fake crypto | 142 of 142 | 142 of 142 | 142 of 142 |
| Spec tests, mainnet, real signatures | 80 of 80 | 80 of 80 | not run |
| Spec tests, minimal, fake crypto | 161 of 161 | 161 of 161 | 71 of 71 (`ssz_static` only) |
| Fork-choice compliance, minimal, one group of six | 1 of 1 | 1 of 1 | not run |

**No wrong result turned up.** Minimal Deneb blocks, wrong in the first run, now go through us and match.

Side by side, the mainnet run compared 74,202 decodes, 14,633 encodings and 235,554 roots. Among the roots, 6,836 are of
states, our cached lists against our plain struct. The minimal run compared 98,534 of each. 428,828 mutated
vectors were accepted or refused alike, and 4,557,304 more at b775c05, before the lists' last change.

The state after a real mainnet block, and the state 32 slots and an epoch later, are byte for byte the unmodified
client's. I did not run a node, the `beacon_chain`, `store` or `network` tests, the other five compliance groups, or the
minimal preset with real signatures.

## Times: a real block is now faster than on milhouse

One orb: 2 vCPUs of an Intel Xeon at 2.60 GHz with SHA-NI and AVX-512, 4 GB of RAM, nothing else running. **All our
numbers are the portable code that `rustc` builds from 811553e, not the proved AVX-512 machine code.** That affects
every root here, and no decode, encode or write. In the proved build,
[a real block's writes and the new root](cached-lists.md) take 9.3 ms together, outside a client. Lighthouse finds
SHA-NI at run time in every build.

`lcli transition-blocks` on mainnet's Fulu state at slot 15,922,912 (2.4 million validators) and the real block after
it, median of seven runs:

| | Lighthouse | Swapped | First run |
|---|---|---|---|
| Process the block, writes included | 24.8 ms | **20.0 ms** | 23.5 ms |
| State root after it | 30.9 ms | **12.2 ms** | 6,520 ms |
| Whole block, with signatures | 81.6 ms | **57.4 ms** | 6,580 ms |
| Whole block, on one core | 89.4 ms | **59.8 ms** | not measured |
| State root, both built with `target-cpu=native`, on one core | 39.9 ms | **8.1 ms** | not measured |
| Decode the state | 989 ms | 416 ms | 1,142 ms |
| Peak memory of the run | 2.99 GB | 2.59 GB | 3.04 GB |

The block changes 21,011 participation flags, 529 balances and 2 validators, and Lighthouse calls `get_mut` up to three
times for each flag. Our writes reach the tree at once, while milhouse collects them in a map and applies them as part
of the root.

`lcli skip-slots` from the same state, median of three:

| | Lighthouse | Swapped |
|---|---|---|
| 31 empty slots | 15.3 ms | 14.5 ms |
| 32 empty slots, the last with an epoch's processing | 1.15 s | **0.78 s** |

Lighthouse's own `types` bench on a Fulu state with 16,384 validators, on one core:

| | Lighthouse | Swapped | First run |
|---|---|---|---|
| encode | 15.1 ms | 6.7 ms | 14.4 ms |
| decode | 25.2 ms | 4.5 ms | 29.2 ms |
| root, nothing changed | 0.35 ms | 0.48 ms | 79.3 ms |
| root, 16 validators added | 0.74 ms | 0.55 ms | 85.2 ms |

Of the 0.48 ms with nothing changed, 0.41 ms goes to the two sync committees, which aren't in our lists: the derived
code hashes them again at each root. `Kept` would avoid that.

Blocks go through our plain structs as before, so their times didn't move. Medians over ten mainnet blocks:

| | Lighthouse | Swapped | Our struct alone |
|---|---|---|---|
| Decode | 174 µs | 178 µs | 10.5 µs |
| Encode | 255 µs | 70 µs | 5.6 µs |
| Root, default build | 3.97 ms | 2.14 ms | 2.11 ms |
| Root, `native` | 3.89 ms | 1.00 ms | 0.95 ms |

The raw output is in [evidence/client-swap](evidence/client-swap). For the block and the empty slots, Lighthouse's
times are from a run an hour earlier on the same machine; the `types` bench ran both together. The first run used
f80370a, and the table of blocks b775c05, whose plain structs are the same.

## Lighthouse's `Validator` in our list

Lighthouse's own `Validator` implements our `Item` in 75 lines at the end of [rattle.rs](../client-swap/rattle.rs),
with no struct of ours in the list. It gives the right roots in every test below. What was awkward:

- **The trait can't be implemented for a third crate's type.** Lighthouse's roots are `alloy_primitives::B256`. Neither
  the trait nor the type is Lighthouse's, so Rust forbids it, and a client needs a wrapper type and a trait of its own
  for its items. That is 100 lines of the new crate. An `Item` for `B256` behind a feature would remove most of it.
- **`raw` needs a cast that safe Rust doesn't have.** Lighthouse's participation flag is a struct around a `u8`. To give
  a run of them as bytes I needed `bytemuck` and `repr(transparent)`, on that type and on the wrapper.
- **`parts` repeats `put` by hand.** One lists the fields' schemas and the other writes their bytes, and nothing checks
  that they agree. The list also asks for `parts`, a new `Vec`, at every run of 16 items it hashes.
- **`root` is required and not called.** A list takes a record's root from `parts` when there are any.
- **`read` returns our `Error`**, so the client's own reason for refusing is lost.
- **`put` fills a slice**, while the client's trait appends to a `Vec`. The default for its other types goes through a
  buffer.
- **`valid` means nothing outside Rattle.** A default that does nothing would do.
- **Items must have one width.** Phase0's pending attestations don't.

To test the promises, `compare lists` makes the same random edits to our lists and to milhouse's own, with Lighthouse's
item types, and compares length, items, bytes and both roots on every clone after each step. Two seeds, 22,072 runs and
138,095 operations agree. A `same` that is always true, put in on purpose, fails on its first `assign`.

## What blocks adoption now

Solved since the first run: cached, shared lists; a wrong minimal preset for Deneb; Gloas containers at v1.7.0; and
`Send + Sync` for the state, whose lists use `Arc`.

What remains, most important first. The size is my estimate of the work in the library.

| | What a client needs | What I saw | Size |
|---|---|---|---|
| 1 | **Stable Rust** | `portable_simd` still needs `RUSTC_BOOTSTRAP`. The code uses one type of it. A 50-line stand-in in plain Rust builds on stable and passes all 555 tests, but the compiler vectorizes it poorly: a first root took 230 ms instead of 93 in a default build, and 65 instead of 57 with `native`, both at b775c05 | Medium, best done with item 2 |
| 2 | **Hashing that finds the CPU at run time**, with SHA-NI for single pairs | One pair costs us 540 to 570 ns against Lighthouse's 135. Batches take 208 ns a node in a default build and 97 with `native`, and clients ship the default. The proved AVX-512 kernel is out of reach of `rustc` | Medium: a proved SHA-NI pair, a dispatcher, and the kernels as a linkable object |
| 3 | **Cheaper scattered writes to records, and an iterator** | Writes spread over the validators make our root 2.7 times as slow as milhouse's. See the requests below | Small to medium |
| 4 | **Traits and a derive macro for the client's own types** | The adapter still copies every block both ways, and 330 of its lines say how. `Item` shows the way for records; containers, bit lists and variable-size types have nothing like it. Three method signatures remain | Large |
| 5 | **The missing containers** | 26 of Fulu's 60 and 29 of Gloas's 73 types with vectors: aggregates, sync messages, light client, columns, signing data. Also blinded blocks, phase0 to Capella, and Gnosis, which a `bool` preset can't say | Medium: generated, once the schemas are there. Item 4 makes most of it unnecessary |
| 6 | **Encoding into the caller's buffer, and checked borrowed views** | Every list and container returns a new `Vec` that Lighthouse copies again | Small for the first, large for the second |
| 7 | **Error types** | Unchanged: six kinds, no position, no `Display`, `std::error::Error` or `Clone` | Small |
| 8 | **`Packed: Send`** | Unchanged: it holds an `Rc`. Lighthouse doesn't need `Packed` | Small |

### Requests for the lists

1. **Don't hash 16 records again because one changed.** After writes to 75,000 validators spread over the list, our root
   takes 1.54 s and milhouse's 0.58 s (0.89 and 0.53 s with `native`). A leaf keeps one hash for its 16 records. The
   real block changed 2 validators, but a slot with many deposits or balance updates would show it.
2. **An iterator, or a call that lends each leaf's items as a slice.** Reading the flags by `get` costs 12.5 ns each,
   where milhouse's iterator takes 7.5. Balances and validators are already faster than milhouse's, at 15 and 35 ns
   against 24 and 69.
3. **`pop_front`, and an `assign` that shares when the length changed.** Lighthouse shortens the pending lists each epoch
   and rebases every state it loads. Today both build the list again if the length differs.
4. **A public root for `Kept`**, and `Kept` over any type, so that a client's state can keep the sync committees' roots.
5. **`from_vec`**, which takes the items instead of copying them.
6. **Look at `fa94e7a`.** Since that commit the plain struct's root of a 16,384-validator state takes 48.6 ms instead of
   36 under `rustc` with `native`, measured side by side. Mainnet's state got faster, 4.07 to 3.68 s.
