# Earlier versions and diagnosis files

The final results are at 33277dc; see [../RESULTS.md](../RESULTS.md) and [../METHODS.md](../METHODS.md).
This page says which version timed the older raw files, and what the diagnosis files hold. None of
them feed a final table. Paths are relative to `docs/bench-final/`.

## Which version timed what

| data | rattle-ssz version |
|---|---|
| interim-data/rattle-f80370a.csv, rattle-typed-f80370a.csv, roundtrip-f80370a.csv | f80370a |
| interim-data/heldout-aafe555.csv | aafe555 |
| second-machine/gloas.*, close.*, paired-bba4519.txt | bba4519 |
| second-machine/versions.* | bba4519, aafe555 and f80370a |
| second-machine/lean-roots.raw, lean-codec.raw | 0ebda3d and bc903aa |
| second-machine/after-root* | 0ebda3d and bc903aa, diagnostic builds without proof checking |
| second-machine/after-libssz* | 0ebda3d structs (the after-root build) beside both libssz builds |
| second-machine/silver-roots.raw | 0ebda3d, beside Silver 81d5b27 |
| second-machine/silver-blocks.raw, silver-states.raw | bc903aa, beside Silver 81d5b27; see silver/README.md |
| second-machine/bc903aa* | bc903aa and f80370a |
| second-machine/planner.* | f80370a (new) and 5e893fe (old) |
| second-machine/deneb-blocks.* | f80370a |
| second-machine/roots-aafe555.* | aafe555 |
| go.csv, rust.csv | no rattle-ssz; stay valid on this machine |

`second-machine/pairs-interim.csv` holds every paired round before the final run in one file, with the version and the kind of work.
In the CSVs `rattle-ssz` now means the native structs; until 2026-12-22 the same name meant the packed record.
f80370a's structs could still hold block-minimal; those rows are in `discarded.csv`, because no later version can.

The machine's speed drifts by up to about 10% between runs, so use the paired rounds for any
difference that small. `paired.py` turns the `.raw` files into ratios.

`discarded.csv` holds samples set aside: ssz-rs native and Grandine native rows
from when the orb paused, and two noisy libssz series that were retaken.

## A root before every call, beside libssz

`second-machine/after-libssz-ratios.txt` holds 12 paired rounds of large-state decode and
encode, with no root and with a root before each call, for rattle-ssz's native structs at
0ebda3d and both libssz builds. The root is of a separate fresh copy and is off the clock,
in both programs. Below 1, rattle-ssz is faster.

| case | operation | no root: native, noavx | root before each: native, noavx |
|---|---|---|---|
| state-mainnet | decode | 0.759, 0.743 | 0.811, 0.787 |
| state-mainnet | encode | 1.051, 1.040 | 1.194, 1.143 |
| gloas-state-big | decode | 0.726, 0.735 | 0.859, 0.876 |
| gloas-state-big | encode | 1.039, 1.026 | 1.369, 1.314 |

libssz's plain native build takes about 10 s per root here, so its "native" program in this
run compiles only the hashing crates without AVX (`interim-scripts/rustc-noavx-merkle.sh`).
Against the plain native build, with no root, it measured 1.022 at decode and 0.961 at
encode over 6 rounds (`after-libssz-builds.raw`), so differences of 4% between the two
native programs mean nothing. The after-root build of rattle-ssz has no proof checking and
does not check its output in this mode; the root rounds, with the normal 0ebda3d binary, do.

In the final run this is measure.sh's `afterroot` phase, written to `second-machine/pairs-afterroot.csv`. It needs
rattle-ssz's normal binary built with `bench-after-root.patch`, and libssz built with `rust-after-root.patch`
(rust-build.sh does that). Both check bytes and root before and after timing. The check runs first in the same process,
so the heap is warmer than in the diagnosis above, and the two sets of ratios need not agree.

## Diagnosis files

- `versions-ratios.txt`: 12 paired rounds of three versions and libssz, with
  steal time and CPU use at the end.
- `profile-bba4519.txt`, `profile-state-mainnet.txt`: `perf` on the software
  clock at 4999 Hz (the guest has no hardware counters), last timed batch only.
- `hash-calls.txt`: libssz's two-to-one hash alone (`hashmicro/`), and the number
  of `digests16` calls per root, counted with a uprobe.
- `faults.txt`: page faults and system time per root.
- `interim-scripts/`: the scripts that ran all this, and the final run (`final.sh`); paths are the orb's.
- `gloas-dynssz/`: the dynamic-ssz v1.4.0 harness for the Gloas inputs.
