# A state's root on several threads

[state-roots.csv](state-roots.csv) has 21 samples for each row below. The binary is `//bench/threads:threads`, proved, with AVX-512. Every root was compared with the one-thread root. The states are made up, with distinct validators and random balances, flags, roots and mixes.

**CPU:** Intel(R) Xeon(R) Processor @ 2.60GHz, a virtual machine with 8 cores and 16 hardware threads, 10 MiB of L2 and 54 MiB of L3 cache, on 23 December 2026.

Medians in ms:

| State | 1 thread | 2 | 4 | 8 |
|---|---|---|---|---|
| Fulu, 1,000,000 validators | 473.5 | 244.6 | 131.5 | 76.7 |
| Gloas, 1,000,000 validators | 489.7 | 250.7 | 139.4 | 86.8 |
| Fulu, 100,000 validators | 50.3 | 29.4 | 20.9 | 17.4 |
| Gloas, 100,000 validators | 52.6 | 33.8 | 26.5 | 24.2 |
| Fulu, 1,000,000 validators, every thread refused | | 478.5 | 475.8 | 478.6 |
| Gloas, 1,000,000 validators, every thread refused | | 479.6 | 480.3 | 480.2 |

`threads` 1 is `hash_tree_root_threads(false, 1)`, which calls `hash_tree_root`. The rows named "by hash_tree_root" time that directly. They ran right after the 8-thread sample, with colder caches, so they are a little slower.

**The rows with "every thread refused" test the fallback.** The system refused each new thread, so the calling thread did all the work, with the right roots and in the time that one thread takes.

To run it again, on an idle machine:

```sh
bazel build --override_module=rattle=RATTLE --define=processor=avx512 //bench/threads:threads
bazel-bin/bench/threads/threads 21 1000000    # samples, validators
python3 -c 'import os, resource; resource.setrlimit(resource.RLIMIT_NPROC, (1, 1)); os.execv("bazel-bin/bench/threads/threads", ["threads", "21", "1000000"])'   # every thread refused; not as root
```

## One core gains from runs too

`hash_tree_root` itself now hashes a list of more than 16,384 records, such as validators, in runs of 4,096. [one-core.csv](one-core.csv) compares it with the version before (f715e1d), on one core of the same idle machine. Both are the Cargo crate, built with stable Rust in one program that takes turns between them. The last column is the median of the paired differences.

| Case | Before, ms | Runs, ms | Change |
|---|---|---|---|
| Deneb block-mainnet | 0.678 | 0.675 | -0.1% |
| Deneb block-minimal | 0.666 | 0.669 | +0.2% |
| Fulu state of 64 validators | 5.2 | 5.2 | -0.2% |
| Gloas state of 64 validators | 5.4 | 5.3 | -0.6% |
| Fulu state of 1000 validators | 5.6 | 5.7 | +0.9% |
| Gloas state of 1000 validators | 5.7 | 5.7 | +0.2% |
| Fulu state of 16384 validators | 13.6 | 13.8 | +0.4% |
| Gloas state of 16384 validators | 14.3 | 14.3 | +0.7% |
| Fulu state of 20000 validators | 15.2 | 15.0 | -1.9% |
| Gloas state of 20000 validators | 15.5 | 15.3 | -1.2% |
| Fulu state of 100000 validators | 63.1 | 55.8 | -9.2% |
| Gloas state of 100000 validators | 63.9 | 57.6 | -7.7% |
| Fulu state of 1000000 validators | 610.7 | 496.4 | -18.1% |
| Gloas state of 1000000 validators | 630.3 | 522.2 | -17.2% |
| Deneb state-mainnet | 67.9 | 56.2 | -16.1% |
| Deneb state-minimal | 59.6 | 49.2 | -17.7% |

The Deneb states and blocks are the SSZ benchmark suite's; both states have 100,000 validators. Blocks and states of up to 16,384 validators take the same path as before, and their differences are noise.

[one-core-proved.csv](one-core-proved.csv) has the same comparison for the proved binary `//bench:deneb`, 20 samples of each on one core, with the two binaries taking turns: f715e1d before, efa9af7 after.

| Benchmark suite case | Before, ms | After, ms | Change |
|---|---|---|---|
| block-mainnet | 0.652 | 0.657 | +1.3% |
| state-mainnet | 49.9 | 50.1 | +1.4% |
| state-minimal | 43.7 | 43.7 | +0.2% |
