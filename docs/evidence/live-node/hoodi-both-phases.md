| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 1,504 | 1,337 | 187 | 129 | 0.69 | 368 | 299 | 221 | 174 |
|   state transition of the block | 1,259 | 1,259 | 66.2 | 26.0 | 0.39 | 116 | 55.0 | 70.2 | 29.5 |
|   state root | 1,259 | 1,259 | 33.4 | 11.6 | 0.35 | 50.8 | 21.4 | 35.5 | 13.3 |
|   block root | 245 | 78 | 0.19 | 0.34 | 1.79 | 0.71 | 0.84 | 0.28 | 0.37 |
|   catch-up of the parent state | 1,259 | 1,259 | 0.002 | 0.002 | 1.08 | 0.003 | 0.003 | 2.65 | 0.003 |
|   database write | 1,259 | 1,259 | 1.68 | 2.36 | 1.41 | 4.30 | 5.76 | 39.4 | 31.9 |
|   after execution, before attestable | 1,259 | 1,259 | 23.7 | 23.4 | 0.99 | 42.8 | 36.5 | 30.0 | 27.2 |
| Block from gossip, whole task | 1,259 | 1,259 | 230 | 166 | 0.72 | 471 | 380 | 320 | 237 |
| Payload envelope import | 1,257 | 1,257 | 2.43 | 2.28 | 0.94 | 20.2 | 5.49 | 11.8 | 6.32 |
| Payload envelope from gossip, whole task | 1,309 | 1,317 | 30.4 | 30.4 | 1.00 | 68.9 | 53.2 | 36.0 | 33.2 |
| Epoch processing | 59 | 42 | 2735 | 1699 | 0.62 | 3591 | 2132 | 2781 | 1725 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 5,218 | 5,215 | 23.1 | 22.4 | 0.97 | 48.7 | 47.5 | 41.9 | 39.9 |
| Fork choice, after a new head | 1,259 | 1,259 | 0.058 | 0.060 | 1.03 | 0.78 | 0.77 | 23.9 | 22.8 |
| Attestation, gossip check (b) | 831,740 | 909,631 | 2.54 | 2.52 | 0.99 | 4.82 | 4.80 | 1.81 | 1.66 |
| Attestation, whole task (b) | 820,196 | 907,401 | 2.54 | 2.53 | 0.99 | 4.83 | 4.80 | 1.91 | 1.78 |
| Attestation batch, whole task (b) | 80,743 | 83,109 | 3.97 | 3.56 | 0.90 | 17.7 | 10.5 | 5.83 | 4.98 |
| Aggregate, gossip check (b) | 398,166 | 369,926 | 2.59 | 2.61 | 1.00 | 4.93 | 4.95 | 0.59 | 0.67 |
| Aggregate, whole task (b) | 397,796 | 369,923 | 2.62 | 2.63 | 1.01 | 4.97 | 5.00 | 0.68 | 0.79 |
| Aggregate batch, whole task (b) | 18,821 | 19,663 | 13.1 | 11.7 | 0.89 | 48.5 | 48.6 | 16.3 | 15.6 |
| Payload attestation, gossip check (b) | 608,613 | 606,422 | 2.56 | 2.54 | 0.99 | 4.86 | 4.83 | 2.10 | 2.03 |
| Data column, gossip check (b) | 3,955 | 3,744 | 5.90 | 6.64 | 1.13 | 20.9 | 22.0 | 6.11 | 6.80 |
| Attestations observed in a block | 1,259 | 1,259 | 1.66 | 1.82 | 1.09 | 4.91 | 4.96 | 2.06 | 2.18 |
| Database: state to diff buffer (encode) (b) | 99 | 100 | 380 | 156 | 0.41 | 498 | 217 | 386 | 167 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed (b) | 82 | 82 | 375 | 311 | 0.83 | 658 | 410 | 344 | 323 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 89 | 89 | 451 | 415 | 0.92 | 653 | 637 | 471 | 450 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 4.49 | 4.49 |
| CPU seconds per minute | 37.5 | 34.4 |
| resident memory, MB, median / p95 / max | 4209 / 4372 / 5272 | 3859 / 4064 / 4910 |
| data directory at the end, MB | 944 | 957 |
| peers, median | 48 | 48 |

paired by slot, Block import, whole: 934 slots, median difference -52.16 ms, swap faster in 92%

paired by slot, state transition of the block: 1120 slots, median difference -37.75 ms, swap faster in 99%

paired by slot, state root: 1121 slots, median difference -20.69 ms, swap faster in 100%

paired by slot, Epoch processing: 38 slots, median difference -858.43 ms, swap faster in 100%
