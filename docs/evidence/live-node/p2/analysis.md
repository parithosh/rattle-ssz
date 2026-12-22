| ms | n, plain | n, swap | median, plain | median, swap | ratio | p95, plain | p95, swap | mean, plain | mean, swap |
|---|---|---|---|---|---|---|---|---|---|
| Block import, whole | 767 | 657 | 199 | 129 | 0.65 | 389 | 285 | 233 | 173 |
|   state transition of the block | 625 | 625 | 71.9 | 25.8 | 0.36 | 124 | 53.0 | 76.3 | 29.1 |
|   state root | 625 | 625 | 35.6 | 11.5 | 0.32 | 54.4 | 20.5 | 37.8 | 12.9 |
|   block root | 142 | 32 | 0.19 | 0.34 | 1.82 | 0.73 | 0.58 | 0.31 | 0.34 |
|   catch-up of the parent state | 625 | 625 | 0.002 | 0.002 | 1.07 | 0.003 | 0.003 | 5.33 | 0.005 |
|   database write | 625 | 625 | 1.78 | 2.33 | 1.31 | 4.66 | 4.88 | 41.1 | 31.9 |
|   after execution, before attestable | 625 | 625 | 25.4 | 23.6 | 0.93 | 45.8 | 33.8 | 32.5 | 27.0 |
| Block from gossip, whole task | 625 | 625 | 248 | 164 | 0.66 | 499 | 367 | 344 | 236 |
| Payload envelope import | 624 | 624 | 2.60 | 2.24 | 0.86 | 21.6 | 5.14 | 15.3 | 7.38 |
| Payload envelope from gossip, whole task | 660 | 670 | 31.1 | 30.2 | 0.97 | 78.4 | 50.0 | 35.0 | 31.6 |
| Epoch processing | 36 | 21 | 2998 | 1952 | 0.65 | 3643 | 2166 | 2968 | 1831 |
| Epoch cache | no samples |
| Fork choice, whole (b) | 2,601 | 2,599 | 24.9 | 22.6 | 0.91 | 49.8 | 47.7 | 43.0 | 41.1 |
| Fork choice, after a new head | 625 | 625 | 0.059 | 0.061 | 1.02 | 1.33 | 0.73 | 24.5 | 24.1 |
| Attestation, gossip check (b) | 411,391 | 438,030 | 2.54 | 2.53 | 0.99 | 4.83 | 4.80 | 1.88 | 1.62 |
| Attestation, whole task (b) | 402,827 | 437,205 | 2.55 | 2.53 | 0.99 | 4.85 | 4.81 | 1.99 | 1.74 |
| Attestation batch, whole task (b) | 43,656 | 42,127 | 4.22 | 3.51 | 0.83 | 17.8 | 9.97 | 6.03 | 4.85 |
| Aggregate, gossip check (b) | 187,951 | 181,951 | 2.61 | 2.60 | 0.99 | 4.97 | 4.94 | 0.65 | 0.66 |
| Aggregate, whole task (b) | 187,581 | 181,948 | 2.64 | 2.63 | 1.00 | 5.26 | 4.99 | 0.76 | 0.78 |
| Aggregate batch, whole task (b) | 10,002 | 10,096 | 13.4 | 11.1 | 0.83 | 48.1 | 48.1 | 16.5 | 15.1 |
| Payload attestation, gossip check (b) | 303,076 | 300,989 | 2.58 | 2.53 | 0.98 | 4.90 | 4.82 | 2.27 | 1.96 |
| Data column, gossip check (b) | 1,987 | 1,479 | 6.08 | 5.60 | 0.92 | 21.8 | 20.1 | 6.47 | 5.74 |
| Attestations observed in a block | 625 | 625 | 1.72 | 1.76 | 1.02 | 4.68 | 4.79 | 2.10 | 2.10 |
| Database: state to diff buffer (encode) (b) | 51 | 52 | 386 | 180 | 0.47 | 681 | 283 | 407 | 175 |
| Database: diff buffer to state (decode) | no samples |
| Database: diff computed (b) | 40 | 40 | 386 | 329 | 0.85 | 800 | 422 | 368 | 337 |
| Database: state compressed | no samples |
| Database: fork choice encoded | 45 | 45 | 444 | 437 | 0.99 | 577 | 639 | 454 | 464 |
| Database: hot blocks replayed | no samples |

(b): quantiles interpolated in Lighthouse's histogram buckets; (m): quantiles of means between scrapes; else exact observations.

| usage | plain | swap |
|---|---|---|
| hours | 2.25 | 2.25 |
| CPU seconds per minute | 39.8 | 34.0 |
| resident memory, MB, median / p95 / max | 4220 / 4385 / 5272 | 3846 / 4032 / 4910 |
| data directory at the end, MB | 944 | 957 |
| peers, median | 47 | 48 |

paired by slot, Block import, whole: 425 slots, median difference -65.50 ms, swap faster in 90%

paired by slot, state transition of the block: 515 slots, median difference -42.82 ms, swap faster in 99%

paired by slot, state root: 517 slots, median difference -23.02 ms, swap faster in 100%

paired by slot, Epoch processing: 17 slots, median difference -888.30 ms, swap faster in 100%
