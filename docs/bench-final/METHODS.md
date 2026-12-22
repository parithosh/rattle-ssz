> **INTERIM, not the final results.** The timings come from three rattle-ssz versions. See [INTERIM.md](INTERIM.md).

# Methods

The final clean run of every rattle-ssz benchmark, on a fresh Amp orb, at
site-draft 5e893fe (typed structs with generated proved hashing, the faster
encode, single-pair hashing, the hash plan, parity features and extended
types). It repeats the bench-clean campaign ([../bench-clean/METHODS.md](../bench-clean/METHODS.md))
and adds RoundTrip, the generated native structs and held-out Electra/Fulu
inputs. The medians are in [RESULTS.md](RESULTS.md), generated from the raw
CSVs by [summarize.py](summarize.py). The machine and versions are in
[env.txt](env.txt).

## What changed since bench-clean

- **Code**: site-draft 5e893fe instead of main 0212667. One bench binary per
  build (`bench/src/main.rs` at 5e893fe) serves every set: packed, native
  structs, the generic `Value` path, forks and held-out cases.
- **Builds**: main-portable on this orb; main-avx512 and all history
  binaries on the hub orb (see History).
- **Machine**: a smaller orb of the same CPU model, see below. Timing still
  uses one pinned logical CPU, but this orb has only one physical core.
- **Rust competitors**: branch `rust-competitors` c3eb1f4 (was 79929e15).
  The libraries and their pins are unchanged; c3eb1f4 adds a RoundTrip op to
  the shared harness and the held-out Electra, Fulu and Gloas cases to the
  libssz binary.
- **New sets**: `roundtrip.csv`, struct ops in `rattle-typed.csv`,
  `heldout.csv`, and paired runs in `second-machine/` (now on the same orb,
  the name is kept so tools/site reads it). History adds the five site-draft
  merges, in both builds.

## Machine and timing discipline

- One Amp orb (E2B, KVM guest), Intel Xeon @ 2.60 GHz, family 6 model 106
  (Ice Lake-SP), with avx512f, avx512_vbmi2, avx512_vnni, avx512_vpopcntdq
  and sha_ni. **2 vCPUs (one core, CPUs 0 and 1 are SMT siblings) and
  3.8 GB of memory**, against 16 vCPUs and 31 GB for bench-clean. Kernel
  6.1.190.
- Every timed process ran with `taskset -c 1`. Nothing else was scheduled
  on the orb while timing (no builds, no services besides the measurement
  script itself, Bazel servers shut down). All builds finished before the
  first timed run. CPU 0 still runs the kernel, the orb's agent and the
  measurement script. This orb has **2 vCPUs on one physical core**, so
  CPU 0 is CPU 1's SMT sibling and there are no other cores to absorb
  background work. Before the first timed run every process on the orb,
  including the agent's own tooling, was moved to CPU 0 with
  `taskset -a -p -c 0`, so only the timed process ran on CPU 1.
- No frequency control is available inside the guest (no cpufreq), and the
  host may run other tenants. The "spread" table in RESULTS.md lists every
  series whose (max - min) / median exceeds 10%.

## Samples

| set | file | samples | what one sample is |
|---|---|---|---|
| Go libraries | `go.csv` (from `go-raw/`) | 10 per case and op | one `go test -bench` result line (`-count=10`, default 1 s benchtime) |
| Rust libraries | `rust.csv` | 10 per library, flag variant, case and op | one process run: doubling loop until a batch takes at least 1 s; sample = batch time / iterations |
| rattle-ssz packed | `rattle.csv` | 10 per build, case and op | same doubling loop, one process run |
| RoundTrip | `roundtrip.csv` | 10 per library (Rust: per flag variant), build and case | same |
| rattle-ssz structs and Value path | `rattle-typed.csv` | 10 per build, case and op | same |
| held-out | `heldout.csv` | 10 per library, build, case and op | same |
| rattle-ssz forks | `rattle-forks.csv` | 10 per build, fork and op | same |
| rattle-ssz history | `rattle-history.csv` | 5 per commit, build, case and op | same |
| paired | `second-machine/*.raw` | 5 to 15 rounds | one process run per contestant per round, order rotated each round (`ab.py`) |

Each CSV row is `library,variant,case,op,sample_ns`; `*.raw` rows are
`name,case,op,round,ns`. The tables use the median.

## Kinds of work

Operations that do different work never share a column, and never count as each other's win. Every row in the CSVs has
a `kind` and a `how`, set by [kinds.py](kinds.py) alone; `summarize.py` refuses a file that disagrees with it.

| kind | what it does | who |
|---|---|---|
| `decode` | builds a native value with every field | our structs (`rattle-ssz`), libssz, dynamic-ssz, Lighthouse, Grandine, ssz_rs, the Go libraries |
| `check` | validates the bytes and builds nothing; no ratio against a decode | Silver's accept; our borrowed view when it exists |
| `packed unpack` | checks the bytes against a schema and keeps a copy, without named fields; its own rows, never a decode win | our packed record (`rattle-ssz-packed`) |
| `encode` | `how` says whether it writes every field, joins parts already encoded (Silver's blocks), or returns the bytes it kept (packed) | all |
| `root` | `how` says whether it hashes a decoded value, the packed record, or received bytes (Silver) | all |
| `check + root`, `decode + root`, `packed unpack + root`, `load + root` | end to end; the only rows compared across kinds, with the difference stated | all |
| `root after a change` | cached; never beside a full root | Silver |

The operation names in the CSVs stay those of the benchmarks (`Unmarshal`, `Marshal`, `HashTreeRoot`); the library and the kind tell the work apart.
Every library's decoded value gives the fixture's root, so none of them leaves a field out. Lighthouse and Grandine
keep public keys and signatures as bytes and start with empty caches.

Win counts use our structs. The packed record has its own count, for encode and root. Our structs cannot hold
block-minimal, whose fixture uses an older limit of 32 blob commitments, so those cells stay empty.

## What each operation times

Fixture bytes and expected roots for the Deneb cases come from
pk910/ssz-benchmark `res/` at fbd02026. Reading the file, validation and the
expected-root check happen before the timer starts. For blocks, every
library roots the BeaconBlock `message`, not the signed envelope, as the Go
suite does.

- **Unmarshal**: bytes to the library's value. Go: a fresh struct per
  iteration. Rust: the library's native Deneb type. rattle-ssz:
  `schema.unpack(&bytes) -> Packed`, a validated record that keeps fixed
  fields contiguous and splits out variable children; it is not a tree of
  native structs (see the struct ops below).
- **Marshal**: value to a new byte buffer (`Vec` / `[]byte`), every
  iteration. rattle-ssz: `packed.encode()`.
- **HashTreeRoot**: the root of a decoded value. Lighthouse and Grandine
  values cache roots inside themselves, so the Rust harness hashes a freshly
  decoded value on every call, with the clock stopped during that decode and
  the drop (`harness::measure_fresh`). ssz_rs, libssz, Lighthouse blocks and
  rattle-ssz keep no hash state between calls and use the plain loop. The Go
  suite reuses one decoded value; none of the Go libraries cache roots in it.
  rattle-ssz: `packed.hash_tree_root()` (for blocks,
  `packed.variable(0).hash_tree_root()`).
- **RoundTrip**: decode, root and re-encode in one loop iteration
  (rattle-ssz: `unpack`, root, `encode`; Rust: the harness's decode, root and
  encode). pk910/ssz-benchmark has no such benchmark, so there is no Go row.
  Lighthouse and Grandine roots inside RoundTrip are of the value just
  decoded in that iteration, so no cache survives.

### Native structs and the generic Value path

`Packed` is a validated record, not native structs. 5e893fe also generates
native Rust structs for Deneb, Electra, Fulu and Gloas blocks and states
(`ssz::structs`), with proved encode, decode and a generated plan of hashes
for the root. `rattle-typed.csv` times, from the same binary:

- **StructUnmarshal**: `<T>::ssz_decode(&bytes, minimal)` to
  `SignedBeaconBlock` / `BeaconState` (Deneb), or the fork's `BeaconBlock` /
  `BeaconState` for held-out cases.
- **StructMarshal**: `value.ssz_encode(minimal)`.
- **StructHashTreeRoot**: `value.hash_tree_root(minimal)` (for Deneb blocks,
  of `message`).
- **TypedUnmarshal / TypedMarshal / TypedHashTreeRoot / Expand**: the old
  generic path on the recursive `Value` (`schema.decode`, `schema.encode`,
  `schema.hash_tree_root`, `packed.expand()`), kept for reference.
- **Unmarshal / Marshal / HashTreeRoot**: the packed ops again, so the three
  paths come from one binary in one window.

The struct ops are the like-for-like comparison with the rivals' native
types. In `ab.py` runs, `ours-structs` is the same AVX-512 binary started
with `SSZ_STRUCTS=1`, which runs the struct ops under the suite's op names.

### Held-out Electra and Fulu inputs

consensus-specs `tests/mainnet/electra/ssz_static/{BeaconBlock,BeaconState}/ssz_random/case_0..4`,
snappy-decoded, with each case's root from `roots.yaml` as `-meta.json`
(archive sha256 5368ad5f…a14d4a, not committed). The code was never tuned on
them. The blocks are unsigned `BeaconBlock`s, so the root is of the whole
value. `fulu-block-N` cases run the same bytes as `electra-block-N`, decoded
with the Fulu block schema and struct (Fulu's block is byte-identical to
Electra's); libssz decodes them as `electra::BeaconBlock`, as its harness at
c3eb1f4 does. There are no Fulu state fixtures. Gloas held-out cases are not
run: libssz cannot decode Gloas at its pinned revision, and no Gloas
fixtures were supplied.

Compared: rattle-ssz packed and structs (AVX-512 build only) and libssz
`native` and `noavx`. `heldout.csv` has 10 samples per series;
`second-machine/heldout.txt` and `.raw` hold 5 paired rounds of `ab.py`
(AVX-512 build only), where each round runs every contestant once per case
and op in rotating order.

### Fork progression

`fork-<name>` cases (bench/src/main.rs): decode the Deneb mainnet state to a
`Value`, then build the fork's BeaconState (schemas from src/forks.rt) by
field name: fields whose names appear in Deneb keep their value, and new
fields take `Schema::default_value()`. Field names come from
consensus-specs v1.6.1, whose Gloas BeaconState matches src/forks.rt (43
fields). The state is encoded once before timing; the timed ops are the
packed Unmarshal, Marshal and HashTreeRoot. Only fork-deneb has an external
expected root (the fixture's); for the other forks the binary checks that
the packed root equals the recursive `schema.hash_tree_root(&value)`.

### History

Every commit of bench-clean's history (portable before 89935d8, which
introduced the AVX-512 build; both at 89935d8; AVX-512 after), then the
site-draft merges a460880, 226cb8a, bc0539e and 94def69 (AVX-512) and
5e893fe (both builds, the same binaries as the main sets). Each binary is
that commit's own `//bench:deneb`, 5 samples per case and op. Variants are
`build@commit`.

**Every rattle-ssz binary except main-portable was built on the hub orb**
(16 vCPUs, warm Bazel cache), with the same Rattle 3237c149 and prebuilt
compiler and checker, the same defines (`--define=processor=avx512` for
AVX-512, none for portable) and each commit's own `bench/src/main.rs`.
main-avx512 (5e893fe, sha256 56e36c4f…) comes from the hub's full gated
eval build, which checked every proof and passed `//:ssz_test`. The 2-vCPU
orb used here needed 45 to 80 minutes per build, so only main-portable was
built on it (its proofs and `//:ssz_test` passed here). Every binary's sha256
is in env.txt, and each validated the Deneb fixtures (exact bytes and root)
on this orb before timing, as every timed run does again; main-avx512 also
validated every held-out case on all three paths.

## Builds and flags

- **rattle-ssz**: Bazel `//bench:deneb` (`rattle_binary`, `o3`,
  `whole_program`), Rattle at 3237c149 with the prebuilt compiler and
  checker from the climb kit (`tools/climb/satellite.sh` steps 1 to 4 and
  the cache warm; the proxy and swarm steps were skipped). AVX-512 build:
  `--define=processor=avx512` (processor `x86-64-v4+vbmi2+vnni+vpopcntdq`,
  crate feature `avx512`). Portable build: no define (x86-64-v3, portable
  Rattle bodies of every `asm fn`). Both builds check every proof, and
  `bazel test //:ssz_test` passed in both builds before timing.
- **Rust competitors**: branch `rust-competitors` c3eb1f4,
  `bench/rust-competitors`: `cargo build --release --locked -p <lib>-bench`
  per library (no feature unification across libraries), profile
  `opt-level=3`, `lto="fat"`, `codegen-units=1`, rustc nightly-2026-08-15.
  Two flag sets, each built into its own target directory:
  `native` = `-C target-cpu=native`; `noavx` =
  `-C target-cpu=native -C target-feature=-avx`. Per library, case and op the
  faster median is kept; RESULTS.md records which won.
- **Go**: pk910/ssz-benchmark fbd02026, `scripts/run-benchmarks.sh` with
  `BENCH_CPUS=1 BENCH_COUNT=10`, Go 1.25.0 (`GOTOOLCHAIN=local`),
  `CGO_ENABLED=1`. Modules were downloaded and test binaries compiled once
  before the timed run.

## Correctness checks

- Go: every benchmark checks its root (or exact bytes for Marshal) after
  the loop and calls `b.Fatal` on a mismatch; a FAIL would appear in
  `go-raw/` and `run.log`.
- Rust and rattle-ssz: before timing, each process checks that decoding and
  re-encoding gives the exact fixture bytes and that the root equals the
  fixture's `htr`; after timing it checks the timed op's result again
  (Unmarshal: root of the decoded value; Marshal: bytes; HashTreeRoot: root;
  RoundTrip: both). The rattle-ssz binary checks all three paths (packed,
  `Value`, native structs) against the bytes and root before every run.
- `run.log` records any failed run, which produces no row; the count is on
  its last line.

## Reproducing

`measure.sh` is the timing script (phases `go rust rattle typed heldout
forks history ab`, in that order, all on CPU 1); `rust-build.sh` builds the
two Rust flag variants; `ab.py` is tools/climb/ab.py; `summarize.py` writes
`go.csv` and `RESULTS.md`. Paths in the scripts are the orb's
(`~/ssz-benchmark`, `~/rc` for the rust-competitors harness, `~/heldout`,
`~/bins` and `~/hist/bin` for rattle-ssz bench binaries built with Bazel at
each commit).

Run order: see run.log. To be written for the final binary.

## Caveats a reader should weigh

To be written for the final binary; until then see INTERIM.md.
