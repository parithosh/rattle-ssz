# rattle-ssz beside dynamic-ssz

We read [dynamic-ssz](https://github.com/pk910/dynamic-ssz) v1.5.0, listed what it does, and ran both libraries on the same inputs. [features.csv](features.csv) has one row a feature, and [notes-for-dynamic-ssz.md](notes-for-dynamic-ssz.md) what its author may want to know.

## They agree on 15.6 million cases

The table is of the first run, against dynamic-ssz's main branch at `1f48646`, shortly before v1.5.0. We repeated its first row against v1.5.0 with new seeds: 1,248,900 cases over 2,400 schemas, 802,817 of them damaged, again with no difference.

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

The seeds of the first row are 2001 to 2060, 3001 to 3130 and 5001 to 5083, and against v1.5.0 7001 to 7024, each `run.sh SEED 100 300`. Lists of capacity 0, which dynamic-ssz could not state before v1.5.0, are not drawn.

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
| `List[uint64, 0]`, bytes `04000000 0100000000000000` in a container | Refused | Refused with `ssz-max:"empty"`, new in v1.5.0. Accepted with `ssz-max:"0"`, which means no limit | Refused |
| A compatible union of `uint8` and `uint16` | The type is refused | Accepted: compatibility is left to the author, and its tests list it | The type is illegal (EIP-8016) |
| `prove(1)` | None | The root, with no siblings | Not a proof of anything; EthLib refuses it |

## Timings

### Our structs are faster at every block and state

Against dynamic-ssz's generated code, our structs take 0.08 to 0.44 of its time to decode, 0.15 to 0.55 to encode and 0.60 to 0.90 to hash. Our structs have no Deneb block of the minimal preset, because the fixture has an older blob limit.

The three tables give median times, and in the last column our structs over its generated code v1.5.0, median and quartiles of the 8 rounds. The column v1.4.0 is that version's generated code.

**Decode**

| Input | Our structs | Its generated code | v1.4.0 | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 547 ns | 6.46 µs | 6.01 µs | 17.8 µs | 0.09 (0.08 to 0.09) |
| Gloas block 1, 11 kB | 752 ns | 9.02 µs | 8.88 µs | 27.8 µs | 0.08 (0.08 to 0.09) |
| Gloas block 4, 11 kB | 734 ns | 8.74 µs | 8.29 µs | 25.6 µs | 0.08 (0.08 to 0.08) |
| Gloas state, 3 MB | 195 µs | 459 µs | 458 µs | 502 µs | 0.44 (0.40 to 0.49) |
| Gloas state, 17 MB | 2.81 ms | 15.6 ms | 14.1 ms | 41 ms | 0.20 (0.18 to 0.20) |
| Deneb block, mainnet, 130 kB | 8.86 µs | 89.5 µs | 86.2 µs | 212 µs | 0.10 (0.10 to 0.10) |
| Deneb state, mainnet, 17 MB | 3.1 ms | 10.1 ms | 10.2 ms | 27.6 ms | 0.29 (0.28 to 0.31) |
| Deneb state, minimal, 14 MB | 1.97 ms | 8.28 ms | 8.01 ms | 26.4 ms | 0.24 (0.23 to 0.26) |

**Encode**

| Input | Our structs | Its generated code | v1.4.0 | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 358 ns | 2.26 µs | 2.24 µs | 8.85 µs | 0.15 (0.15 to 0.17) |
| Gloas block 1, 11 kB | 536 ns | 2.73 µs | 2.69 µs | 13.1 µs | 0.20 (0.19 to 0.20) |
| Gloas block 4, 11 kB | 484 ns | 2.6 µs | 2.56 µs | 12.3 µs | 0.19 (0.18 to 0.20) |
| Gloas state, 3 MB | 220 µs | 407 µs | 405 µs | 480 µs | 0.55 (0.51 to 0.57) |
| Gloas state, 17 MB | 2.57 ms | 7.69 ms | 7.54 ms | 21 ms | 0.33 (0.32 to 0.36) |
| Deneb block, mainnet, 130 kB | 7.38 µs | 24.6 µs | 24.9 µs | 89 µs | 0.30 (0.29 to 0.30) |
| Deneb state, mainnet, 17 MB | 2.73 ms | 6.41 ms | 6.32 ms | 18 ms | 0.43 (0.42 to 0.43) |
| Deneb state, minimal, 14 MB | 1.78 ms | 4.96 ms | 4.99 ms | 17.4 ms | 0.36 (0.32 to 0.37) |

**Root**

| Input | Our structs | Its generated code | v1.4.0 | Its reflection | Ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 38.9 µs | 44.1 µs | 43.6 µs | 49.7 µs | 0.87 (0.87 to 0.89) |
| Gloas block 1, 11 kB | 56.5 µs | 68.7 µs | 67.8 µs | 77.8 µs | 0.83 (0.81 to 0.85) |
| Gloas block 4, 11 kB | 53.1 µs | 64.6 µs | 63.6 µs | 72.8 µs | 0.83 (0.81 to 0.83) |
| Gloas state, 3 MB | 5.87 ms | 8.06 ms | 8.95 ms | 7.59 ms | 0.72 (0.70 to 0.73) |
| Gloas state, 17 MB | 58.5 ms | 87.4 ms | 90.3 ms | 98.2 ms | 0.65 (0.64 to 0.67) |
| Deneb block, mainnet, 130 kB | 673 µs | 753 µs | 782 µs | 808 µs | 0.90 (0.86 to 0.91) |
| Deneb state, mainnet, 17 MB | 54 ms | 87 ms | 86.6 ms | 93.6 ms | 0.62 (0.61 to 0.64) |
| Deneb state, minimal, 14 MB | 47.4 ms | 80.3 ms | 79.2 ms | 88.3 ms | 0.60 (0.58 to 0.60) |

Our packed record, whose schema is chosen at run time, has rows of its own. Its unpacking and encoding are other work than decoding to a struct, so only the root has a ratio.

| Input | Unpack | Encode | Root | Its root | Root, ours over dynamic-ssz |
|---|---|---|---|---|---|
| Gloas block 0, 7 kB | 4.41 µs | 266 ns | 40.9 µs | 44.1 µs | 0.94 (0.92 to 0.96) |
| Gloas block 1, 11 kB | 4.38 µs | 350 ns | 59.3 µs | 68.7 µs | 0.87 (0.84 to 0.90) |
| Gloas block 4, 11 kB | 4.14 µs | 328 ns | 57.4 µs | 64.6 µs | 0.89 (0.88 to 0.92) |
| Gloas state, 3 MB | 199 µs | 188 µs | 5.94 ms | 8.06 ms | 0.72 (0.70 to 0.74) |
| Gloas state, 17 MB | 2.95 ms | 3.06 ms | 58.7 ms | 87.4 ms | 0.65 (0.64 to 0.68) |
| Deneb block, mainnet, 130 kB | 10.8 µs | 5.87 µs | 691 µs | 753 µs | 0.92 (0.91 to 0.94) |
| Deneb block, minimal | 11 µs | 5.73 µs | 687 µs | 743 µs | 0.92 (0.91 to 0.93) |
| Deneb state, mainnet, 17 MB | 3.74 ms | 2.97 ms | 55.8 ms | 87 ms | 0.64 (0.63 to 0.66) |
| Deneb state, minimal, 14 MB | 2.2 ms | 2.04 ms | 49.5 ms | 80.3 ms | 0.62 (0.59 to 0.65) |

### We build trees faster, and dynamic-ssz is faster at multiproofs and verifying

| Input | Work | Ours | Its generated code | Ours over dynamic-ssz |
|---|---|---|---|---|
| Deneb block, mainnet, 130 kB | Build a tree | 842 µs | 2.11 ms | 0.40 (0.39 to 0.40) |
| Deneb block, mainnet, 130 kB | One proof | 98 ns | 598 ns | 0.17 (0.16 to 0.17) |
| Deneb block, mainnet, 130 kB | A multiproof of 3 | 5.31 µs | 938 ns | 5.67 (5.51 to 5.86) |
| Deneb block, mainnet, 130 kB | Verify one | 3.75 µs | 1.06 µs | 3.52 (3.49 to 3.53) |
| Deneb block, mainnet, 130 kB | Verify a multiproof | 4.57 µs | 3.67 µs | 1.24 (1.20 to 1.28) |
| Gloas block 1, 11 kB | Build a tree | 76.5 µs | 165 µs | 0.46 (0.46 to 0.47) |
| Gloas block 1, 11 kB | One proof | 114 ns | 576 ns | 0.20 (0.19 to 0.21) |
| Gloas block 1, 11 kB | A multiproof of 3 | 6.1 µs | 912 ns | 6.94 (6.79 to 7.12) |
| Gloas block 1, 11 kB | Verify one | 4.38 µs | 1.22 µs | 3.61 (3.52 to 3.82) |
| Gloas block 1, 11 kB | Verify a multiproof | 5.06 µs | 4.11 µs | 1.23 (1.22 to 1.27) |
| Deneb state, minimal, 14 MB | Build a tree | 89.3 ms | 276 ms | 0.32 (0.32 to 0.33) |
| Deneb state, minimal, 14 MB | One proof | 846 ns | 3.53 µs | 0.24 (0.23 to 0.24) |
| Deneb state, minimal, 14 MB | A multiproof of 3 | 79.2 µs | 10.2 µs | 7.79 (7.62 to 7.97) |
| Deneb state, minimal, 14 MB | Verify one | 25 µs | 6.94 µs | 3.60 (3.57 to 3.65) |
| Deneb state, minimal, 14 MB | Verify a multiproof | 40.7 µs | 28.8 µs | 1.41 (1.36 to 1.42) |

Building a tree and making a single proof are faster with us. A tree goes into one table, whose rows we hash sixteen pairs at a time, and a node that repeats from one item to the next is hashed once. At `f7a950d` the same trees took 6.16 ms, 615 µs and 758 ms, 7 to 8.5 times as long. A single proof got slower: it took 59, 64 and 599 ns then.

We put five bugs in the code that builds the tree, one at a time, and the checker refuses each:

| Planted bug | Where the proof breaks |
|---|---|
| A reused row may have another right child | `is_pair` |
| A pair with the same hash is taken for a leaf | `is_leaf` |
| Any two halves of one length share their nodes | `same` |
| The two children are hashed in the wrong order | `settle` |
| The subtrees of a progressive list grow sixteenfold | `progressive` |

Our proved code hashes one pair at a time without the processor's SHA instructions, about 0.55 µs a pair here where dynamic-ssz takes about 0.15 µs. With 7 to 46 siblings in these proofs, that explains the gap in verifying one. Our `prove_many` hashes from the leaves to the root again to check itself, and its copies the hashes that the tree keeps.

### Our structs and packed records stream faster, our value trees slower

| Input | Work | Our structs | Ours over its generated code | Our packed records | Our value trees | Its generated code | Its reflection |
|---|---|---|---|---|---|---|---|
| Deneb block, mainnet, 130 kB | Read | 12.6 µs | 0.12 (0.12 to 0.12) | 9.73 µs | 282 µs | 106 µs | 211 µs |
| Gloas block 1, 11 kB | Read | 916 ns | 0.09 (0.09 to 0.09) | 3.14 µs | 54.1 µs | 10.5 µs | 28.7 µs |
| Deneb state, mainnet, 17 MB | Read | 6.72 ms | 0.45 (0.43 to 0.47) | 4.07 ms | 75.7 ms | 14.9 ms | 29.9 ms |
| Gloas state, 17 MB | Read | 7.08 ms | 0.39 (0.37 to 0.39) | 4.26 ms | 86 ms | 18.4 ms | 42 ms |
| Deneb block, mainnet, 130 kB | Write | 11.7 µs | 0.54 (0.53 to 0.55) | 10.1 µs | 420 µs | 21.5 µs | 87.6 µs |
| Gloas block 1, 11 kB | Write | 716 ns | 0.24 (0.23 to 0.24) | 460 ns | 69 µs | 2.99 µs | 12.1 µs |
| Deneb state, mainnet, 17 MB | Write | 4.03 ms | 0.69 (0.68 to 0.73) | 2.1 ms | 59.9 ms | 5.72 ms | 15.2 ms |
| Gloas state, 17 MB | Write | 4.26 ms | 0.71 (0.69 to 0.73) | 2.31 ms | 67.8 ms | 6.01 ms | 17.5 ms |

The source holds the bytes in memory behind an interface and says how many there are. Both libraries write to a buffer in memory that every write reuses, so both copy the encoding once more. A packed record is what `unpack` gives for a schema known only at run time: checked, with its bytes kept and no named fields. The column of value trees reads to a generic tree of values and writes from one. dynamic-ssz fills a struct in both its columns, and its reflection is from the run of 29 December.

We put six bugs in the streaming code, one at a time, to see whether the checker notices. It refuses all six and accepts the code without them:

| Planted bug | Where the proof breaks |
|---|---|
| The buffer is emptied without reaching the sink | `flush` |
| Offsets of a container may go backwards | `gaps` |
| The last part is taken too long | `gaps` |
| A list may be longer than its limit | `pull_list` |
| A source that ends early passes for a whole one | `fetch` of `&[u8]` |
| Two parts of a block body are written in the wrong order | The writer of `BeaconBlockBody` |

The same for the packed streams, and for the check in front of a tree:

| Planted bug | Where the proof breaks |
|---|---|
| A long field goes out before the bytes in front of it | `give` |
| Each offset is the first one | `send` |
| Only half of the bytes are taken from the source | `Prepared::unpack_from` |
| A tree is built for a value of another type | `Schema::tree` |

### Two presets in one process

Both libraries hold mainnet and minimal side by side, and neither slows down: in the rows `two-blocks` and `two-states` each takes about what the two parts take alone, or less. These rows and the table below are from an earlier run, of our `feb643e` against v1.4.0. To make a new preset:

| Type | Ours, resolve the schema | Its instance, generated code | Its instance, reflection |
|---|---|---|---|
| Deneb block | 4.48 µs | 22.6 µs | 219 µs |
| Deneb state | 3.39 µs | 30.2 µs | 133 µs |

### How they were taken

Every sample is one process on CPU 1 of a 16-core orb (Intel Xeon at 2.60 GHz with AVX-512 F, VBMI2, VNNI and VPOPCNTDQ), with no build and no other work on the machine. A round runs every contestant once, in an order that rotates, and there are 8 rounds. The batch in a process doubles until it takes a second. Each process checks bytes and root before it times, and its result after. [pair.py](bench/pair.py) runs the rounds and [summary.py](bench/summary.py) writes the medians, quartiles and ratios, each ratio taken within one round.

The contestants are dynamic-ssz v1.5.0 with generated code and with reflection, v1.4.0 with generated code (Go 1.26.4, [build.sh](bench/build.sh)), and rattle-ssz at `f7a950d`, compiled by Rattle for AVX-512. The trees, proofs and streams are from a later run of the same kind, on 1 January 2027, with rattle-ssz at `173f3b3`. The Deneb blocks and states are the fixtures of [pk910/ssz-benchmark](https://github.com/pk910/ssz-benchmark). The Gloas inputs are those of `docs/bench-final` on the branch `bench-final`.

Each row of [timings.csv](timings.csv) names its `kind` of work, and kinds are not to be compared with each other:

- `decode` builds a native value with every field: our structs, and dynamic-ssz's two ways.
- `packed unpack` checks the bytes against a schema chosen at run time and copies them, with no named fields. `packed encode` returns those bytes.
- `stream decode` and `stream encode` read and write a struct through a stream. `stream decode, tree of values` is our stream decoder for run-time schemas, whose result is a generic tree of values. `stream decode, packed` gives a packed record, and `stream encode, packed` writes one.
- `root`, `build a tree`, `prove` and `verify` do the same work in both libraries. A tree of ours comes from a tree of values and dynamic-ssz's from a struct.
- `new preset` makes a schema for the minimal preset from constants already read. Ours resolves the size expressions of one type. dynamic-ssz makes an instance and checks one type.

The rows `two-blocks` and `two-states` do the mainnet and then the minimal fixture in every iteration, in one process.
