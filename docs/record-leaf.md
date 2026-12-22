# Record leaves that keep a hash for each two records

**This branch is an unproved prototype. Don't merge it.** The functions marked UNPROVED in
[src/cached.rt](../src/cached.rt) and [src/cached/pages.rt](../src/cached/pages.rt) have no contracts, and the
functions around them that changed (`copy`, `renew`, `slot`, `push`, `plan_page`, `root`) haven't been checked again. It
passes the crate's 565 tests under `rustc`, and Rattle compiles it with `--unproved`.

## What it is for

A leaf of the tree holds 16 records and keeps one hash, so changing one validator hashes all 16 again. Now a full leaf
also keeps the 8 hashes over its pairs of records, and a write forgets one of them.

Mainnet's cached Fulu state (2.4 million validators), one core of a 2.6 GHz Ice Lake Xeon, the `rustc` crate, median of
three runs:

| | One hash a leaf | A hash for each two records |
|---|---|---|
| Root after 75,000 spread validator writes | 885 ms | **290 ms** |
| Root after 1,000 | 14.2 ms | 6.0 ms |
| Root after 1 | 0.036 ms | 0.016 ms |
| Root after every validator changed | 1.83 s | 1.68 s |
| Walk over the list | 103 ms | 104 ms |
| Memory for the state | 446 MB | 476 MB |

An earlier version of the prototype compared other sizes. One hash for each record costs 69 MB and is no faster; one for
each four costs 13 MB, and its root after the spread writes took 359 ms where two records took 305. Eight records to a
leaf, with no hashes of pairs, made an epoch in Lighthouse 11% slower. That earlier version, with two records, took
0.75 s for the epoch against 0.78 without, and gave the same post-states byte for byte.

## How it works

1. `Page` has a second optional box, `Pairs`: 8 hashes and 8 fresh bits. Only a leaf with exactly 16 records gets one,
   and only if the item type has `parts`.
2. `slot(i)` forgets pair i / 2. `renew` forgets the pairs that differ. `copy` copies the box. `push` drops it.
3. `Node::root` first runs `settle_records`, as it runs `settle` for numbers. `gather` writes the bytes of every stale
   pair in every stale leaf, one plan hashes them all, and `scatter` puts the roots back in the same order.
4. `plan_page` joins the 8 hashes if it has them all. Otherwise it hashes the 16 records as before, so a missing hash
   costs time and never changes a root.

## The bug to avoid: padding a partly filled leaf

My first version kept hashes for partly filled leaves too, and gave wrong roots. It joined the known pairs with
`reduce(&refs, 8)`, which fills the missing places with the zero chunk. The missing places stand for two records each, so
they need the root of two zero chunks, `padding(1)`.

`list_of_validators_matches_a_vec` caught it, with invariant `LIST-ROOT`, and so did the four
`state_matches_the_plain_struct` tests. With the bug put back into this version, the first failure is seed 50434279611,
limit 16, operations `assign`, `push`, `fork`, `recode`, at step 4. So only full leaves keep pairs, and `reduce` never
pads.

The same tests also catch a write that forgets nothing, an `assign` that forgets nothing, and a write that forgets the
wrong pair.

## What to prove

No public contract or theorem should need to change, because `Page`'s model stays its items.

1. **The invariant on `Page`.** With `pairs` there, a fresh bit j means that hash j is
   `Pages.bottoms T-Item.schema T-Item.width T-Item.value items j`, and the leaf has 16 records. For a record,
   `twice` is 2. `cell_set` and `cell_snoc` cover a write and a push, and don't assume a basic type. `Fits` and `Low` are
   written for 64 pairs, so they need a bound of 8 or a parameter. `Inner`'s invariant asks for a basic type; this one
   asks for the opposite.
2. **`gather` and `scatter`.** **As written, they are awkward to specify.** `scatter` finds out which pairs `gather` took by
   looking at the fresh bits again, and those bits aren't in the model, so no contract can name them. I suggest that
   `gather` also returns each pair's position in the list, and `scatter` writes by position. Then `gather` promises that
   `raw` is the bytes of the records at those positions, `scatter` asks that root k is the one over the pair at position
   k, and neither mentions a fresh bit. `Work`, with its `at` and `n`, does this for pages of numbers.
3. **`settle_records` changes nothing**: `self.new ≡ self.old`, as `settle` promises.
4. **`plan_page`'s new branch**: the root of 16 records is the reduction of the roots of their 8 pairs. `top_root` proves
   the like for a page of 128 chunks.

`stale` still counts a stale leaf as 16 records. That is an upper bound and only sizes the plan and the parts.
