# Methods

The final clean benchmark of rattle-ssz at commit 33277dc, on one Amp orb, beside
the Go and Rust SSZ libraries, dynamic-ssz and Silver. It extends the bench-clean
campaign ([../bench-clean/METHODS.md](../bench-clean/METHODS.md)). The medians
are in [RESULTS.md](RESULTS.md), which [summarize.py](summarize.py) generates from
the raw CSVs. The machine and versions are in [env.txt](env.txt).

Differences below about 10% are decided by the paired rounds (`second-machine/pairs-*.csv`),
never by medians from different hours: the machine's speed drifts by up to that much.

## What changed since bench-clean

- **Code**: 33277dc instead of main 0212667. One binary per build serves every
  set. Its bench program includes `bench-after-root.patch`, which adds the
  operations of the `afterroot` phase.
- **Main contestant**: our native structs (`rattle-ssz`). bench-clean timed the
  packed record under that name; it is now `rattle-ssz-packed`, with its own tables.
- **Machine**: a smaller orb of the same CPU model, see below.
- **Rust competitors**: branch `rust-competitors` c3eb1f4 (was 79929e15), with the
  same library pins. It adds RoundTrip and the held-out cases.
- **New sets**: paired rounds for every close comparison, held-out Electra and Fulu
  inputs, the official Gloas v1.7.0 inputs, Silver, large states right after a root,
  and history up to 0ebda3d.

## Machine and timing discipline

- One Amp orb (E2B, KVM guest), Intel Xeon @ 2.60 GHz, family 6 model 106
  (Ice Lake-SP), with avx512f, avx512_vbmi2, avx512_vnni, avx512_vpopcntdq
  and sha_ni. **2 vCPUs (one core, CPUs 0 and 1 are SMT siblings) and
  3.8 GB of memory**, against 16 vCPUs and 31 GB for bench-clean. Kernel
  6.1.190.
- Every timed process ran with `taskset -c 1`. Nothing else was scheduled
  on the orb while timing (no builds, no services besides the measurement
  script itself, Bazel servers shut down). No build ran while
  anything was timed. CPU 0 still runs the kernel, the orb's agent and the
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
| Go libraries | `go.csv` (from `go-raw/`) | 10 per case and op | one `go test -bench` result line (`-count=10`, 1 s benchtime) |
| Rust libraries | `rust.csv` | 10 per library, flag variant, case and op | one process: the batch doubles until it takes at least 1 s; sample = batch time / calls |
| rattle-ssz | `rattle.csv` | 10 per path, build, case and op | same |
| RoundTrip | `roundtrip.csv` | 10 per library, build and case | same |
| the old generic path | `rattle-typed.csv` | 10 per build, case and op | same |
| held-out | `heldout.csv` | 10 per library, build, case and op | same |
| forks | `rattle-forks.csv` | 10 per path, build, fork and op | same |
| history | `rattle-history.csv` (packed), `rattle-history-structs.csv` | 5 per commit, build, case and op | same |
| paired rounds | `second-machine/pairs-{deneb,heldout,gloas,silver}.csv` | 12 rounds, 8 for states | one process per contestant and op in each round, in rotating order |
| after a root | `second-machine/pairs-afterroot.csv` | 12 rounds | one process; the median of 40 calls, each timed alone |

Because the batch doubles, the reported batch always follows about as many calls of the same
operation, so every contestant is warmed up on it. The rows have the columns `library`, `variant`,
`case`, `op`, `sample_ns`, `kind` and `how`; paired rows add `round`.

A paired ratio is ours over the rival's in the same round. RESULTS.md gives its median and
quartiles. "Tie" means that the quartiles include 1. The rival is the faster of libssz's two
builds for that case and operation.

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

- **Unmarshal**: bytes to the library's value. Go: a fresh struct per iteration. Rust: the library's
  native type. rattle-ssz structs: `<T>::ssz_decode(&bytes, minimal)`. Packed: `schema.unpack(&bytes)`,
  which validates and keeps a copy of the bytes; it builds no native struct.
- **Marshal**: value to a new byte buffer in every call. Structs: `value.ssz_encode(minimal)`.
  Packed: `packed.encode()`, which returns the bytes it kept.
- **HashTreeRoot**: the root of a decoded value. Lighthouse and Grandine
  values cache roots inside themselves, so the Rust harness hashes a freshly
  decoded value on every call, with the clock stopped during that decode and
  the drop (`harness::measure_fresh`). ssz_rs, libssz, Lighthouse blocks and
  rattle-ssz keep no hash state between calls and use the plain loop. The Go
  suite reuses one decoded value; none of the Go libraries cache roots in it.
  Structs: `value.hash_tree_root(minimal)`. Packed: `packed.hash_tree_root()`.
- **RoundTrip**: decode, root and re-encode in one loop iteration
  (rattle-ssz: `unpack`, root, `encode`; Rust: the harness's decode, root and
  encode). pk910/ssz-benchmark has no such benchmark, so there is no Go row.
  Lighthouse and Grandine roots inside RoundTrip are of the value just
  decoded in that iteration, so no cache survives.

### Native structs, the packed record and the generic path

One binary holds all three. The structs are the like-for-like comparison with the rivals' native
types. In `rattle.csv`, `heldout.csv` and `rattle-forks.csv` they are `rattle-ssz`, run through the
operations `StructUnmarshal`, `StructMarshal` and `StructHashTreeRoot`, or with `SSZ_STRUCTS=1`.
`rattle-typed.csv` keeps the old recursive `Value` path for reference
(`TypedUnmarshal`, `TypedMarshal`, `TypedHashTreeRoot`, `Expand`).

### Held-out and official inputs

- **Electra and Fulu**: consensus-specs `ssz_static` mainnet `ssz_random` cases 0 to 4, with each
  case's root from `roots.yaml` (archive sha256 5368ad5f…a14d4a, not committed). The code was never
  tuned on them. `fulu-block-N` has the same bytes as `electra-block-N`, read with the Fulu type.
- **Gloas**: the ten official v1.7.0 `ssz_random` blocks and states, and `gloas-state-big`, the
  17 MB Deneb mainnet state carried into Gloas. libssz 054c12e and dynamic-ssz v1.4.0 both give every one of these roots.
- **Silver's set**: a live Fulu block, and Fulu and Gloas states with Silver's own `sanity` validators
  or 100,000 validators, because Silver decompresses every BLS key it loads and so needs valid ones.
  See [silver/README.md](silver/README.md).

### Large states right after a root

`pairs-afterroot.csv` times decode and encode of two large states with no root in between, and
directly after the root of another copy, as a client would. The root is off the clock.
libssz's plain native build takes about 10 s per root here, so its variant `native-codec` compiles
only the two hashing crates without AVX (`rust-after-root.patch`, `rustc-noavx-merkle.sh`).

### Fork progression

`fork-<name>` cases (bench/src/main.rs): decode the Deneb mainnet state to a
`Value`, then build the fork's BeaconState (schemas from src/forks.rt) by
field name: fields whose names appear in Deneb keep their value, and new
fields take `Schema::default_value()`. Field names come from
consensus-specs v1.7.0. The state is encoded once before timing; the timed
operations run on the structs and on the packed record. Only fork-deneb has an external
expected root (the fixture's); for the other forks the binary checks that
the packed root equals the recursive `schema.hash_tree_root(&value)`.

### History

Every commit of bench-clean's history, then a460880, 226cb8a, bc0539e, 94def69, 5e893fe, f80370a,
aafe555, bba4519, bc903aa and 0ebda3d, each with its own `//bench:deneb`, 5 samples per series.
Variants are `build@commit`. Structs exist from 94def69 on. Versions before bba4519 could still hold
block-minimal as a struct; no later version can, so those rows are in
`rattle-history-structs-block-minimal.csv` and are not charted. 33277dc itself is in `rattle.csv`.

## Builds and flags

- **rattle-ssz**: Bazel `//bench:deneb` (`rattle_binary`, `o3`, `whole_program`) with Rattle 3237c149.
  AVX-512 build: `--define=processor=avx512`; portable build: no define (x86-64-v3). Both 33277dc
  binaries come from full proved builds on the project's build orb, which checked every proof and
  passed the tests. Their sha256 values are in env.txt.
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
  RoundTrip: both). The rattle-ssz binary checks the packed, generic and struct paths
  before every run. Both 33277dc binaries also passed on all 35 cases before the final run.
- `run.log` records any failed run, which produces no row. The final run has none. The two "FAILED validate"
  lines for `live.signed` are a source file without an expected root, not a case.

## The release, 6274fa8

After the final run, the release's proved AVX-512 build ran against libssz again: 30 cases with decode, encode and
root, 90 comparisons, with the rounds and rules of the paired sets above. Structs only; the packed record and
Silver were not repeated. The files carry the commit in their names.

| files | machine |
|---|---|
| `second-machine/pairs-{deneb,gloas,afterroot}-6274fa8.csv`, `rattle-6274fa8.csv`, `roundtrip-6274fa8.csv` | the orb described above |
| `second-machine/pairs-{heldout,fulu}-6274fa8.csv`, `settle-small-states-6274fa8.csv` | a second orb of the same type and CPU (family 6 model 106 stepping 6, 2 vCPUs) |

No case ran on both orbs, and every ratio compares runs on one machine. The second orb was noisier, so more of its
comparisons are ties. `rattle-6274fa8.csv` holds medians of 10 for the Deneb cases beside `go.csv` and `rust.csv`,
which ran a day earlier. Two of its series spread by more than 40% and were retaken; the old rows are in
`discarded-release.csv`.

Checks on close questions, none of which count as wins or losses:

- `settle-small-states-6274fa8.csv`: 33277dc and 6274fa8 decode the small Electra and Fulu states at the same speed
  (1.008 over 72 rounds in random order). Both lose to libssz's native build there.
- `settle-gloas.csv`: 0ebda3d and 33277dc are level on the 17 MB Gloas decode and on two block roots.
- `settle-warmup.csv`: with 2 s more of the timed operation before the clock starts, no verdict changes. libssz's
  native build stays ahead on the small states; its mixed build, with the same codec, ties with ours. We don't know why.

## Reproducing

`measure.sh` runs the phases, all on CPU 1. `rust-build.sh` builds the Rust variants, `pair.py` runs the
paired rounds, `kinds.py` names the work, and `summarize.py` writes `RESULTS.md`. Paths are the orb's.

Go and Rust ran on 2026-12-21 and 22, before the final binary existed. History followed on 12-22, then the
final run at 33277dc in this order: ab, afterroot, gloas, silver, rattle, heldout, typed, forks. The checks and the release
ran on 12-23 (`interim-scripts/settle.sh`, `release.sh`). libssz was
timed again beside ours in every paired phase. `run.log` has the times.

## Caveats a reader should weigh

- **One core.** CPU 0 is the hardware sibling of the timed CPU 1. It ran only the kernel, the orb's agent
  and the scripts, but it can still take time from CPU 1. The host may run other tenants.
- **Noise.** Many series spread by more than 10%; RESULTS.md lists them. Read small differences from the
  paired rounds only.
- **libssz's native build hashes slowly here**, because its SHA-NI code is compiled together with AVX. Roots
  are compared with its build without AVX, the faster one.
- **Fast and slow processes.** Decode of the 17 MB states takes about 1.4 or about 1.8 ms per process, for every version
  of ours. In the `afterroot` phases, where libssz runs in between, most of our Gloas runs were slow (8 of 12 at
  33277dc, all 12 at 6274fa8). In `settle-gloas.csv`, where only ours ran, almost none were. The cause is unknown.
- **Silver does different work** on some operations: its accept builds nothing, and its state load also
  builds columns, a key index and every hash tree. The tables say so in each row.
- **Two libraries keep caches.** Lighthouse and Grandine root a freshly decoded value in every call.
- **Older data.** `second-machine/*.raw` and `interim-data/` come from earlier rattle-ssz versions.
  [interim-data/README.md](interim-data/README.md) says which.
