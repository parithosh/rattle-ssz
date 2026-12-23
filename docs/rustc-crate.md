# The crate for ordinary Rust

`tools/package-crate.sh OUT` writes the library as a Cargo crate that builds on stable Rust 1.88 or later. It strips the
contracts, which `rustc` can't check, and adds three things that Rattle's own builds don't have: a stand-in for a type that
stable Rust lacks, one for Rattle's thread pool, and SHA-256 that picks the processor's fastest instructions at run time.

## What is trusted, not proved

**Everything in [tools/crate](../tools/crate) is trusted.** No Rattle build uses it, and the proved source is the same
for both. [graft.py](../tools/crate/graft.py) puts it into the packaged crate and stops if the source no longer has the
text that it expects.

| File | What it is |
|---|---|
| [kernels.rs](../tools/crate/kernels.rs) | The choice, a kernel for the SHA extensions of x86-64, one for those of ARM64, and one for AVX2 |
| [avx512.py](../tools/crate/avx512.py) | Turns the machine code of `digests16`, which Rattle proves, into assembly for `rustc`, one instruction for one. The instructions are the proved ones; the translation and LLVM's assembler are trusted |
| [lane8.rs](../tools/crate/lane8.rs) | Eight lanes of `u32` in plain Rust, in place of `core::simd::u32x8` |
| [pool.rs](../tools/crate/pool.rs) | `map` on scoped threads of `std`, in place of Rattle's proved `pool`. Only `hash_tree_root_threads` uses it |

The proved bodies stay in the crate as `proved_…`. They run where a processor has none of these instructions, and the
tests compare every kernel with them on 4,096 pairs: random ones, and each single bit. All the tests pass under each of
seven choices of kernels on x86-64, and under two on ARM64: the SHA kernel and the proved bodies alone. An instruction
changed on purpose in each kernel fails them. The ARM64 tests ran on an Apple M6 and under qemu.

`cargo test --features pick-kernels` with `RATTLE_SSZ_KERNELS=sha,avx2` leaves out the kernels that it doesn't name.

## Which kernel runs

One core of a 2.6 GHz Ice Lake Xeon, the default build with no `target-cpu`. The state is a Fulu state with 16,384
validators, hashed from its plain struct.

| Processor has | One pair | A pair in a full batch | State root |
|---|---|---|---|
| AVX-512 (F and BW) and SHA extensions | 95 ns | 50 ns | 31 ms |
| SHA extensions | 95 ns | 76 ns | 39 ms |
| AVX2 only | 483 ns | 90 ns | 50 ms |
| None of these | 483 ns | 483 ns | 184 ms |
| Before: `portable_simd`, on any | 564 ns | 212 ns | 83.7 ms |

On one core of an Apple M6, in a virtual machine with macOS 27.3:

| Apple M6 | One pair | A pair in a full batch | State root |
|---|---|---|---|
| SHA extensions | 43 ns | 28 ns | 11.1 ms |
| Proved body alone | 246 ns | 246 ns | 72.4 ms |

**These are Apple's numbers. No server ARM processor has been measured**, such as Graviton, Ampere or Neoverse. The M6
runs independent pairs side by side by itself, so on ARM a batch of up to 15 goes one pair at a time, and only a full 16
goes two pairs at a time. The state's root is the same with a limit of 12. A processor that overlaps less may want a
lower limit.

**A processor with none of these is slower than before**, 184 ms against 84 for the state, because the compiler doesn't
vectorize the stand-in well and `portable_simd` needs nightly. That is x86-64 without AVX2, ARM64 without the SHA
extensions, such as a Raspberry Pi 4, and other architectures.

## Why `fa94e7a` slowed a state's root

The commit didn't add hashing. It made glibc's allocator give the whole heap back to the kernel after every root.

glibc returns the free top of its heap when that exceeds twice the largest mapped block that it has freed. For this state
that limit is 37,442 KB. The commit hashes lists of more than 16,384 records in parts, and gave each part 5 MB of room.
The state has 45,218 pending consolidations, of 16 bytes each, so its peak rose just past the limit: the last `free` of
each root shrinks the heap by 38,332 KB. The next root maps it again, with 6,294 page faults instead of 163.

| Root of the state | Before `fa94e7a` | `fa94e7a` |
|---|---|---|
| Default allocator settings | 40.9 ms, 163 faults | 48.0 ms, 6,294 faults |
| glibc told to keep its heap, fastest run | 37.5 ms, 1 fault | 37.3 ms, 9 faults |
| Built by Rattle | 56.4 ms, 486 faults | 57.9 ms, 486 faults |

**Rattle's builds don't have the loss.** They use Rattle's own allocator, which has no such limit. I measured this in a
build without proofs, which hashes with the portable code. The proved AVX-512 build uses the same allocator, but I
haven't timed it on this state: proving a program takes more memory than the machine I used has.

A part now takes room for its own records only. With that, the state's root in this crate falls from 36 to 30 ms. A
client with another allocator, such as jemalloc, doesn't have glibc's limit.
