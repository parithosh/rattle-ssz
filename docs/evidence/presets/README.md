# Native structs on a preset of their own

[devnet.yaml](../../../tools/presets/devnet.yaml) is a preset file in which none of the 38 numbers is mainnet's or the minimal preset's. `tools/check-presets.sh` gives the native structs and our run-time codec the same bytes under it, and both must accept or refuse alike, write the bytes back and give one root. The run-time schemas come from the file by another way than the structs' `Preset`: `eval` reads each bound's expression from consensus-specs.

Testing is by swarm. Each case draws each feature with probability one half: empty, short and full lists, bytes of 0 and of 0xff, a bound that is one too large or too small, a value of another preset, and six kinds of damage. A failure prints the set. Each accepted value is also encoded and rooted under another preset, which must refuse it exactly where the run-time codec does.

With 1,000 cases a type and seed 11 (`tools/check-presets.sh 1000 11`), over the 166 types that a preset changes, **no case differs**:

| Preset | Accepted by both | Refused by both | Of the accepted, refused by both under another preset |
|---|---|---|---|
| devnet.yaml | 92,058 | 73,942 | 57,949, under minimal |
| minimal | 92,281 | 73,719 | 56,834, under devnet |
| mainnet, a twentieth of the cases | 4,774 | 3,526 | 2,455, under minimal |

It also draws 100 presets at random. The structs' `Preset` held 54 of them, and their 166 types then agreed with the run-time codec on 6 cases each. It refused the other 46, each for a vector without an item. In the same run, `mainnet` and `minimal` read from consensus-specs' own files equal `Preset::MAINNET` and `Preset::MINIMAL`, and the methods with `minimal` agree with those that take a preset.

## Beside dynamic-ssz

[run.sh](run.sh) gives the custom preset's cases to dynamic-ssz v1.4.0 too, on the Go types of its own spec tests, with its generated code and by reflection. Its types hold a bit vector as whole bytes and fix two limits, so these runs use [whole-bytes.yaml](whole-bytes.yaml). With 21 slots per historical root, for one, the Go type of Gloas's state accepted a set padding bit in `execution_payload_availability`, which our structs refuse. **Over the 95 types that both have, no case differs.** Two runs of 200 cases a type, seeds 1 and 2:

| Seed | Accepted by both | Refused by both | Differ | Past a limit that the Go type doesn't state |
|---|---|---|---|---|
| 1 | 11,280 | 7,587 | 0 | 133 |
| 2 | 11,164 | 7,706 | 0 | 130 |

Our structs refuse more in one place, by the specification: a Gloas progressive list past its limit. The Go types state no limit there, and the last column counts those cases.

## Two bugs that no known preset shows

Both are in `tools/evidence/tamper.py` as C12 and C13. With either, all 49,708 official fixtures still pass, and `tools/check-presets.sh` stops at a case of devnet.yaml.

| Planted bug | Why mainnet and minimal hide it |
|---|---|
| C12: a bit vector's width rounds down, `n / 8` | Their sync committees fill whole bytes |
| C13: a decoded Fulu state counts its slashings by `SLOTS_PER_HISTORICAL_ROOT` | It equals `EPOCHS_PER_SLASHINGS_VECTOR` in both |

Rattle's proved build refuses both. For C12 it leaves the goal that the width is `1 + (n - 1) / 8`. C13 also breaks the generated proof, which names the call that the bug replaces. With that name corrected in the proof, a trial still refuses it, and names numbers for which it can't show the claim: `EPOCHS_PER_SLASHINGS_VECTOR` other than `SLOTS_PER_HISTORICAL_ROOT`.

## Mainnet's speed

[pair.py](pair.py) times three contestants in rotating order on one CPU: the build before presets (`816893e`), and at `d0203a7` the methods that take `minimal` and those that take a `Preset`, here `Preset::MAINNET`. Both programs are proved AVX-512 builds. [timings.csv](timings.csv) has nine rounds of eight cases, and [timings-summary.csv](timings-summary.csv) the medians.

In nine rounds, 20 of the 24 ratios of the methods with `minimal` to the old build are at most 1.02. The other four are between 1.021 and 1.030. [control.csv](control.csv) times those cells for 20 rounds, beside a second copy of the old program, whose ratio shows the noise:

| Case | The old build again | `minimal: bool` | `_with` |
|---|---|---|---|
| Electra state, decode | 0.978 | 0.984 | 0.989 |
| Electra state, encode | 0.997 | 1.018 | 0.981 |
| Gloas block, encode | 0.970 | 1.005 | 1.075 |
| Gloas state, decode | 0.984 | 1.014 | 0.961 |
| Fulu state, decode | 1.029 | 1.001 | 1.009 |

So the methods with `minimal` are within 2% of the old build. Those with a `Preset` are within 5% of them, except to encode this small Gloas block of 7 KB: 442 ns against 412, since the limits and widths are read at run time.
