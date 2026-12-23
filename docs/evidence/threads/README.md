# A state's root on several threads

[state-roots.csv](state-roots.csv) has 21 samples for each row below. The binary is `//bench/threads:threads`, proved, with AVX-512. Every root was compared with the one-thread root. The states are made up, with distinct validators and random balances, flags, roots and mixes.

**CPU:** Intel(R) Xeon(R) Processor @ 2.60GHz, a virtual machine with 8 cores and 16 hardware threads, 10 MiB of L2 and 54 MiB of L3 cache, on 23 December 2026.

Medians in ms:

| State | 1 thread | 2 | 4 | 8 |
|---|---|---|---|---|
| Fulu, 1,000,000 validators | 559.1 | 235.9 | 126.2 | 70.8 |
| Gloas, 1,000,000 validators | 584.2 | 241.6 | 134.6 | 79.9 |
| Fulu, 100,000 validators | 52.4 | 29.1 | 21.4 | 17.3 |
| Gloas, 100,000 validators | 53.3 | 32.6 | 25.8 | 23.5 |
| Fulu, 1,000,000 validators, every thread refused | | 456.1 | 451.6 | 451.9 |
| Gloas, 1,000,000 validators, every thread refused | | 457.8 | 457.9 | 465.2 |

`threads` 1 is `hash_tree_root_threads(false, 1)`, which calls `hash_tree_root`. The rows named "by hash_tree_root" time that directly. They ran right after the 8-thread sample, with colder caches, so they are a little slower.

**Part of the gain at a million validators isn't from threads.** The threaded path hashes a list in runs, each to one root, and that alone takes about a fifth less time than `hash_tree_root` on one core. The rows with "every thread refused" show it: the same path, with the system refusing each new thread, so the calling thread did all the work. These runs are also the test of that fallback.

To run it again, on an idle machine:

```sh
bazel build --override_module=rattle=RATTLE --define=processor=avx512 //bench/threads:threads
bazel-bin/bench/threads/threads 21 1000000    # samples, validators
python3 -c 'import os, resource; resource.setrlimit(resource.RLIMIT_NPROC, (1, 1)); os.execv("bazel-bin/bench/threads/threads", ["threads", "21", "1000000"])'   # every thread refused; not as root
```
