# Fuzzing rattle-ssz

These harnesses run the library's source with its contracts stripped, under plain `rustc`. The proofs cover
what the code computes. They exclude stack overflow, running out of memory and time, and they rest on our
reading of the specification, so the harnesses aim there: at second implementations, and at cost.

## Run them

They need `rustup toolchain install nightly-2026-08-15` and `cargo install cargo-fuzz`.

```sh
cd tools/fuzz
./strip.sh ssz                       # write the stripped library; again after each change to src/
cargo +nightly-2026-08-15 fuzz run --fuzz-dir . -O -s none --no-trace-compares schema -- -max_len=512 -len_control=0
cargo run --profile cost --example cost          # time, heap and stack as hostile input doubles
```

`SMALL=1 ./strip.sh ssz` shrinks two size thresholds in the library, so that small inputs reach the code for inputs
over 1 MiB and trees over 4,096 hashes. Fuzz both builds.

The library is safe Rust, so `-s none` loses nothing and runs about five times faster than AddressSanitizer.

| Target | What it compares |
| --- | --- |
| `schema` | random types, values and wire bytes through every path, against the model in `src/model.rs` |
| `consensus` | Deneb, Electra and Fulu blocks and states, and the example types: schema paths, native structs, [libssz](https://github.com/lambdaclass/libssz) `054c12e` and the model |
| `extras` | expressions, presets and configs, extended types, and views, each against a second implementation |
| `proofs` | generalized indices, and proofs and multiproofs that no tree has to have made |
| `hostile` | wire bytes of up to 64 KiB that repeat a pattern, under a budget of heap and a 512 KiB stack |

The model is written from simple-serialize.md, EIP-7495, EIP-7916 and EIP-8016, and shares no code with the
library. It reproduced the 384 serialization vectors of ssz-specs v0.2.0 when it was written. Gloas is left out while its types change.

`dynssz/` compares random types without unions, extended types included, with
[dynamic-ssz](https://github.com/pk910/dynamic-ssz) `1f48646`:

```sh
cargo run --release --example export -- 20000 1 | (cd dynssz && go run .)
```

Keep it to about 20,000 cases a run: Go never frees the types it builds.

## Read a failure

A panic names an invariant, such as `INVARIANT PACK-ROOT violated`, then the feature set, the type and the wire
bytes. The first four bytes of an input switch each feature on or off (`features!` in `src/generate.rs`), so a
random input has each with even odds. An abort, such as a stack overflow or a failed allocation, prints no case:
rerun the input with `SSZ_FUZZ_TRACE=1`. `cargo fuzz tmin` minimizes an input.

| Invariants | What holds |
| --- | --- |
| `TYPE-*` | an illegal type is refused by every entry point |
| `DEC-*`, `ENC-*` | the verdict, value and bytes of `decode`, `encode` and `encoded_size` are the model's |
| `ROOT-*`, `DEFAULT`, `IS-ZERO` | so are roots and defaults |
| `PACK-*` | `unpack` and `prepare` agree with `decode` on the verdict, the error, the bytes, the value and the root, through both hash kernels |
| `STREAM-*` | the streaming coders agree with `decode` and `encode` for any chunks |
| `NODE-*`, `PROOF-*`, `MULTI-*`, `HELPERS`, `GINDEX-*` | nodes, proofs and indices are the specification's, and a changed proof fails |
| `HASH-*` | the same under a hash other than SHA-256 |
| `JSON-*` | documents are the specification's, and read back only as written |
| `TYPED-*` | `Rooted::set` leaves the tree of the changed value |
| `REF-*`, `NATIVE-*` | libssz and the native structs agree with the model |
| `EXPR-*`, `PRESET-*`, `EXT-*`, `VIEW-*` | expressions, presets, extended types and views agree with the second implementation |
| `HEAP-*` | heap stays within the budgets in `src/hostile.rs`, which are ours: the library states none |

## Check the harnesses

`./plant.sh` plants 22 bugs in the stripped library, one at a time, and checks that the right target reports each
as the invariant expected. Run it after changing a harness or the generator.

## Run them on ffuzz.ai

`./pack.sh OUT.tar.zst` writes a project in OSS-Fuzz's layout, with vendored dependencies and the minimized corpora.
[ffuzz.ai](https://ffuzz.ai) builds it as an upload:

```sh
curl -H "Authorization: Bearer $FFUZZ_API_KEY" -H 'Content-Type: application/zstd' \
    --data-binary @OUT.tar.zst 'https://ffuzz.ai/v1/uploads?name=rattle-ssz'
```

Ask `POST /v1/quotes` for the most a run can cost before `POST /v1/runs`. Uploads under one name share a corpus.
