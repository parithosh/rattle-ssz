# rattle-ssz beside dynamic-ssz

We read [dynamic-ssz](https://github.com/pk910/dynamic-ssz) v1.4.0 and its main branch at `1f48646`, listed what it does, and ran both libraries on the same inputs. [features.csv](features.csv) has one row a feature, and [notes-for-dynamic-ssz.md](notes-for-dynamic-ssz.md) what its author may want to know.

## They agree on 14.3 million cases

[gen.py](diff/gen.py) draws random schemas as Go types with his tags and as our schemas. Testing is by swarm: each schema draws each feature with probability one half, and each kind of damage likewise, and every failure prints the chosen set. [run.sh](diff/run.sh) feeds each case to our library and to four paths through his: reflection, generated code, and the generated stream reader with and without a known size. It compares verdict, value, bytes and root.

| What | Compared | Differ |
|---|---|---|
| Valid values and damaged bytes, over 27,300 schemas | 14,335,500 cases (9,209,207 damaged), 57,342,000 runs | 0 |
| The same value through another view of its type | 4,629,368 | 0 |
| Types that contain themselves | 100,000 cases, 400,000 runs | 0 |
| Single proofs and multiproofs, 26,089 of them with overlapping indices | 46,100 of each | 0, save that `prove` refuses the root |
| The same proofs damaged | 39,036 of each | 0 |
| Roots under another hash, and over chunks of 32 to 64 bytes | 46,100 and 184,400 | 0 |
| Size expressions | 5,000,000 | 42,165: we refuse a numerator or denominator of 2^128 or more, he computes on |

The seeds of the first row are 2001 to 2060, 3001 to 3130 and 5001 to 5083, each `run.sh SEED 100 300`. Sets of features that he can't state, such as a list of capacity 0, are not drawn.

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
| `List[uint64, 0]`, bytes `04000000 0100000000000000` in a container | Refused | Accepted, as `ssz-max:"0"` means no limit | Refused. His pull request #313 adds a tag for it |
| A compatible union of `uint8` and `uint16` | The type is refused | Accepted: compatibility is left to the author, and his tests list it | The type is illegal (EIP-8016) |
| `prove(1)` | None | The root, with no siblings | Not a proof of anything; EthLib refuses it |
