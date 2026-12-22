# Silver beside rattle-ssz and libssz

[gattaca-com/silver](https://github.com/gattaca-com/silver) at 81d5b27 (MIT licence) has its own SSZ code. It
never builds a value from SSZ, so few of its operations match ours one to one. This directory times the nearest
ones on the same inputs, and says where they differ.

## What each side does

| operation | Silver | rattle-ssz and libssz | which does more |
|---|---|---|---|
| accept a block | `Accept`: checks sizes, offsets, list limits, bitlist ends and booleans, then returns slices into the buffer. Copies nothing and builds nothing. | `Unmarshal`: checks the bytes and builds a value (structs, or our packed record). | ours and libssz's |
| block root | `Root`: hashes from the received bytes, given the slices from `Accept`. | `HashTreeRoot`: hashes the decoded value. | about equal |
| accept and root | `AcceptRoot` | `Unmarshal` plus `HashTreeRoot`, timed separately and added. | ours and libssz's, by the decode |
| encode a block | `Encode`: joins fields that are already SSZ bytes, body only, without the 84 bytes of the block before it. | `Marshal`: writes every field of the value. | ours and libssz's |
| state root from bytes | `LoadRoot`: copies the state into columns, builds a map from key to index, sums balances, builds and pages every hash tree, then the root. Compresses each known key to compare it with the state. | `Unmarshal` plus `HashTreeRoot`. | Silver |
| the same, keys unknown | `LoadBlsRoot`: also decompresses and checks every validator's BLS key. A client needs that work, but it is not SSZ. | as above, no BLS | Silver, by far |
| encode a state | `Encode`: writes from its columns and tree pages. | `Marshal` | about equal |
| root after a change | `Change1Root`, `ChangeSlotRoot`: a child fork, the edits, then a root that rehashes only what changed. `Change1` and `ChangeSlot` also commit the fork. | nothing comparable yet | - |

`CachedRoot` is the root of an unchanged loaded state: the top of the state's tree and its small fields.
`Load` is the load without a root. The timing loop keeps the last state alive while it builds the next one, which
`LoadRoot` does not, so `Load` can come out slower than `LoadRoot`; use `LoadRoot`.

The changes, at random indices, drawn inside the clock:

- `Change1`: one validator's balance.
- `ChangeSlot`: the slot number, the latest block header, one block root, one state root, one randao mix, 528
  balances, and the participation of 1/32 of the validators. That is what an ordinary slot with a block writes,
  except the pending queues and, in Gloas, the builder fields.

Every step is a child of the last one. Every 64 steps the newest becomes the finalized base, outside the clock.
There is no switching between forks. After timing, the state is encoded, loaded again and hashed from nothing, and
that root must equal the cached one.

## Inputs and their roots

| input | bytes | root from |
|---|---|---|
| fulu-block-live | 105,299 | beacon API, mainnet slot 15925248 |
| fulu-block-0, 2, 4 | 21,466, 21,424, 11,198 | consensus-specs v1.7.0 ssz_static |
| gloas-block-0, 2, 4 | 7,115, 9,764, 10,861 | consensus-specs v1.7.0 ssz_static |
| fulu-state-sanity, gloas-state-sanity | 2,773,465, 3,171,469 | state root in the block of the v1.7.0 sanity test `full_random_operations_2`; 256 validators |
| fulu-state-100k, gloas-state-100k | 16,637,881, 17,035,885 | made by `bench_ssz gen` from the two above, with 100,000 validators that have valid, distinct keys; Silver, rattle-ssz and libssz agree on the root |

Silver takes a signed block, so the harness puts an offset and a zero signature before each block. The Fulu
blocks 0, 2 and 4 are byte-identical to the Electra ones used elsewhere in this directory.

After 100 steps of each change on each state, rattle-ssz and libssz got Silver's cached root from the encoded bytes.
A wrong root and a wrong offset are both rejected.

## Build

Silver's Dockerfile settings: Rust 1.91.0, profile `release-prod`, no RUSTFLAGS, its mimalloc allocator. Silver picks
its hash kernel at run time: AVX-512 for groups of 16 pairs, SHA-NI two at a time for the rest. Its `#[timed]` spans
are compiled in but switched off here; the client switches them on, which costs it a little more.

rattle-ssz is the AVX-512 build, libssz the better of its two builds for decode and encode, and its `noavx` build for
roots (its native build is about ten times slower or worse at roots on this machine).

## Not measured

- The ssz_static random states: Silver refuses them, because their BLS keys are not valid points and their list
  lengths don't match the validator count.
- A real mainnet state of about 300 MB: too large for this 4 GB machine.
- Epoch transitions, switching between forks and finalization.
- Anything around the state transition, networking or storage, which needs the whole client.

## Files

- `src/main.rs`, `Cargo.toml`: the Silver harness; the Cargo.toml says how to build it.
- `pair.py`, `pair2.py`: interleaved rounds in rotating order; `ratios.py`: ratios per round.
- `../second-machine/silver-blocks.raw`, `silver-states.raw`: all operations, with rattle-ssz bc903aa.
- `../second-machine/silver-roots.raw`: roots again, with rattle-ssz 0ebda3d.
- `../second-machine/silver-profile.txt`: where Silver's time goes.
- `../interim-scripts/silver-fixtures.py`, `silver.sh`, `lean.sh`: the inputs and the runs.
