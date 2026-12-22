| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 737 | 680 | 176 | 129 | 0.73 | 355 | 328 | 209 | 175 |
|   state transition of the block | 634 | 634 | 61.9 | 26.1 | 0.42 | 100 | 57.0 | 64.2 | 29.9 |
|   state root | 634 | 634 | 31.7 | 11.7 | 0.37 | 46.1 | 22.3 | 33.2 | 13.7 |
|   block root | 103 | 46 | 0.19 | 0.33 | 1.73 | 0.59 | 0.92 | 0.24 | 0.40 |
|   catch-up of the parent state | 634 | 634 | 0.002 | 0.002 | 1.09 | 0.003 | 0.003 | 0.002 | 0.002 |
|   database write | 634 | 634 | 1.59 | 2.42 | 1.52 | 3.44 | 6.56 | 37.7 | 32.0 |
|   after execution, before attestable | 634 | 634 | 22.6 | 23.3 | 1.03 | 30.6 | 40.5 | 27.6 | 27.3 |
| Block from gossip, whole task | 634 | 634 | 213 | 169 | 0.79 | 449 | 382 | 295 | 239 |
| Payload envelope import | 633 | 633 | 2.31 | 2.34 | 1.01 | 9.46 | 5.87 | 8.34 | 5.28 |
| Payload envelope from gossip, whole task | 649 | 647 | 29.8 | 30.5 | 1.03 | 58.7 | 55.3 | 37.1 | 34.9 |
| Epoch processing | 23 | 21 | 2443 | 1669 | 0.68 | 3020 | 1803 | 2489 | 1619 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 2,617 | 2,616 | 21.8 | 22.2 | 1.02 | 46.3 | 47.3 | 40.8 | 38.6 |
| Fork choice, after a new head | 634 | 634 | 0.056 | 0.059 | 1.05 | 0.22 | 0.77 | 23.3 | 21.4 |
| Attestation, gossip check (b) | 420,349 | 471,601 | 2.53 | 2.52 | 1.00 | 4.81 | 4.80 | 1.74 | 1.70 |
| Attestation, whole task (b) | 417,369 | 470,196 | 2.53 | 2.53 | 1.00 | 4.81 | 4.80 | 1.83 | 1.81 |
| Attestation batch, whole task (b) | 37,087 | 40,982 | 3.71 | 3.62 | 0.98 | 17.5 | 11.5 | 5.59 | 5.11 |
| Aggregate, gossip check (b) | 210,215 | 187,975 | 2.58 | 2.61 | 1.01 | 4.90 | 4.96 | 0.53 | 0.68 |
| Aggregate, whole task (b) | 210,215 | 187,975 | 2.60 | 2.64 | 1.01 | 4.93 | 5.15 | 0.61 | 0.79 |
| Aggregate batch, whole task (b) | 8,819 | 9,567 | 12.8 | 12.2 | 0.96 | 48.9 | 49.2 | 16.1 | 16.2 |
| Payload attestation, gossip check (b) | 305,537 | 305,433 | 2.53 | 2.55 | 1.01 | 4.81 | 4.85 | 1.94 | 2.10 |
| Data column, gossip check (b) | 1,968 | 2,265 | 5.73 | 7.34 | 1.28 | 19.5 | 22.7 | 5.75 | 7.50 |
| Attestations observed in a block | 634 | 634 | 1.59 | 1.85 | 1.17 | 5.06 | 5.08 | 2.02 | 2.25 |
| Database: state to diff buffer (encode) (b) | 48 | 48 | 375 | 154 | 0.41 | 487 | 197 | 364 | 158 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed (b) | 42 | 42 | 365 | 296 | 0.81 | 493 | 390 | 321 | 309 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 44 | 44 | 472 | 409 | 0.87 | 719 | 468 | 487 | 434 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 2.25 | 2.25 |
| CPU seconds per minute | 35.3 | 34.8 |
| resident memory, MB, median / p95 / max | 4204 / 4358 / 5135 | 3880 / 4083 / 4507 |
| data directory at the end, MB | 978 | 1025 |
| peers, median | 49 | 48 |

paired by slot, Block import, whole: 509 slots, median difference -43.15 ms, swap faster in 94%

paired by slot, state transition of the block: 605 slots, median difference -32.55 ms, swap faster in 100%

paired by slot, state root: 604 slots, median difference -19.18 ms, swap faster in 100%

paired by slot, Epoch processing: 21 slots, median difference -780.01 ms, swap faster in 100%
