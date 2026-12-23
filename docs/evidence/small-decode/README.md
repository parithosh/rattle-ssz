# Small blocks: an unproved prototype

**Decoding a small block takes about half the time**, and encoding one 3 to 10% less. The three states stay within 3%, which these rounds can't tell from noise. Nothing here is proved: all four programs are AVX-512 builds with `proved = False`, so they compare with each other and not with the released build.

[prototype.csv](prototype.csv) has 12 paired rounds of 18 cases. [rounds.py](rounds.py) ran them, each case on one CPU and the programs in rotating order. `base` is origin/cand at 309b25d. The other columns are the median over rounds of the variant's time divided by the base's.

| Case | Op | base ns | decode | encode | both | rounds |
|---|---|---|---|---|---|---|
| block-mainnet | decode | 14079 | 0.625 | 1.003 | 0.630 | 12 |
| fulu-block-live | decode | 6540 | 0.813 | 1.018 | 0.834 | 12 |
| electra-block-0 | decode | 2187 | 0.564 | 1.007 | 0.542 | 12 |
| electra-block-1 | decode | 1780 | 0.551 | 1.011 | 0.544 | 12 |
| electra-block-2 | decode | 2286 | 0.567 | 0.984 | 0.557 | 12 |
| electra-block-3 | decode | 2398 | 0.547 | 1.011 | 0.525 | 12 |
| electra-block-4 | decode | 1322 | 0.542 | 0.978 | 0.528 | 12 |
| fulu-block-0 | decode | 2162 | 0.574 | 1.006 | 0.557 | 12 |
| fulu-block-2 | decode | 2257 | 0.574 | 0.990 | 0.571 | 12 |
| fulu-block-4 | decode | 1316 | 0.530 | 1.004 | 0.538 | 12 |
| gloas-block-0 | decode | 1192 | 0.462 | 1.018 | 0.452 | 12 |
| gloas-block-1 | decode | 1617 | 0.476 | 0.988 | 0.473 | 12 |
| gloas-block-2 | decode | 1448 | 0.499 | 0.992 | 0.498 | 12 |
| gloas-block-3 | decode | 1538 | 0.472 | 0.990 | 0.489 | 12 |
| gloas-block-4 | decode | 1426 | 0.491 | 0.988 | 0.485 | 12 |
| state-mainnet | decode | 2894749 | 0.989 | 1.040 | 0.980 | 12 |
| electra-state-0 | decode | 172155 | 0.969 | 0.990 | 1.017 | 12 |
| gloas-state-0 | decode | 202484 | 1.005 | 1.016 | 1.027 | 12 |
| block-mainnet | encode | 7654 | 1.008 | 1.002 | 1.001 | 12 |
| fulu-block-live | encode | 4188 | 0.989 | 0.999 | 1.003 | 12 |
| electra-block-0 | encode | 1054 | 1.014 | 0.957 | 0.964 | 12 |
| electra-block-1 | encode | 738 | 1.030 | 0.979 | 0.972 | 12 |
| electra-block-2 | encode | 1040 | 1.001 | 0.936 | 0.945 | 12 |
| electra-block-3 | encode | 1106 | 1.012 | 0.924 | 0.930 | 12 |
| electra-block-4 | encode | 530 | 0.994 | 0.929 | 0.924 | 12 |
| fulu-block-0 | encode | 994 | 1.022 | 0.978 | 0.967 | 12 |
| fulu-block-2 | encode | 1038 | 1.011 | 0.964 | 0.953 | 12 |
| fulu-block-4 | encode | 520 | 1.008 | 0.947 | 0.933 | 12 |
| gloas-block-0 | encode | 398 | 0.987 | 0.912 | 0.898 | 12 |
| gloas-block-1 | encode | 578 | 0.988 | 0.910 | 0.915 | 12 |
| gloas-block-2 | encode | 513 | 1.007 | 0.940 | 0.950 | 12 |
| gloas-block-3 | encode | 486 | 1.018 | 0.964 | 0.933 | 12 |
| gloas-block-4 | encode | 539 | 0.958 | 0.912 | 0.923 | 12 |
| state-mainnet | encode | 3194504 | 0.994 | 0.995 | 0.989 | 12 |
| electra-state-0 | encode | 176077 | 1.001 | 1.009 | 1.013 | 12 |
| gloas-state-0 | encode | 225010 | 1.008 | 1.010 | 1.005 | 12 |

## Where decoding spent its time

One decode of gloas-block-0 took 53 blocks of memory from the allocator, and now takes 21. For block-mainnet it was 530, and is now 259. Four changes account for the gain. The times come from three rounds of early versions, so read them as rough.

| Change | gloas-block-0 | electra-block-0 |
|---|---|---|
| Before | 1163 ns | 2200 ns |
| A header is read in a straight line, without the vectors of `parse_fields` | 718 ns | 1844 ns |
| A list of items at offsets reads each item as soon as its end is known, and the roots of a deposit's proof are copied at once | 606 ns | 1323 ns |
| A byte array is copied once, not into a zeroed array first | about 550 ns | about 1270 ns |

Every check on the input stays: each offset against the one before and the length, and the first against the header's size.

## Where encoding spends its time

Writing a list's items first appends zeros for each one, then puts the item over them. The prototype appends the zeros of several items together, and a run of neighbouring offsets in one append. [encode-variants.csv](encode-variants.csv) has nine rounds of these and of patched offsets, on top of the decode change.

**Patching the offsets afterwards gives nothing measurable.** Alone it was between 0.991 and 1.055 of the time with sizes computed first. The repeated size walks are cheap next to the appends, on block-mainnet too.
