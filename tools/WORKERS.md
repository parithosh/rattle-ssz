# Worker setup and rules

The integration orb is thread T-01a28af4-cfc9-77f4-918d-acf91eb4b149. It owns `specs/Lib.antt`, `refine/Lib.antt`,
`src/lib.rt`, `BUILD.bazel`, `README.md` and `tools/check-spec.sh`. A worker edits only the files its brief names,
and adds new modules by asking the integrator to list them (`pub mod X` in `specs/Lib.antt` or `refine/Lib.antt`,
`mod x;` in `src/lib.rt`). Until then, it lists them in its own copy and sends that change with its result.

## Layout

- `specs/` is the crate's own model, `Rattle.ssz.specs`. The Rust contracts in `src/` name it. It cannot import EthLib.
- `refine/` binds that model to EthLib's spec, translated into AnTT and mounted as `ml` (`ml.EthLib.Serialization.Ssz.*`).
  Every theorem that mentions EthLib lives here.
- `tools/check-spec.sh RATTLE [TREE]` checks `specs/` and `refine/` together, with only the translation's axioms
  (`Prim.Axiom.ac`, `Prim.Axiom.lem`, `ml.Base.Choice.eps`) allowed.
- `tools/gen-ethlib.sh RATTLE WORK` regenerates the translated tree from EthLib 91199f42 and `tools/translator-patches/`.

## Getting tools on a fresh orb (no bootstrap)

Download from the integration thread with `amp.download_thread_file` (through code_exec), one file at a time, into
`.amp/in/orb-backup/`:

- `kit2.tgz`: `antt`, `antt-core`, `antt/lib`, `rattle/logic` and `rattle/library/core/specs`. Unpack with:
  `mkdir -p .amp/in/orb-backup/kit && tar xzf kit2.tgz -C .amp/in/orb-backup/kit && mkdir -p .amp/in/orb-backup/kit/rattle/antt && ln -sfn ../../antt/lib .amp/in/orb-backup/kit/rattle/antt/lib`,
  then `TMPDIR=$PWD/.amp/in/orb-backup tools/check-spec.sh $PWD/.amp/in/orb-backup/kit/rattle` (about 20 s).
- `ethlib-tree.tgz`: the translated EthLib library. Extract with `tar xzf ethlib-tree.tgz -C .amp/in/orb-backup/ethlib`,
  which gives `.amp/in/orb-backup/ethlib/tree`, the default `check-spec.sh` reads.
- `base.tgz`: this repo at the integration base, for orbs that start from an older commit.

The full Rattle build (`bazel test //:ssz_test`) needs the bootstrapped compiler and about 16 GiB of memory, so
the integration orb runs it. A worker that changes `src/` sends its diff; the integrator runs bazel and
`tools/check-host.sh` and reports back any failure.

## The bar

0 rejected and 0 holes in `check-spec.sh`; no new axioms, `assume`, `unproved` modules or `--allow-holes`; no
weakened statement (no added premises, weaker conclusions, or declarations moved out of the checked set); no
vacuous contract (an `ensures` whose content is `Unit`, or that does not constrain the result); tests green.
