# Memory for the roots of long lists

[Issue 1](https://github.com/parithosh/rattle-ssz/issues/1): a borrowed view's root put every item of a list in one plan of hashes, as did two other paths. They now hash long lists in parts. Every root is the same as before.

Peak memory of the whole process in MB, on 394e97e and on 6d0088f. "Input" is the peak before decoding and hashing start. [memory.rs](memory.rs) makes the cases. The Rattle build is an AVX-512 one with `proved = False`, from the same sources as the proved build.

| Case | Input, Rattle | Rattle build, before | after | Cargo crate, before | after |
|---|---|---|---|---|---|
| View, 262,144 one-byte transactions | 1 | 440 | 36 | 437 | 38 |
| Struct, the same | 1 | 47 | 47 | 51 | 52 |
| View, 1,048,576 one-byte transactions | 5 | 1,757 | 124 | 1,742 | 123 |
| Struct, the same | 5 | 164 | 164 | 179 | 179 |
| Cached list of 1M roots, `root(&self)` | 78 | 169 | 82 | 143 | 81 |
| Cached list of 1M validators, `root(&self)` | 262 | 584 | 262 | 582 | 264 |
| State with 1,048,576 pending withdrawals | 46 | 408 | 158 | 392 | 151 |
| State with 4,194,304 pending withdrawals | 118 | 1,536 | 557 | 1,531 | 549 |

[timings.csv](timings.csv) has 12 paired rounds of the proved AVX-512 builds: `base` is ddab128, whose library is that of 394e97e, `base-again` a second copy of it, and `new` 6d0088f. Over 9 blocks and states, the root of the struct and the check and root of the view take 0.993 to 1.012 of the base's time.
