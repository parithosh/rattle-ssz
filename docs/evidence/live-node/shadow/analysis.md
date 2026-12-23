| ms | n, plain | n, shadow | median, plain | median, shadow | ratio | p95, plain | p95, shadow | mean, plain | mean, shadow |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole (b) | 254 | 376 | 164 | 2723 | 16.65 | 456 | 3159 | 175 | 1569 |
|   state transition of the block | 188 | 188 | 50.7 | 24.1 | 0.48 | 98.7 | 55.9 | 56.1 | 29.0 |
|   state root | 188 | 188 | 32.7 | 2831 | 86.53 | 53.3 | 3064 | 35.1 | 2854 |
|   block root | 66 | 188 | 0.19 | 0.42 | 2.24 | 0.59 | 0.78 | 0.27 | 0.45 |
|   catch-up of the parent state | 188 | 188 | 0.002 | 0.002 | 0.91 | 0.002 | 0.003 | 0.002 | 74.6 |
|   database write | 188 | 188 | 1.74 | 3.81 | 2.19 | 3.79 | 6.16 | 28.8 | 27.2 |
|   after execution, before attestable | 188 | 188 | 22.1 | 22.3 | 1.01 | 35.8 | 28.7 | 29.2 | 26.0 |
| Block from gossip, whole task | 188 | 188 | 213 | 2988 | 14.06 | 475 | 3446 | 287 | 3187 |
| Payload envelope import | 188 | 189 | 1.95 | 2.63 | 1.34 | 6.74 | 5.29 | 9.92 | 19.5 |
| Payload envelope from gossip, whole task | 189 | 190 | 13.8 | 0.28 | 0.02 | 48.3 | 0.44 | 26.2 | 0.75 |
| Epoch processing | 6 | 22 | 2372 | 1750 | 0.74 | 2800 | 2425 | 2423 | 1706 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 776 | 777 | 21.4 | 21.2 | 0.99 | 44.8 | 44.5 | 41.4 | 38.2 |
| Fork choice, after a new head | 188 | 188 | 0.054 | 0.056 | 1.03 | 0.54 | 0.23 | 21.4 | 20.2 |
| Attestation, gossip check (b) | 128,216 | 359,889 | 2.54 | 2.52 | 0.99 | 4.82 | 4.79 | 1.71 | 1.08 |
| Attestation, whole task (b) | 126,602 | 193,542 | 2.54 | 2.51 | 0.99 | 4.82 | 4.77 | 1.80 | 0.35 |
| Attestation batch, whole task (b) | 10,635 | 1,724 | 3.84 | 2.90 | 0.76 | 17.8 | 17.3 | 5.84 | 5.09 |
| Aggregate, gossip check (b) | 51,955 | 75,921 | 2.61 | 2.56 | 0.98 | 4.95 | 4.86 | 0.66 | 1.16 |
| Aggregate, whole task (b) | 51,955 | 73,673 | 2.63 | 2.58 | 0.98 | 5.00 | 4.90 | 0.77 | 1.21 |
| Aggregate batch, whole task (b) | 3,211 | 777 | 14.4 | 6.96 | 0.48 | 63.0 | 21.9 | 18.5 | 13.4 |
| Payload attestation, gossip check (b) | 90,669 | 168,584 | 2.54 | 2.50 | 0.98 | 4.83 | 4.76 | 2.02 | 0.91 |
| Data column, gossip check (b) | 624 | 496 | 4.64 | 3.40 | 0.73 | 19.5 | 9.12 | 5.39 | 3.73 |
| Attestations observed in a block | 188 | 188 | 1.66 | 1.92 | 1.16 | 5.69 | 5.72 | 2.21 | 2.52 |
| Database: state to diff buffer (encode) (b) | 11 | 11 | 403 | 226 | 0.56 | 862 | 268 | 411 | 227 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed (b) | 11 | 11 | 422 | 332 | 0.79 | 908 | 381 | 406 | 331 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 12 | 12 | 513 | 414 | 0.81 | 828 | 634 | 542 | 454 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | shadow |
|---|---|---|
| hours | 0.67 | 0.67 |
| CPU seconds per minute | 35.6 | 61.7 |
| resident memory, MB, median / p95 / max | 4031 / 4168 / 5108 | 3955 / 4441 / 4541 |
| data directory at the end, MB | 910 | 876 |
| peers, median | 48 | 48 |

paired by slot, Block import, whole: 114 slots, median difference -150.43 ms, shadow faster in 87%

paired by slot, state transition of the block: 188 slots, median difference -24.85 ms, shadow faster in 100%

paired by slot, state root: 188 slots, median difference +2796.42 ms, shadow faster in 0%

paired by slot, Epoch processing: 6 slots, median difference -786.97 ms, shadow faster in 100%
