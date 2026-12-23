| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 483 | 455 | 186 | 121 | 0.65 | 249 | 172 | 215 | 147 |
|   state transition of the block | 448 | 448 | 58.7 | 24.6 | 0.42 | 81.6 | 36.5 | 57.0 | 25.6 |
|   state root | 448 | 448 | 33.5 | 10.9 | 0.32 | 45.3 | 17.3 | 34.9 | 11.9 |
|   block root | 36 | 9 | 6.01 | 3.83 | 0.64 | 10.5 | 7.08 | 6.10 | 4.54 |
|   catch-up of the parent state | 448 | 448 | 0.002 | 0.002 | 1.04 | 0.002 | 0.003 | 0.002 | 0.002 |
|   database write | 448 | 448 | 7.46 | 7.99 | 1.07 | 14.9 | 17.4 | 46.3 | 37.0 |
|   after execution, before attestable | 448 | 448 | 29.1 | 28.9 | 0.99 | 40.0 | 41.7 | 35.6 | 33.7 |
| Block from gossip, whole task | 448 | 448 | 227 | 158 | 0.70 | 303 | 220 | 295 | 201 |
| Payload envelope import | no samples |
| Payload envelope from gossip, whole task | no samples |
| Epoch processing | 15 | 15 | 816 | 540 | 0.66 | 909 | 617 | 805 | 550 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 1,348 | 1,348 | 32.6 | 30.4 | 0.93 | 49.5 | 49.4 | 52.6 | 50.6 |
| Fork choice, after a new head | 448 | 448 | 0.055 | 0.056 | 1.01 | 0.21 | 0.11 | 25.1 | 23.8 |
| Attestation, gossip check (b) | 226,749 | 243,192 | 2.53 | 2.52 | 0.99 | 4.81 | 4.78 | 1.83 | 1.61 |
| Attestation, whole task (b) | 218,851 | 239,333 | 2.53 | 2.52 | 0.99 | 4.80 | 4.78 | 1.87 | 1.68 |
| Attestation batch, whole task (b) | 9,516 | 9,088 | 3.90 | 3.25 | 0.83 | 22.4 | 14.0 | 6.13 | 4.77 |
| Aggregate, gossip check (b) | 176,419 | 165,173 | 2.55 | 2.55 | 1.00 | 4.85 | 4.85 | 0.45 | 0.46 |
| Aggregate, whole task (b) | 176,419 | 165,173 | 2.56 | 2.56 | 1.00 | 4.87 | 4.87 | 0.52 | 0.52 |
| Aggregate batch, whole task (b) | 5,171 | 5,237 | 8.70 | 9.12 | 1.05 | 30.6 | 39.8 | 10.3 | 11.8 |
| Payload attestation, gossip check | no samples |
| Data column, gossip check (b) | 1,391 | 1,657 | 6.99 | 6.99 | 1.00 | 19.1 | 19.2 | 6.89 | 6.90 |
| Attestations observed in a block | 448 | 448 | 0.66 | 0.74 | 1.12 | 1.34 | 1.45 | 0.78 | 0.89 |
| Database: state to diff buffer (encode) (b) | 40 | 40 | 401 | 185 | 0.46 | 854 | 397 | 457 | 220 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed | 28 | 28 | 225 | 225 | 1.00 | 245 | 258 | 223 | 228 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 28 | 28 | 575 | 548 | 0.95 | 709 | 613 | 596 | 556 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 1.49 | 1.49 |
| CPU seconds per minute | 22.8 | 19.8 |
| resident memory, MB, median / p95 / max | 4996 / 5209 / 5986 | 4747 / 4989 / 5761 |
| data directory at the end, MB | 871 | 864 |
| peers, median | 45 | 46 |

paired by slot, Block import, whole: 407 slots, median difference -65.03 ms, swap faster in 98%

paired by slot, state transition of the block: 438 slots, median difference -34.49 ms, swap faster in 100%

paired by slot, state root: 441 slots, median difference -22.05 ms, swap faster in 100%

paired by slot, Epoch processing: 15 slots, median difference -244.14 ms, swap faster in 100%
