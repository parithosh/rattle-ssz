# Evidence tools

- `tamper.py COMMIT OUTDIR`: negative controls. Copies the tree at COMMIT, makes one change at a time
  (a broken spec, a broken refinement to EthLib, a smuggled axiom, a wrong decoder, a flipped SHA-256
  constant, a changed AVX-512 instruction, a deleted theorem, a weakened contract) and records whether
  check-spec, the Rattle build or the statement guard rejects it. The controls rerun the unchanged tree.
  The run on 49e2648 is in `docs/evidence/tamper-49e2648/`: both controls pass and all 10 breaks are caught.
- `proofs.py`, `bench.py`, `common.py`: build the proof ledger and benchmark pages from those logs and
  from `tools/climb/official.sh` output, in the Stone theme of parithosh/design-language-collection.

Paths default to the hub orb's layout (`~/climb`, `~/rattle/rattle`); edit them for another machine.
