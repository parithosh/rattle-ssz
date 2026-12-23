# rattle-ssz beside dynamic-ssz

We read [dynamic-ssz](https://github.com/pk910/dynamic-ssz) v1.4.0 and its main branch at `1f48646`, listed what it does, and ran both libraries on the same inputs. [features.csv](features.csv) has one row a feature, and [notes-for-dynamic-ssz.md](notes-for-dynamic-ssz.md) what its author may want to know.

## They agree on 14.3 million cases

[gen.py](diff/gen.py) draws random schemas as Go types with dynamic-ssz's tags and as our schemas. Testing is by swarm: each schema draws each feature with probability one half, and each kind of damage likewise, and every failure prints the chosen set. [run.sh](diff/run.sh) feeds each case to our library and to four paths through dynamic-ssz: reflection, generated code, and the generated stream reader with and without a known size. It compares verdict, value, bytes and root.

| What | Compared | Differ |
|---|---|---|
| Valid values and damaged bytes, over 27,300 schemas | 14,335,500 cases (9,209,207 damaged), 57,342,000 runs | 0 |
| The same value through another view of its type | 4,629,368 | 0 |
| Types that contain themselves | 100,000 cases, 400,000 runs | 0 |
| Single proofs and multiproofs, 26,089 of them with overlapping indices | 46,100 of each | 0, save that `prove` refuses the root |
| The same proofs damaged | 39,036 of each | 0 |
| Roots under another hash, and over chunks of 32 to 64 bytes | 46,100 and 184,400 | 0 |
| Size expressions | 5,000,000 | 42,165: we refuse a numerator or denominator of 2^128 or more, dynamic-ssz computes on |

The seeds of the first row are 2001 to 2060, 3001 to 3130 and 5001 to 5083, each `run.sh SEED 100 300`. Sets of features that dynamic-ssz can't state, such as a list of capacity 0, are not drawn.

[plant.sh](diff/plant.sh) puts one bug at a time in our library to see whether the comparison notices. All eight are caught:

| Planted bug | What shows it, in one batch |
|---|---|
| Bit vector padding ignored | 32 disagreements |
| First offset not checked | The library panics |
| A bit list may hold one bit too many | The library panics |
| Sizes round down | 224 disagreements |
| A negative zero is a big integer | 4 disagreements |
| A missing constant is no fallback | 14 sizes that don't resolve |
| Progressive trees grow twofold | 104 disagreements |
| A view takes fields in the order of the data | 106 disagreements |

A ninth, a list that may hold one item too many, changed nothing, because the decoder checks that limit in two places.

## Where they differ by design

| Input | rattle-ssz | dynamic-ssz | The specification |
|---|---|---|---|
| `List[uint64, 0]`, bytes `04000000 0100000000000000` in a container | Refused | Accepted, as `ssz-max:"0"` means no limit | Refused. dynamic-ssz's pull request #313 adds a tag for it |
| A compatible union of `uint8` and `uint16` | The type is refused | Accepted: compatibility is left to the author, and its tests list it | The type is illegal (EIP-8016) |
| `prove(1)` | None | The root, with no siblings | Not a proof of anything; EthLib refuses it |

## Timings

### Our structs are faster at every block and state

Against dynamic-ssz's generated code, our structs take 0.12 to 0.54 of its time to decode, 0.16 to 0.64 to encode and 0.66 to 0.95 to hash. Roots of blocks are the closest: over its main branch they take 0.91 to 0.97. Our packed record ties with it on them. Our structs have no Deneb block of the minimal preset, because the fixture has an older blob limit. The site shows another run, so its ratios differ a little from these.

**Decode**: median time, then our structs over its generated code v1.4.0, median and quartiles of the 8 rounds.

| Input | Our structs | Its generated code | Its main | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 959 ns | 4.69 µs | 4.67 µs | 13.4 µs | 0.21 (0.20 to 0.22) |
| Gloas block 1, 11 kB | 1.37 µs | 7.01 µs | 7.31 µs | 20.7 µs | 0.20 (0.19 to 0.22) |
| Gloas block 4, 11 kB | 1.26 µs | 6.73 µs | 7.68 µs | 20.5 µs | 0.19 (0.18 to 0.19) |
| Gloas state, 3 MB | 210 µs | 379 µs | 400 µs | 434 µs | 0.54 (0.52 to 0.56) |
| Gloas state, 17 MB | 1.34 ms | 11.8 ms | 11.8 ms | 34.8 ms | 0.12 (0.11 to 0.12) |
| Deneb block, mainnet, 130 kB | 12.2 µs | 66.4 µs | 66.5 µs | 159 µs | 0.19 (0.18 to 0.19) |
| Deneb state, mainnet, 17 MB | 1.29 ms | 6.58 ms | 5.95 ms | 25.1 ms | 0.20 (0.19 to 0.22) |
| Deneb state, minimal, 14 MB | 1.07 ms | 6 ms | 5.6 ms | 22.3 ms | 0.18 (0.17 to 0.20) |
| Both Deneb states, two presets | 2.44 ms | 10.4 ms | 10.2 ms | 44 ms | 0.24 (0.23 to 0.25) |

**Encode**: median time, then our structs over its generated code v1.4.0, median and quartiles of the 8 rounds.

| Input | Our structs | Its generated code | Its main | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 312 ns | 1.91 µs | 1.93 µs | 6.83 µs | 0.16 (0.16 to 0.17) |
| Gloas block 1, 11 kB | 526 ns | 2.21 µs | 2.19 µs | 10.7 µs | 0.23 (0.22 to 0.25) |
| Gloas block 4, 11 kB | 512 ns | 2.23 µs | 2.14 µs | 9.75 µs | 0.22 (0.21 to 0.23) |
| Gloas state, 3 MB | 240 µs | 373 µs | 375 µs | 396 µs | 0.64 (0.62 to 0.67) |
| Gloas state, 17 MB | 1.32 ms | 3.99 ms | 4 ms | 17.1 ms | 0.33 (0.30 to 0.34) |
| Deneb block, mainnet, 130 kB | 6.79 µs | 21.6 µs | 21.2 µs | 67.4 µs | 0.31 (0.30 to 0.33) |
| Deneb state, mainnet, 17 MB | 1.28 ms | 3.45 ms | 3.62 ms | 14.2 ms | 0.37 (0.34 to 0.38) |
| Deneb state, minimal, 14 MB | 1.08 ms | 2.69 ms | 2.67 ms | 12.1 ms | 0.40 (0.37 to 0.41) |
| Both Deneb states, two presets | 2.42 ms | 6.59 ms | 6.67 ms | 26.5 ms | 0.35 (0.35 to 0.37) |

**Root**: median time, then our structs over its generated code v1.4.0, median and quartiles of the 8 rounds.

| Input | Our structs | Its generated code | Its main | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 34.3 µs | 36.1 µs | 35.9 µs | 42.9 µs | 0.93 (0.93 to 0.98) |
| Gloas block 1, 11 kB | 50.3 µs | 53.6 µs | 55.1 µs | 65.2 µs | 0.94 (0.93 to 0.95) |
| Gloas block 4, 11 kB | 50.1 µs | 53.6 µs | 55.7 µs | 63.3 µs | 0.95 (0.90 to 0.97) |
| Gloas state, 3 MB | 5.46 ms | 6.7 ms | 6.66 ms | 6.35 ms | 0.81 (0.79 to 0.86) |
| Gloas state, 17 MB | 50.3 ms | 76.7 ms | 71.1 ms | 88.1 ms | 0.67 (0.65 to 0.67) |
| Deneb block, mainnet, 130 kB | 583 µs | 652 µs | 601 µs | 717 µs | 0.90 (0.87 to 0.92) |
| Deneb state, mainnet, 17 MB | 49 ms | 72.7 ms | 70.8 ms | 84.3 ms | 0.66 (0.65 to 0.67) |
| Deneb state, minimal, 14 MB | 43.6 ms | 66 ms | 63.4 ms | 77.5 ms | 0.66 (0.65 to 0.67) |
| Both Deneb states, two presets | 91.7 ms | 137 ms | 134 ms | 160 ms | 0.67 (0.65 to 0.67) |

Our packed record, whose schema is chosen at run time, has rows of its own. Its unpacking and encoding are other work than decoding to a struct, so only the root has a ratio.

| Input | Unpack | Encode | Root | Its root | Root, ours over dynamic-ssz | Over its main |
|---|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 3.89 µs | 206 ns | 37.2 µs | 36.1 µs | 1.02 (1.00 to 1.03) | 1.02 (0.99 to 1.05) |
| Gloas block 1, 11 kB | 3.96 µs | 291 ns | 52.4 µs | 53.6 µs | 0.99 (0.96 to 1.01) | 0.96 (0.95 to 0.99) |
| Gloas block 4, 11 kB | 3.91 µs | 276 ns | 52.9 µs | 53.6 µs | 0.97 (0.94 to 1.01) | 0.95 (0.87 to 0.99) |
| Gloas state, 3 MB | 221 µs | 214 µs | 5.39 ms | 6.7 ms | 0.82 (0.77 to 0.84) | 0.80 (0.80 to 0.83) |
| Gloas state, 17 MB | 1.58 ms | 1.21 ms | 49.2 ms | 76.7 ms | 0.62 (0.61 to 0.66) | 0.68 (0.65 to 0.69) |
| Deneb block, mainnet, 130 kB | 9.61 µs | 5.47 µs | 604 µs | 652 µs | 0.92 (0.90 to 0.94) | 0.99 (0.97 to 1.02) |
| Deneb block, minimal | 9.89 µs | 5.39 µs | 595 µs | 639 µs | 0.93 (0.92 to 0.95) | 1.00 (0.98 to 1.02) |
| Deneb state, mainnet, 17 MB | 1.57 ms | 1.2 ms | 46.2 ms | 72.7 ms | 0.64 (0.63 to 0.64) | 0.67 (0.65 to 0.67) |
| Deneb state, minimal, 14 MB | 1.31 ms | 946 µs | 40.6 ms | 66 ms | 0.62 (0.61 to 0.63) | 0.64 (0.63 to 0.67) |
| Both Deneb blocks, two presets | 20.4 µs | 11.2 µs | 1.22 ms | 1.3 ms | 0.94 (0.91 to 0.95) | 1.02 (0.99 to 1.05) |
| Both Deneb states, two presets | 2.95 ms | 2.15 ms | 89.3 ms | 137 ms | 0.63 (0.62 to 0.66) | 0.67 (0.65 to 0.68) |

### dynamic-ssz is faster at trees, multiproofs, verifying and streaming

| Input | Work | Ours | Its generated code | Ours over dynamic-ssz |
|---|---|---|---|---|
| Deneb block, mainnet, 130 kB | Build a tree | 5.26 ms | 1.61 ms | 3.28 (3.19 to 3.33) |
| Deneb block, mainnet, 130 kB | One proof | 59 ns | 436 ns | 0.13 (0.13 to 0.14) |
| Deneb block, mainnet, 130 kB | A multiproof of 3 | 4.64 µs | 685 ns | 6.85 (6.74 to 7.05) |
| Deneb block, mainnet, 130 kB | Verify one | 3.33 µs | 958 ns | 3.49 (3.48 to 3.57) |
| Deneb block, mainnet, 130 kB | Verify a multiproof | 4.31 µs | 2.67 µs | 1.65 (1.62 to 1.67) |
| Gloas block 1, 11 kB | Build a tree | 550 µs | 129 µs | 4.26 (4.21 to 4.35) |
| Gloas block 1, 11 kB | One proof | 64 ns | 436 ns | 0.14 (0.14 to 0.15) |
| Gloas block 1, 11 kB | A multiproof of 3 | 5.22 µs | 674 ns | 7.69 (7.58 to 7.88) |
| Gloas block 1, 11 kB | Verify one | 3.91 µs | 1.07 µs | 3.71 (3.62 to 3.90) |
| Gloas block 1, 11 kB | Verify a multiproof | 4.69 µs | 2.81 µs | 1.65 (1.60 to 1.68) |
| Deneb state, minimal, 14 MB | Build a tree | 659 ms | 293 ms | 2.24 (2.02 to 2.47) |
| Deneb state, minimal, 14 MB | One proof | 915 ns | 2.95 µs | 0.31 (0.30 to 0.31) |
| Deneb state, minimal, 14 MB | A multiproof of 3 | 75.4 µs | 7.99 µs | 9.48 (9.04 to 9.95) |
| Deneb state, minimal, 14 MB | Verify one | 22.5 µs | 6.09 µs | 3.67 (3.64 to 3.72) |
| Deneb state, minimal, 14 MB | Verify a multiproof | 39.2 µs | 22 µs | 1.78 (1.71 to 1.86) |

Only a single proof is faster with us. Our proved code hashes one pair at a time without the processor's SHA instructions, about 0.47 µs a pair here where dynamic-ssz takes about 0.13 µs. With 7 to 46 siblings in these proofs, that explains the gap in verifying one. Building a tree also hashes pair by pair with us, and in batches with dynamic-ssz. Our `prove_many` hashes from the leaves to the root again to check itself, and its copies the hashes that the tree keeps.

| Input | Work | Ours | Its generated code | Its reflection |
|---|---|---|---|---|
| Deneb block, mainnet, 130 kB | Read, ours to a tree of values | 255 µs | 86.5 µs | 174 µs |
| Deneb block, mainnet, 130 kB | Write, ours from a tree of values | 2.99 ms | 17.1 µs | 75.5 µs |
| Gloas block 1, 11 kB | Read, ours to a tree of values | 46.6 µs | 9.81 µs | 22.5 µs |
| Gloas block 1, 11 kB | Write, ours from a tree of values | 77.1 µs | 2.93 µs | 10.2 µs |
| Deneb state, mainnet, 17 MB | Read, ours to a tree of values | 69.9 ms | 10.4 ms | 25 ms |
| Deneb state, mainnet, 17 MB | Write, ours from a tree of values | 54.1 ms | 3.05 ms | 10.7 ms |

Our streams read and write generic trees of values, and dynamic-ssz's work on structs. The two columns end with different things, so take the gap as what each library offers today.

### Two presets in one process

Both libraries hold mainnet and minimal side by side, and neither slows down: the rows of two presets above take about what their two parts take, or less. To make a new one:

| Type | Ours, resolve the schema | Its instance, generated code | Its instance, reflection |
|---|---|---|---|
| Deneb block | 4.48 µs | 22.6 µs | 219 µs |
| Deneb state | 3.39 µs | 30.2 µs | 133 µs |

### How they were taken

Every sample is one process on CPU 1 of a 16-core orb (Intel Xeon at 2.60 GHz with AVX-512 F, VBMI2, VNNI and VPOPCNTDQ), with no build and no other work on the machine. A round runs every contestant once, in an order that rotates, and there are 8 rounds. The batch in a process doubles until it takes a second. Each process checks bytes and root before it times, and its result after. [pair.py](bench/pair.py) runs the rounds and [summary.py](bench/summary.py) writes the medians, quartiles and ratios, each ratio taken within one round.

The contestants are dynamic-ssz v1.4.0 with generated code and with reflection, its main at `1f48646` with generated code (Go 1.26.4, [build.sh](bench/build.sh)), and rattle-ssz at `feb643e`, compiled by Rattle for AVX-512. The Deneb blocks and states are the fixtures of [pk910/ssz-benchmark](https://github.com/pk910/ssz-benchmark). The Gloas inputs are those of `docs/bench-final` on the branch `bench-final`.

Each row of [timings.csv](timings.csv) names its `kind` of work, and kinds are not to be compared with each other:

- `decode` builds a native value with every field: our structs, and dynamic-ssz's two ways.
- `packed unpack` checks the bytes against a schema chosen at run time and copies them, with no named fields. `packed encode` returns those bytes.
- `decode, tree of values` is our stream decoder, whose result is a generic tree of values, where dynamic-ssz fills a struct.
- `root`, `build a tree`, `prove` and `verify` do the same work in both libraries. A tree of ours comes from a tree of values and dynamic-ssz's from a struct.
- `new preset` makes a schema for the minimal preset from constants already read. Ours resolves the size expressions of one type. dynamic-ssz makes an instance and checks one type.

The rows `two-blocks` and `two-states` do the mainnet and then the minimal fixture in every iteration, in one process.
