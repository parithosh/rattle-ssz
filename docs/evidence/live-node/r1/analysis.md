| ms | n, plain | n, release | median, plain | median, release | ratio | p95, plain | p95, release | mean, plain | mean, release |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole (b) | 259 | 228 | 165 | 122 | 0.74 | 432 | 286 | 169 | 150 |
|   state transition of the block | 207 | 207 | 45.0 | 25.7 | 0.57 | 76.0 | 51.9 | 48.5 | 27.9 |
|   state root | 207 | 207 | 28.0 | 4.74 | 0.17 | 40.2 | 7.78 | 29.1 | 5.17 |
|   block root | 52 | 21 | 0.18 | 0.25 | 1.38 | 0.43 | 0.34 | 0.21 | 0.25 |
|   catch-up of the parent state | 207 | 207 | 0.002 | 0.002 | 0.98 | 0.002 | 0.003 | 0.002 | 0.002 |
|   database write | 207 | 207 | 1.51 | 1.28 | 0.85 | 2.61 | 3.24 | 32.4 | 27.1 |
|   after execution, before attestable | 207 | 207 | 20.3 | 21.4 | 1.06 | 25.7 | 37.3 | 24.7 | 24.9 |
| Block from gossip, whole task | 207 | 207 | 194 | 153 | 0.79 | 370 | 323 | 258 | 212 |
| Payload envelope import | 207 | 206 | 1.77 | 1.78 | 1.01 | 3.91 | 3.91 | 2.70 | 2.50 |
| Payload envelope from gossip, whole task | 208 | 207 | 24.0 | 24.7 | 1.03 | 32.7 | 40.3 | 17.3 | 18.9 |
| Epoch processing | 7 | 7 | 2193 | 1312 | 0.60 | 2523 | 1690 | 2204 | 1400 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 864 | 863 | 20.7 | 20.9 | 1.01 | 36.5 | 42.1 | 35.2 | 34.9 |
| Fork choice, after a new head | 207 | 207 | 0.050 | 0.050 | 0.99 | 0.80 | 0.62 | 20.5 | 20.8 |
| Attestation, gossip check (b) | 137,080 | 148,800 | 2.53 | 2.52 | 1.00 | 4.81 | 4.79 | 1.59 | 1.52 |
| Attestation, whole task (b) | 135,664 | 148,280 | 2.53 | 2.52 | 1.00 | 4.81 | 4.80 | 1.66 | 1.60 |
| Attestation batch, whole task (b) | 13,158 | 12,578 | 3.40 | 3.39 | 1.00 | 13.3 | 11.1 | 4.75 | 4.67 |
| Aggregate, gossip check (b) | 60,291 | 55,201 | 2.57 | 2.61 | 1.01 | 4.88 | 4.95 | 0.57 | 0.73 |
| Aggregate, whole task (b) | 60,291 | 55,201 | 2.59 | 2.63 | 1.02 | 4.91 | 4.99 | 0.66 | 0.83 |
| Aggregate batch, whole task (b) | 3,229 | 3,384 | 9.80 | 9.88 | 1.01 | 42.1 | 37.7 | 12.9 | 12.2 |
| Payload attestation, gossip check (b) | 99,359 | 99,348 | 2.52 | 2.52 | 1.00 | 4.78 | 4.79 | 1.69 | 1.86 |
| Data column, gossip check (b) | 686 | 377 | 5.33 | 4.34 | 0.82 | 16.3 | 15.2 | 5.42 | 4.82 |
| Attestations observed in a block | 207 | 207 | 1.78 | 1.92 | 1.08 | 5.08 | 4.93 | 2.03 | 2.18 |
| Database: state to diff buffer (encode) | 14 | 14 | 340 | 165 | 0.49 | 411 | 243 | 343 | 176 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed | 14 | 14 | 322 | 298 | 0.92 | 398 | 413 | 332 | 302 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 15 | 15 | 371 | 384 | 1.03 | 621 | 574 | 419 | 399 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | release |
|---|---|---|
| hours | 0.75 | 0.75 |
| CPU seconds per minute | 30.6 | 29.1 |
| resident memory, MB, median / p95 / max | 4012 / 4234 / 4763 | 3622 / 3832 / 4312 |
| data directory at the end, MB | 882 | 924 |
| peers, median | 47 | 46 |

paired by slot, Block import, whole: 139 slots, median difference -39.70 ms, release faster in 95%

paired by slot, state transition of the block: 190 slots, median difference -20.37 ms, release faster in 98%

paired by slot, state root: 192 slots, median difference -22.98 ms, release faster in 100%

paired by slot, Epoch processing: 7 slots, median difference -829.22 ms, release faster in 100%
