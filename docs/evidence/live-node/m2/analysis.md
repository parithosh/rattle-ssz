| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 231 | 226 | 193 | 121 | 0.63 | 250 | 173 | 232 | 148 |
|   state transition of the block | 224 | 224 | 60.1 | 24.2 | 0.40 | 82.5 | 33.4 | 58.8 | 24.7 |
|   state root | 224 | 224 | 34.3 | 10.9 | 0.32 | 45.8 | 17.6 | 36.0 | 11.8 |
|   block root | 8 | 3 | 6.01 | 4.31 | 0.72 | 10.5 | 6.04 | 5.75 | 4.44 |
|   catch-up of the parent state | 224 | 224 | 0.002 | 0.002 | 1.04 | 0.002 | 0.002 | 0.002 | 0.002 |
|   database write | 224 | 224 | 7.63 | 7.84 | 1.03 | 17.0 | 15.7 | 48.2 | 38.2 |
|   after execution, before attestable | 224 | 224 | 29.4 | 28.8 | 0.98 | 42.1 | 36.8 | 36.5 | 33.9 |
| Block from gossip, whole task | 224 | 224 | 235 | 158 | 0.67 | 305 | 220 | 303 | 203 |
| Payload envelope import | no samples |
| Payload envelope from gossip, whole task | no samples |
| Epoch processing | 7 | 7 | 816 | 557 | 0.68 | 857 | 617 | 809 | 560 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 674 | 674 | 32.4 | 30.7 | 0.95 | 49.6 | 49.4 | 52.6 | 50.3 |
| Fork choice, after a new head | 224 | 224 | 0.056 | 0.056 | 0.99 | 0.44 | 0.10 | 24.9 | 23.8 |
| Attestation, gossip check (b) | 103,653 | 119,807 | 2.54 | 2.52 | 0.99 | 4.82 | 4.78 | 1.97 | 1.64 |
| Attestation, whole task (b) | 99,598 | 117,100 | 2.54 | 2.52 | 0.99 | 4.82 | 4.78 | 2.02 | 1.70 |
| Attestation batch, whole task (b) | 5,585 | 4,936 | 4.24 | 3.17 | 0.75 | 22.8 | 13.2 | 6.53 | 4.62 |
| Aggregate, gossip check (b) | 86,288 | 85,514 | 2.56 | 2.55 | 1.00 | 4.86 | 4.84 | 0.47 | 0.42 |
| Aggregate, whole task (b) | 86,288 | 85,514 | 2.57 | 2.56 | 0.99 | 4.88 | 4.86 | 0.54 | 0.48 |
| Aggregate batch, whole task (b) | 2,238 | 2,349 | 9.42 | 9.43 | 1.00 | 35.7 | 38.7 | 11.4 | 11.9 |
| Payload attestation, gossip check | no samples |
| Data column, gossip check (b) | 563 | 703 | 6.88 | 6.39 | 0.93 | 19.5 | 15.4 | 6.96 | 6.25 |
| Attestations observed in a block | 224 | 224 | 0.68 | 0.74 | 1.09 | 1.39 | 1.44 | 0.81 | 0.88 |
| Database: state to diff buffer (encode) (b) | 20 | 20 | 397 | 188 | 0.47 | 833 | 417 | 456 | 222 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed | 14 | 14 | 226 | 233 | 1.03 | 248 | 269 | 224 | 230 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 14 | 14 | 557 | 548 | 0.98 | 687 | 613 | 585 | 553 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 0.75 | 0.75 |
| CPU seconds per minute | 22.7 | 19.5 |
| resident memory, MB, median / p95 / max | 4992 / 5208 / 5986 | 4757 / 5013 / 5583 |
| data directory at the end, MB | 871 | 864 |
| peers, median | 45 | 47 |

paired by slot, Block import, whole: 213 slots, median difference -69.62 ms, swap faster in 100%

paired by slot, state transition of the block: 222 slots, median difference -36.07 ms, swap faster in 100%

paired by slot, state root: 222 slots, median difference -22.84 ms, swap faster in 100%

paired by slot, Epoch processing: 7 slots, median difference -244.14 ms, swap faster in 100%
