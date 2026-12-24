# Cached lists and states

`List<T>`, `Vector<T>` and `ProgressiveList<T>` in [src/cached.rt](../src/cached.rt) keep the hashes of their trees, so a root after a change hashes only what changed. A clone shares the whole tree, and a write copies only the nodes above the item it changes.

`ssz_decode`, `ssz_encode` and `hash_tree_root` have the contracts of a plain list with the same items. `hash_tree_root(&mut self)` also promises that the value is unchanged. `root(&self)` gives the same root through a shared reference but keeps no hash, so take `hash_tree_root` before you clone or share a list. Otherwise each copy hashes the changed part again.

`set` writes one item and does nothing if it is already there. `get_mut` forgets the hashes above the item when it lends it, whether or not you change it, so use `get` to read. To change much of a list, take `to_vec`, change that, and give it back with `assign`: one pass over the list costs less than a walk down the tree for each item, and what didn't change stays shared. That holds too if items were taken off the end or up to a quarter more were added there.

To read many items, use `iter()`, which goes down the tree once for each leaf and not for each item. Or take them a run at a time: `run(i)` gives those from place `i` on that lie one after another in memory. Add its length to `i` until it is empty.

## The four states

`cached::deneb::BeaconState` and its Electra, Fulu and Gloas counterparts have the fields of the plain structs in [src/structs](../src/structs), with these types:

| Field of the plain struct | Field of the cached state |
|---|---|
| A list, such as `validators` | `List<Validator>`, or `ProgressiveList` where Gloas has one |
| A vector, such as `block_roots` | `Vector<[u8; 32]>` |
| Participation in Deneb to Fulu, a byte list | `List<u8>` |
| A sync committee, the payload header or bid, Gloas's committee window | `Kept<…>`: `get` reads it, `set` replaces it and forgets its root |
| Numbers, roots, checkpoints and headers | As in the plain struct |

`ssz_decode(bytes, minimal)`, `ssz_encode(minimal)` and `hash_tree_root(minimal)` have the plain struct's contracts. `hash_tree_root` takes `&mut self` and promises that the state is unchanged. `root(minimal)` does the same through `&self` and keeps nothing. A state with a list over its limit, or a vector of the wrong length, has no encoding and no root: these return an error.

tools/structs.py writes the states and their proofs, so a new field needs no work by hand.

## What the tests check

[src/cached_tests.rs](../src/cached_tests.rs) makes the same random edits to a cached value and to a plain one. Each run includes each operation with even odds, and a failure names the seed, the operations in the run and one of these invariants. All of them are checked after every step, on every clone.

| ID | What must hold |
|---|---|
| `LIST-LEN`, `LIST-ITEMS`, `LIST-VEC` | Length, limit, each item and `to_vec` are those of the plain `Vec` |
| `LIST-WALK`, `LIST-ITER` | A walk by `run`, and one by `iter`, gives each item once, in order |
| `LIST-WIRE`, `LIST-ROOT`, `LIST-LOOK` | `ssz_encode`, `hash_tree_root` and `root` are the generic codec's |
| `LIST-POP` | `pop_front` takes off the first items, and nothing if there are too few |
| `LIST-LENT` | `get_mut` lends the item that is there |
| `LIST-BOUNDS`, `LIST-FULL`, `LIST-ASSIGN` | A write past the end, and a push or assignment past the limit, are refused and change nothing |
| `LIST-DECODE` | What a list encodes, it decodes |
| `VECTOR-…` | The same for vectors |
| `STATE-WIRE`, `STATE-ROOT`, `STATE-LOOK` | The state's encoding and both of its roots are the plain struct's |
| `STATE-DECODE`, `STATE-REFUSE` | A state's encoding decodes, and one without its first byte doesn't |

| On | Operations |
|---|---|
| Lists | `set` (half of them with the item that is there), `lend` (`get_mut`), `assign`, `resize` (an assignment with items off the end or a few more), `push`, `pop` (`pop_front`), `root`, `fork` (clone), `drop`, `recode` (encode and decode) |
| States | `slot`, `balance`, `validator` (up to 40 new ones), `roots`, `flags` (an epoch's turn of the participation lists), `votes`, `committee`, `extra` (an edit that only the fork has), `root`, `fork`, `recode` |

A clone with a stale hash, and lists that cross a leaf, a power of two or a progressive subtree, are the cases most worth keeping in a new harness. `tools/check-forks.sh` also takes the consensus-spec-tests' states through the cached ones.

## What an item type must promise

These lists hold any type that implements `Item`, which names only public types. This crate implements it for `u8`, `u64`, `bool`, `[u8; 32]` and the records in the states' lists. For a type of your own, each method must keep its promise for every value:

| Method | Promise |
|---|---|
| `width` | The bytes that every item writes: more than 0, less than 2^32, and a divisor of 32 if the type is basic |
| `basic` | True exactly for numbers and booleans, which share chunks |
| `read` | Accepts exactly the valid encodings of that width, and gives the value encoded |
| `put` | Fills the slice, which is `width` bytes long, with the item's encoding |
| `raw` | `None`, or the items' encodings one after another where they already lie in memory. The default, `None`, is always right |
| `root` | The item's hash tree root |
| `copies` | The same items in the same order. A `Clone` that changes something breaks this |
| `parts` | `None`, or the schemas of the record's fields, in order. Their count must be a power of two, and every field of a fixed size |
| `same` | True only if the two items are equal. The default, `false`, is always right, and `set` then never skips a write |
| `valid` | Does nothing. It carries the proof that every value encodes |

In a proved build, each method must also be `#[total]` for the lists' own promise to always return. An item must also have no way to change through a shared reference, such as a `Cell`. A list can't see such a change, so it would keep the old hash.

## Proved or trusted

**In a Rattle program, you prove these promises** by giving `Item`'s ghost members (`schema`, `value`, `width`) and proving each method. The lists' theorems then hold for your type with nothing more to trust. Rattle makes no guarantees for a program built with `--unproved`.

**In an ordinary `rustc` build, you trust them.** The annotations are stripped, so the compiler doesn't check them. A method that breaks its promise gives a wrong root or encoding, or a panic. The lists themselves contain no `unsafe`. The packaged crate's SHA-256 kernels do; [rustc-crate.md](rustc-crate.md) says what is trusted there. Test each type against the plain struct: write random items, and compare `ssz_encode` and `hash_tree_root` with those of the generic codec, as [src/cached_tests.rs](../src/cached_tests.rs) does.

## How fast, and how to measure it

All times are from one core of a 2.6 GHz Xeon with AVX-512, with the proved AVX-512 build of the library at commit f6f16b8. Lighthouse is v8.3.3 (57c2abc1), and Silver is 81d5b27. The three took turns on that core for five rounds on 23 December 2026, and each figure is the median of the rounds. [evidence/cached-numbers.csv](evidence/cached-numbers.csv) has every round, and also an older build of ours as `rattle-ssz before`: 788d095, before the leaves of records kept hashes, or 816893e in the rows with 100,000 validators.

**A real block.** Mainnet's finalized Fulu state at slot 15,925,280 has 2,425,626 validators. The next block changes 529 balances, 21,325 participation flags, three roots, one eth1 vote and the small fields.

| | Ours | Silver | Lighthouse |
|---|---|---|---|
| The block's writes and the new root | 7.0 ms | 2.6 ms, with its commit | 79 ms |
| The root when nothing changed | 0.011 ms | 0.030 ms | 0.30 ms |
| 75,000 scattered validators written, and the new root | 226 ms | not measured | 497 ms |
| Memory for the state and its hashes | 223 bytes a validator | not measured | 389 bytes a validator |
| Memory for each further state, a block later | 11.0 MB | not measured | 4.4 MB |

The 75,000 writes each change one validator's effective balance. Both libraries reach the same root. The writes take 75 ms of ours and 127 ms of Lighthouse's.

Numbers sit in pages of 128 chunks, and each page keeps the hashes above its chunks, so that a root hashes only what is over a changed chunk. A write to a shared page copies the page and those hashes, 8 KB in all. That is most of what a further state takes. These copies are also most of Silver's lead on the block: the writes take us 3.0 ms and Silver 0.1.

Records sit in leaves of 16. A full leaf also keeps the hashes over each two of its records, so that a root after one validator changed hashes two records, not 16. A leaf that isn't full keeps none: the tree has zeros as tall as a pair past its last record, and not zero chunks. These hashes cost 18 bytes a validator. In a list of 2,425,626 made-up validators, they cut 75,000 scattered writes and the root from 900 ms to 330 ms.

Our memory is what the process's resident memory grew by. Lighthouse's is what its allocator handed out.

**A chain of ordinary slots.** Each slot sets the slot number, the latest header, two roots, one randao mix, 528 balances and the participation of 1/32 of the validators, all at random indices.

| 100,000 validators | Ours | Silver, with its commit |
|---|---|---|
| Fulu: nothing changed, one balance, a slot | 12, 30, 915 µs | 23, 31, 551 µs |
| Gloas: nothing changed, one balance, a slot | 18, 31, 932 µs | 61, 69, 608 µs |

This table is from a later run, at commit ddab128 on 24 December 2026, on another machine of the same type. All its times came out a little higher there, Silver's too.

To measure again:

1. **Get the state and the block.** Take a finalized state and the block after it from a beacon node, or from a public checkpoint provider that still has them. Ours was slot 15,925,280, with state root `4e31c63b…1bb6`. The block after it has state root `9fb9c6f4…30fb`, and the program below prints both roots, so you can compare them with the blocks' own. On 23 December 2026, `http://testing.mainnet.beacon-api.nimbus.team` still had both states.

   ```sh
   curl -H 'Accept: application/octet-stream' -o state.ssz "$NODE/eth/v2/debug/beacon/states/15925280"
   curl -H 'Accept: application/octet-stream' -o block.ssz "$NODE/eth/v2/beacon/blocks/15925281"
   ```

2. **Apply the block** with Lighthouse's `lcli`, which gives `post.ssz`. Or fetch the state at slot 15,925,281 as in step 1, as we did this time:

   ```sh
   lcli --network mainnet transition-blocks --pre-state-path state.ssz --block-path block.ssz --post-state-output-path post.ssz
   ```

3. **Build and run** the timing program on a quiet core. `slots` also takes a Gloas state. The 100,000-validator states come from the Silver harness: `bench_ssz gen DIR fulu-state-sanity 100000 OUT`, from the post state of the consensus-spec-tests' `full_random_operations_2`.

   ```sh
   bazel build --define=processor=avx512 //bench/cached
   taskset -c 5 bazel-bin/bench/cached/cached block DIR        # DIR has state.ssz and post.ssz
   taskset -c 5 bazel-bin/bench/cached/cached slots fulu STATE
   taskset -c 5 bazel-bin/bench/cached/cached lists
   taskset -c 5 bazel-bin/bench/cached/cached records     # writes to a list of 2,425,626 made-up validators
   ```

4. **Run the others.** Their harnesses are in [bench/cached/peers](../bench/cached/peers), and they apply the same block. `silver-states.rs` is a crate in Silver's workspace, built with `--profile release-prod`: `bench_ssz DIR state any Block DIR/post.ssz`. `lighthouse.rs` needs a Lighthouse checkout beside it, and runs with `RAYON_NUM_THREADS=1`.
