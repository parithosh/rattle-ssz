# Lighthouse on rattle-ssz, following Hoodi and mainnet

**Lighthouse with our library followed two live networks for a night and never computed a different root.** It imported
blocks faster than unmodified Lighthouse beside it: a median of 121 ms against 187 on mainnet and 133 against 196 on
Hoodi. The state root after a block took a third of the time. With the library at 57d847a it took a sixth, in one shorter
run on Hoodi.

## What ran

| | |
|---|---|
| Client | Lighthouse v8.4.0-rc.2 (2ffb26de). v8.3.3 has no Gloas date for Hoodi, which forked on 15 December 2026 |
| "Unmodified" | the same tag without a patch, built with the same cargo flags: `--release --features network/disable-backfill` |
| "Ours" | the swap in [client-swap on branch live-node](https://github.com/parithosh/rattle-ssz/tree/live-node/client-swap), with the library at 33277dc, or at 57d847a where it says so |
| Machine | one cloud machine, Xeon at 2.60 GHz with SHA-NI and AVX-512, 8 cores with 2 threads each, 31 GB |
| Each node | two physical cores, 50 target peers, checkpoint sync without history, no validators |
| Execution client | `lcli mock-el`, which answers SYNCING, so payloads were never executed: both nodes ran in optimistic mode |

Neither build sets `target-cpu`. The library at 33277dc hashes with portable code, and at 57d847a it picks the
processor's SHA-256 instructions at run time. Neither is the build that Rattle proves; [rustc-crate.md](rustc-crate.md)
says what is trusted. The swap that ran copies blocks into our structs. The derives that
[client-swap.md](client-swap.md) describes came later and have not followed a network.

| Phase | Network, fork | Timed | Cores 0-1 | Cores 2-3 | Library |
|---|---|---|---|---|---|
| p1 | Hoodi, Gloas | 2 h 15 min | unmodified | ours | 33277dc |
| p2 | Hoodi, Gloas | 2 h 15 min | ours | unmodified | 33277dc |
| shadow | Hoodi, Gloas | 40 min | shadow | unmodified | 33277dc |
| m1 | mainnet, Fulu | 45 min | unmodified | ours | 33277dc |
| m2 | mainnet, Fulu | 45 min | ours | unmodified | 33277dc |
| r1 | Hoodi, Gloas | 45 min | unmodified | ours | 57d847a |

## No root differs

Over all phases and an hour of warm-up, 2,712 slots have the same block root and state root on both nodes, empty slots
included. Their checkpoints agree in all 91 epochs compared. After each phase the finalized and the justified state were
byte for byte the same.

In shadow mode one node runs both implementations and stops at a difference. It compared 1,043,318 calls on Hoodi's
data: 461,671 decodes, 63,816 encodings and 517,831 roots, 830 of them of whole Gloas states.

Offline, both library versions agree with Lighthouse's code on the 17,792 vectors of v1.7.0-beta.5 for these types. So do
1.48 million mutated inputs at 33277dc and 3.5 million at 57d847a.

## Times

Medians, with 95th percentiles in brackets, in milliseconds. "Faster" counts the slots or epochs timed on both nodes in
which ours was faster.

**Mainnet, m1 and m2, library 33277dc**

| | Unmodified | Ours | Samples | Faster |
|---|---|---|---|---|
| Block import, whole, with signatures | 187 (260) | **121** (170) | 431, 441 | 418 of 424 |
| State transition of a block | 58.6 (81.1) | **24.6** (36.5) | 431, 447 | 429 of 430 |
| State root after it | 33.5 (44.6) | **10.9** (17.3) | 431, 447 | 430 of 430 |
| Epoch processing | 816 (909) | **540** (617) | 15, 15 | 15 of 15 |
| Database write | **7.44** (17.0) | 7.97 (17.4) | 431, 447 | 128 of 430 |

**Hoodi, p1 and p2, library 33277dc**

| | Unmodified | Ours | Samples | Faster |
|---|---|---|---|---|
| Block import, whole, with signatures | 196 (392) | **133** (314) | 1229, 1235 | 1189 of 1208 |
| State transition of a block | 66.2 (116) | **26.1** (55.1) | 1254, 1254 | 1247 of 1249 |
| State root after it | 33.4 (50.8) | **11.6** (21.4) | 1254, 1254 | 1246 of 1249 |
| Epoch processing | 2620 (3418) | **1699** (2132) | 42, 42 | 42 of 42 |
| Database write | **1.68** (4.30) | 2.36 (5.76) | 1254, 1254 | 210 of 1249 |

**Hoodi, r1, library 57d847a.** The cores were not swapped in this phase.

| | Unmodified | Ours | Samples | Faster |
|---|---|---|---|---|
| Block import, whole, with signatures | 168 (313) | **127** (296) | 199, 206 | 193 of 198 |
| State transition of a block | 45.0 (76.0) | **25.7** (51.9) | 203, 207 | 199 of 203 |
| State root after it | 28.0 (40.2) | **4.7** (7.8) | 203, 207 | 203 of 203 |
| Epoch processing | 2193 (2523) | **1312** (1690) | 7, 7 | 7 of 7 |
| Database write | 1.51 (2.61) | **1.28** (3.24) | 203, 207 | 155 of 203 |

Compare the columns of one table, not two tables: Hoodi's load changed over the night, and the unmodified node's own
transition went from 66 ms to 45.

Preparing a state for the database, which encodes it, takes 185 ms against 401 on mainnet and 156 against 380 on Hoodi.
Lighthouse decoded no state from that form during the timed hours, so there is no time for it.

| Whole process | Unmodified | Ours |
|---|---|---|
| CPU seconds per minute, mainnet | 22.8 | 19.8 |
| CPU seconds per minute, Hoodi, p1 and p2 | 37.5 | 34.4 |
| Resident memory, median, mainnet | 5.00 GB | 4.75 GB |
| Resident memory, median, Hoodi, p1 and p2 | 4.21 GB | 3.86 GB |

## Where ours is slower

- **The database write of each block**, by 0.5 to 0.7 ms in the median, with 33277dc. Encoding the block takes as long
  as before, and freeing an old state is cheaper with our lists. Lighthouse hashes the headers of up to about 110 cached
  states inside this timer. One such hash takes 2.9 µs with 33277dc, 1.1 in Lighthouse and 0.6 with 57d847a. That accounts
  for 0.2 ms at most, and I have not traced the rest. With 57d847a the median is lower than Lighthouse's and the 95th
  percentile is still higher.
- **Block roots on Hoodi**, 0.34 ms against 0.19 with 33277dc and 0.25 against 0.18 with 57d847a. Lighthouse times them
  only for blocks it asks a peer for, so the samples are few: 78 and 21 with ours. On mainnet ours is faster, 3.8 ms
  against 6.2, in 9 samples.
- **Recording a block's attestations as seen**, 1.82 ms against 1.66 on Hoodi and 0.74 against 0.66 on mainnet.
- **Aggregates' gossip check on Hoodi**, by the mean: 0.67 ms against 0.59, and 0.73 against 0.57 with 57d847a. On mainnet
  the means are equal. The medians say nothing here, because the histogram's first bucket is wider than most of the times.

The data column check was slower with ours in p1 and faster in p2, and equal over both mainnet phases. It follows the
network identity, which decides the columns a node takes, not the library.

## Which types ran through us

- **The state's lists**, on both networks, are our cached lists. The rest of the state still used Lighthouse's own derived
  code.
- **Gloas**: blocks, bodies, bids, payloads, envelopes, execution requests, attestations, slashings, payload attestations
  and builder records go through our structs. This is new: the first trials covered Deneb, Electra and Fulu.
- **Fulu**: blocks and payloads as before.
- **Still Lighthouse's own**: aggregates' and single attestations' wrappers, sync committee messages, data columns, light
  client types, status messages, and Fulu's blinded blocks, which is how the database keeps them.

Lighthouse has no metric for gossip decoding alone. The gossip checks include signatures, and most of them take the same
time with both.

## Lighthouse's own suites

The commands are those of its Makefile. The counts are the same with and without the swap.

| Suite | Forks | Unmodified | Ours |
|---|---|---|---|
| `store` | | 19 of 19 | 19 of 19 |
| `beacon_chain`, mainnet preset | Gloas, Fulu | 487 of 487, each | 486 of 487, each |
| `beacon_chain`, minimal preset | Gloas, Fulu | 644 of 644, each | 643 of 644, each |
| `network`, three groups | Gloas, Fulu, phase0 | 188 of 188, each | 188 of 188, each |

**One test fails with ours in all four `beacon_chain` runs:** `registry_indices_across_growth_and_shorter_forks`. It
asserts that milhouse still holds a write as pending. Our lists apply writes at once, so nothing is ever pending. Without
that one assertion the test passes. The suites ran with 33277dc, not with 57d847a.

## Limits

- One machine and one night. The mainnet phases are 90 minutes together, with 15 epochs.
- The execution client was a mock, so a real node's block import has the execution time on top.
- Epoch processing was timed on seven epochs with 57d847a, which did not run on mainnet or in shadow mode.

## The data

[evidence/live-node](evidence/live-node) has `blocks.csv`, `epochs.csv`, `summary.csv` and `usage.csv`, which are for
charts. The rest is in [the same directory on branch live-node](https://github.com/parithosh/rattle-ssz/tree/live-node/docs/evidence/live-node). There each phase's directory has the raw samples, both nodes' metrics pages and the roots by slot, and `scripts` has
what ran it. Import times leave out calls for blocks the node already had, which `summary.csv` does too; the `.md` tables
beside it include them. A few blocks have no row because two of them fell between two readings of the metrics.
`client-swap/setup.sh DIR` on that branch rebuilds the sources that ran with 33277dc.
