# Cached lists

`List<T>`, `Vector<T>` and `ProgressiveList<T>` in [src/cached.rt](../src/cached.rt) keep the hashes of their trees, so a root after a change hashes only what changed. A clone shares the whole tree, and a write copies only the nodes above the item it changes.

`ssz_decode`, `ssz_encode` and `hash_tree_root` have the contracts of a plain list with the same items. `hash_tree_root(&mut self)` also promises that the value is unchanged. `root(&self)` gives the same root through a shared reference but keeps no hash, so take `hash_tree_root` before you clone or share a list. Otherwise each copy hashes the changed part again.

`set` writes one item and does nothing if it is already there. `get_mut` forgets the hashes above the item when it lends it, whether or not you change it, so use `get` to read. To change much of a list, take `to_vec`, change that, and give it back with `assign`: one pass over the list costs less than a walk down the tree for each item, and what didn't change stays shared.

## What an item type must promise

These lists hold any type that implements `Item`, which names only public types. This crate implements it for `u8`, `u64`, `bool`, `[u8; 32]` and Deneb's `Validator`. For a type of your own, each method must keep its promise for every value:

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

An item must also have no way to change through a shared reference, such as a `Cell`. A list can't see such a change, so it would keep the old hash.

## Proved or trusted

**In a Rattle program, you prove these promises** by giving `Item`'s ghost members (`schema`, `value`, `width`) and proving each method. The lists' theorems then hold for your type with nothing more to trust. Rattle makes no guarantees for a program built with `--unproved`.

**In an ordinary `rustc` build, you trust them.** The annotations are stripped, so the compiler doesn't check them. A method that breaks its promise gives a wrong root or encoding, or a panic. It can't corrupt memory, since these lists and the hashing below them contain no `unsafe`. Test each type against the plain struct: write random items, and compare `ssz_encode` and `hash_tree_root` with those of the generic codec, as [src/cached_tests.rs](../src/cached_tests.rs) does.
