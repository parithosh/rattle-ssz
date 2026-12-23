# Small blocks: decode in half the time

**The proved build decodes a small block in 0.46 to 0.60 of the time it took**, block-mainnet in 0.64 and fulu-block-live in 0.80. Encoding a small block takes 0.91 to 0.97 of the time. The large state decodes about 9% faster, and the small ones as before.

A container's header is now read in a straight line, without the two vectors that `parse_fields` builds, and a list of items at offsets reads each item as soon as its end is known. Every check on the input stays. specs/Header.antt ties the new reads to `parse_fields` and `AcceptFields`, so no contract changes.

## The proved build

[proved.csv](proved.csv) has 12 paired rounds of the blocks and 24 of the states. `base` is the proved build at d0203a7, whose structs are those of b69d1e3, and `base again` a second copy of it, which shows the noise. `proved` is bab684f, and `proved _with` its methods that take a `Preset`, here `Preset::MAINNET`. The columns are medians over rounds of the time divided by the base's.

| Case | Op | base ns | base again | proved | proved _with | rounds |
|---|---|---|---|---|---|---|
| block-mainnet | decode | 14131 | 0.999 | 0.642 | 0.623 | 12 |
| fulu-block-live | decode | 6768 | 0.967 | 0.800 | 0.815 | 12 |
| electra-block-0 | decode | 2300 | 1.006 | 0.569 | 0.555 | 12 |
| electra-block-1 | decode | 1850 | 0.966 | 0.553 | 0.535 | 12 |
| electra-block-2 | decode | 2287 | 1.006 | 0.584 | 0.570 | 12 |
| electra-block-3 | decode | 2454 | 1.052 | 0.540 | 0.537 | 12 |
| electra-block-4 | decode | 1377 | 0.981 | 0.534 | 0.547 | 12 |
| fulu-block-0 | decode | 2218 | 0.983 | 0.594 | 0.582 | 12 |
| fulu-block-2 | decode | 2256 | 1.011 | 0.576 | 0.569 | 12 |
| fulu-block-4 | decode | 1404 | 0.967 | 0.496 | 0.547 | 12 |
| gloas-block-0 | decode | 1202 | 1.008 | 0.465 | 0.484 | 12 |
| gloas-block-1 | decode | 1611 | 0.992 | 0.498 | 0.492 | 12 |
| gloas-block-2 | decode | 1466 | 1.048 | 0.499 | 0.516 | 12 |
| gloas-block-3 | decode | 1505 | 0.997 | 0.512 | 0.533 | 12 |
| gloas-block-4 | decode | 1406 | 1.004 | 0.497 | 0.514 | 12 |
| state-mainnet | decode | 3048926 | 0.977 | 0.903 | 0.913 | 24 |
| electra-state-0 | decode | 177699 | 1.018 | 1.045 | 1.028 | 24 |
| gloas-state-0 | decode | 204723 | 1.036 | 1.054 | 1.060 | 24 |
| block-mainnet | encode | 7790 | 0.992 | 1.007 | 1.009 | 12 |
| fulu-block-live | encode | 4238 | 1.001 | 1.007 | 1.042 | 12 |
| electra-block-0 | encode | 1106 | 0.987 | 0.958 | 1.005 | 12 |
| electra-block-1 | encode | 760 | 1.002 | 0.972 | 1.012 | 12 |
| electra-block-2 | encode | 1034 | 0.997 | 0.957 | 0.999 | 12 |
| electra-block-3 | encode | 1162 | 1.022 | 0.919 | 0.934 | 12 |
| electra-block-4 | encode | 530 | 0.992 | 0.968 | 1.024 | 12 |
| fulu-block-0 | encode | 1049 | 0.986 | 0.937 | 0.974 | 12 |
| fulu-block-2 | encode | 1067 | 1.011 | 0.973 | 1.006 | 12 |
| fulu-block-4 | encode | 554 | 0.941 | 0.937 | 0.980 | 12 |
| gloas-block-0 | encode | 420 | 1.015 | 0.908 | 0.945 | 12 |
| gloas-block-1 | encode | 582 | 0.988 | 0.934 | 1.005 | 12 |
| gloas-block-2 | encode | 526 | 1.016 | 0.972 | 0.997 | 12 |
| gloas-block-3 | encode | 496 | 1.020 | 0.972 | 1.046 | 12 |
| gloas-block-4 | encode | 539 | 0.982 | 0.920 | 0.963 | 12 |
| state-mainnet | encode | 2602010 | 0.998 | 0.999 | 1.005 | 24 |
| electra-state-0 | encode | 188802 | 0.954 | 0.959 | 0.965 | 24 |
| gloas-state-0 | encode | 235906 | 0.988 | 0.996 | 0.978 | 24 |

**The small states are not slower.** Here their decode reads 1.05 of the base's time, and a second copy of the base reads up to 1.04. [small-states.csv](small-states.csv) has 60 more rounds with two copies of each build, on three CPUs at once: 1.01 for Electra and 1.02 for Gloas, with quartiles from 0.97 to 1.07. In a profile of electra-state-0, 92% of the time is one function that copies memory, and its instructions are the same in both builds.

## Beside Lodestar and flatssz

[rivals.csv](rivals.csv) times the unproved prototype on another machine, in the same rounds as Lodestar's Zig SSZ and flatssz: 12 rounds for blocks, 8 for states. The counts are of cases where the prototype is faster, tied (the quartiles include 1) or slower.

| Against | Decode | Encode |
|---|---|---|
| Lodestar safe, the build it ships | 18, 0, 0 | 18, 0, 0 |
| Lodestar fast | 12, 3, 3 | 7, 6, 5 |
| flatssz, 10 blocks | 10, 0, 0 | 1, 5, 4 |

Against Lodestar fast, the base won 4 decodes, tied on 1 and lost 13. The losses left are gloas-block-1, 2 and 4, by 5%, 3% and 14%.

## Three bugs in the header reads

They are C14 to C16 in `tools/evidence/tamper.py`. The proved build refuses each.

| Planted bug | What the proof can't show | Official fixtures |
|---|---|---|
| C14: an offset equal to the one before it is refused | that a refused table is wrong; it names two equal offsets | fail |
| C15: a first offset short of the header's end is accepted | that the first offset is the header's size | **all pass** |
| C16: a Fulu block body swaps two offsets | that the offsets are those of the header, in order | fail |

`tools/check-presets.sh` and `tools/check-host.sh` catch all three.

## The prototype

Nothing in this part is proved: all four programs are AVX-512 builds with `proved = False`, so they compare with each other and not with the released build.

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

### Where decoding spent its time

One decode of gloas-block-0 took 53 blocks of memory from the allocator, and now takes 21. For block-mainnet it was 530, and is now 259. Four changes account for the gain. The times come from three rounds of early versions, so read them as rough.

| Change | gloas-block-0 | electra-block-0 |
|---|---|---|
| Before | 1163 ns | 2200 ns |
| A header is read in a straight line, without the vectors of `parse_fields` | 718 ns | 1844 ns |
| A list of items at offsets reads each item as soon as its end is known, and the roots of a deposit's proof are copied at once | 606 ns | 1323 ns |
| A byte array is copied once, not into a zeroed array first | about 550 ns | about 1270 ns |

Every check on the input stays: each offset against the one before and the length, and the first against the header's size.

### Where encoding spends its time

Writing a list's items first appends zeros for each one, then puts the item over them. The prototype appends the zeros of several items together, and a run of neighbouring offsets in one append. [encode-variants.csv](encode-variants.csv) has nine rounds of these and of patched offsets, on top of the decode change.

**Patching the offsets afterwards gives nothing measurable.** Alone it was between 0.991 and 1.055 of the time with sizes computed first. The repeated size walks are cheap next to the appends, on block-mainnet too.
