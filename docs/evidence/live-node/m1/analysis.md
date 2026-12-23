| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 252 | 229 | 182 | 121 | 0.67 | 246 | 171 | 199 | 145 |
|   state transition of the block | 224 | 224 | 58.3 | 25.2 | 0.43 | 77.0 | 38.5 | 55.3 | 26.4 |
|   state root | 224 | 224 | 33.0 | 10.9 | 0.33 | 41.6 | 17.1 | 33.7 | 12.0 |
|   block root | 28 | 6 | 6.25 | 3.83 | 0.61 | 10.3 | 7.08 | 6.20 | 4.59 |
|   catch-up of the parent state | 224 | 224 | 0.002 | 0.002 | 1.05 | 0.002 | 0.003 | 0.002 | 0.002 |
|   database write | 224 | 224 | 7.43 | 8.11 | 1.09 | 13.8 | 18.4 | 44.5 | 35.8 |
|   after execution, before attestable | 224 | 224 | 28.6 | 29.0 | 1.02 | 36.9 | 44.3 | 34.6 | 33.5 |
| Block from gossip, whole task | 224 | 224 | 221 | 159 | 0.72 | 298 | 217 | 286 | 200 |
| Payload envelope import | no samples |
| Payload envelope from gossip, whole task | no samples |
| Epoch processing | 8 | 8 | 821 | 540 | 0.66 | 909 | 565 | 801 | 542 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 674 | 674 | 32.8 | 30.2 | 0.92 | 49.4 | 49.4 | 52.6 | 51.0 |
| Fork choice, after a new head | 224 | 224 | 0.055 | 0.055 | 1.01 | 0.089 | 0.14 | 25.3 | 23.9 |
| Attestation, gossip check (b) | 123,096 | 123,385 | 2.52 | 2.51 | 1.00 | 4.79 | 4.78 | 1.70 | 1.59 |
| Attestation, whole task (b) | 119,253 | 122,233 | 2.52 | 2.51 | 1.00 | 4.79 | 4.78 | 1.75 | 1.66 |
| Attestation batch, whole task (b) | 3,931 | 4,152 | 3.51 | 3.36 | 0.96 | 21.2 | 14.7 | 5.56 | 4.95 |
| Aggregate, gossip check (b) | 90,131 | 79,659 | 2.55 | 2.56 | 1.01 | 4.84 | 4.86 | 0.44 | 0.50 |
| Aggregate, whole task (b) | 90,131 | 79,659 | 2.55 | 2.57 | 1.01 | 4.85 | 4.89 | 0.50 | 0.57 |
| Aggregate batch, whole task (b) | 2,933 | 2,888 | 8.20 | 8.85 | 1.08 | 24.9 | 40.6 | 9.49 | 11.7 |
| Payload attestation, gossip check | no samples |
| Data column, gossip check (b) | 828 | 954 | 7.06 | 7.39 | 1.05 | 18.9 | 20.5 | 6.84 | 7.38 |
| Attestations observed in a block | 224 | 224 | 0.65 | 0.74 | 1.14 | 1.29 | 1.52 | 0.76 | 0.89 |
| Database: state to diff buffer (encode) (b) | 20 | 20 | 404 | 183 | 0.45 | 869 | 369 | 457 | 218 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed | 14 | 14 | 221 | 225 | 1.02 | 245 | 247 | 222 | 225 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 14 | 14 | 581 | 568 | 0.98 | 731 | 644 | 607 | 560 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 0.75 | 0.75 |
| CPU seconds per minute | 22.8 | 20.2 |
| resident memory, MB, median / p95 / max | 4996 / 5209 / 5727 | 4741 / 4968 / 5761 |
| data directory at the end, MB | 832 | 803 |
| peers, median | 45 | 46 |

paired by slot, Block import, whole: 194 slots, median difference -58.20 ms, swap faster in 96%

paired by slot, state transition of the block: 216 slots, median difference -32.15 ms, swap faster in 100%

paired by slot, state root: 219 slots, median difference -21.20 ms, swap faster in 100%

paired by slot, Epoch processing: 8 slots, median difference -252.18 ms, swap faster in 100%
