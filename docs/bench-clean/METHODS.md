# Methods

A clean rerun of every rattle-ssz benchmark on a fresh Amp orb, for readers who
want to check the numbers. The medians are in [RESULTS.md](RESULTS.md),
generated from the raw CSVs by [summarize.py](summarize.py). The machine and
versions are in [env.txt](env.txt).

## Machine and timing discipline

- One Amp orb (E2B, KVM guest), Intel Xeon @ 2.60 GHz, family 6 model 106
  (Ice Lake-SP), 16 vCPUs reported as 8 cores x 2 threads, with avx512f,
  avx512_vbmi2, avx512_vnni, avx512_vpopcntdq and sha_ni. Kernel 6.1.190.
- Every timed process ran with `taskset -c 1`. The hypervisor reports CPU 0
  as CPU 1's SMT sibling; nothing else was scheduled on the orb while timing
  (no builds, no swarm, no services besides the measurement script itself).
  Builds all finished before the first timed run.
- No frequency control is available inside the guest (no cpufreq), and the
  host may run other tenants. The "spread" table in RESULTS.md lists every
  series whose (max - min) / median exceeds 10%.

## Samples

| set | file | samples | what one sample is |
|---|---|---|---|
| Go libraries | `go.csv` (from `go-raw/`) | 10 per case and op | one `go test -bench` result line (`-count=10`, default 1 s benchtime) |
| Rust libraries | `rust.csv` | 10 per library, flag variant, case and op | one process run: doubling loop until a batch takes at least 1 s; sample = batch time / iterations |
| rattle-ssz main | `rattle.csv` | 10 per build, case and op | same doubling loop, one process run |
| rattle-ssz typed path | `rattle-typed.csv` | 10 per build, case and op | same |
| rattle-ssz forks | `rattle-forks.csv` | 10 per build, fork and op | same |
| rattle-ssz history | `rattle-history.csv` | 5 per commit, build, case and op | same |

Each row is `library,variant,case,op,sample_ns`. The tables use the median.

## What each operation times

Fixture bytes and expected roots come from pk910/ssz-benchmark `res/` at
fbd02026. Reading the file, validation and the expected-root check happen
before the timer starts. For blocks, every library roots the BeaconBlock
`message`, not the signed envelope, as the Go suite does.

- **Unmarshal**: bytes to the library's value. Go: a fresh struct per
  iteration. Rust: the library's native Deneb type. rattle-ssz:
  `schema.unpack(&bytes) -> Packed`, a validated record that keeps fixed
  fields contiguous and splits out variable children; it is not a tree of
  native structs (see the typed path below).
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

### rattle-ssz typed path (bench-only ops added on this branch)

`Packed` is a validated record, not native structs. These ops time the path
that produces and consumes the recursive `Value` instead:

- **TypedUnmarshal**: `schema.decode(&bytes) -> Value`.
- **TypedMarshal**: `schema.encode(&value)`.
- **TypedHashTreeRoot**: `schema.hash_tree_root(&value)` (for blocks, the
  message's schema and value). This builds the full `Node` tree and returns
  its root.
- **Expand**: `packed.expand() -> Value`. In the library this is
  `self.schema.decode(&self.encode())`, so it costs a Marshal plus a
  TypedUnmarshal.

The typed rows also repeat Unmarshal, Marshal and HashTreeRoot from the
branch binary, so packed and typed numbers come from the same build.

### Fork progression

`fork-<name>` cases (bench/src/main.rs): decode the Deneb mainnet state to a
`Value`, then build the fork's BeaconState (schemas from src/forks.rt) by
field name: fields whose names appear in Deneb keep their value, and new
fields take `Schema::default_value()`. Field names come from
consensus-specs v1.6.1, whose Gloas BeaconState matches src/forks.rt (43
fields). Current consensus-specs Gloas has a different layout
(ProgressiveContainer, builders, ptc_window); src/forks.rt predates it.
The state is encoded once before timing; the timed ops are the packed
Unmarshal, Marshal and HashTreeRoot. Only fork-deneb has an external
expected root (the fixture's); for the other forks the binary checks that
the packed root equals the recursive `schema.hash_tree_root(&value)`.

## Builds and flags

- **rattle-ssz**: Bazel `//bench:deneb` (`rattle_binary`, `o3`,
  `whole_program`), Rattle at 3237c149 with the prebuilt compiler and
  checker from the climb kit. AVX-512 build: `--define=processor=avx512`
  (processor `x86-64-v4+vbmi2+vnni+vpopcntdq`, crate feature `avx512`).
  Portable build: no define (x86-64-v3, portable Rattle bodies of every
  `asm fn`). Both builds check every proof. `rattle.csv` uses main 0212667's
  own `bench/src/main.rs`; `rattle-typed.csv` and `rattle-forks.csv` use this
  branch's bench (same library code, more ops).
- **Rust competitors**: branch `rust-competitors` 79929e15,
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
  `go-raw/`.
- Rust and rattle-ssz: before timing, each process checks that decoding and
  re-encoding gives the exact fixture bytes and that the root equals the
  fixture's `htr`; after timing it checks the timed op's result again
  (Unmarshal: root of the decoded value; Marshal: bytes; HashTreeRoot: root).
  The branch binary also checks the typed path (decode, encode, typed root)
  before every run.
- `run.log` records any failed run, which produces no row; there were none.
  Every Go benchmark reported PASS.

## Reproducing

`measure.sh` is the timing script (phases `go rust rattle typed forks
history`, in that order, all on CPU 1); `rust-build.sh` builds the two Rust
flag variants; `summarize.py` writes `go.csv` and `RESULTS.md`. Paths in
the scripts are the orb's (`~/ssz-benchmark`, `~/rc` for the
rust-competitors harness, `~/bins` and `~/hist/bin` for rattle-ssz bench
binaries built with Bazel at each commit).

The run order was Go (23:10 to 23:31 UTC), Rust (to 00:40), rattle-ssz main
(to 00:52), typed path (to 01:24), forks (to 01:46), history (to 02:25), so
each set saw a different window of host load.

## Caveats a reader should weigh

- **Packed is not a native struct.** rattle-ssz's Unmarshal, Marshal and
  HashTreeRoot run on `Packed`: Unmarshal validates the whole input and
  records where the variable children are, but does not build per-field
  values. Every rival decodes into native structs. The typed path
  (`schema.decode` to `Value`) is the native-value comparison. It is 20 to
  40 times slower than `unpack`, and against the fastest rival (libssz)
  typed decode is 19 to 33 times slower, typed encode 38 to 52 times, and
  the typed root 9 to 12 times.
- **The AVX-512 build is CPU-specific** (x86-64-v4 + VBMI2, VNNI,
  VPOPCNTDQ). Its HashTreeRoot uses 16-lane AVX-512 SHA-256; libssz uses
  4-way SHA-NI. On a CPU with SHA-NI but no AVX-512, the portable row is the
  relevant one, and it loses every HashTreeRoot case.
- **`-C target-cpu=native` hurts SHA-NI code on this guest.** libssz state
  HashTreeRoot takes about 10 s with native and 76 ms without AVX (the
  rust-competitors README explains it: AVX instructions next to legacy
  SHA-NI instructions under this hypervisor). The best variant per library
  and case is kept, but on bare metal native may do better than either
  variant here, for libssz and others.
- **Loop shapes differ.** Go uses `testing.B` (b.N, benchtime 1 s, GC
  live, one process per library); Rust and rattle-ssz use one process per
  sample with a doubling loop that stops after a 1 s batch. Lighthouse and
  Grandine HashTreeRoot hash a fresh value per call with the decode outside
  the timer, which removes per-call loop amortisation for them.
- **Rival-favouring choices**: Lighthouse's block Unmarshal uses
  `fake_crypto` (no signature point decompression), so it is faster than
  production Lighthouse.
- **Minimal blocks** use MAX_BLOB_COMMITMENTS_PER_BLOCK = 32 in every Rust
  library (the fixture's value), declared through each library's own types.
- **Noise**: the guest has no frequency control and CPU 1 shares a core
  with CPU 0. Spreads above 10% are listed in RESULTS.md. Lighthouse
  state-minimal Marshal is bimodal (spread 50 to 67%), so its native vs
  noavx difference there is noise. The 0744c7e AVX-512 history row was
  measured in a noisy window (block HashTreeRoot samples from 0.85 to
  1.51 ms); an interleaved rerun of 89935d8, 0744c7e and 49e2648
  (`recheck-0744c7e.txt`) shows 0744c7e at the same speed as 89935d8.
- **Fork states** are synthetic: the Deneb mainnet fixture's contents with
  new fields at their defaults (empty lists, zero values), so the newer
  forks add only about 4.5 KB. Real Electra and later states carry
  non-empty pending queues.

## Upstream state at run time

pk910/ssz-benchmark main was still fbd02026 and lambdaclass/libssz main was
still 054c12e (the harness's pin), so the "HEAD" and "libssz-latest" runs
would repeat the pinned runs and were not run separately.
