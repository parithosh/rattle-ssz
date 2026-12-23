# Evidence tools

`tamper.py COMMIT OUTDIR` runs negative controls. It copies the tree at COMMIT and makes one change at a time: a
broken spec, a broken refinement to EthLib, a smuggled axiom, a wrong decoder, a flipped SHA-256 constant, a changed
AVX-512 instruction, a missing check in the hash planner, four wrong bodies that weaker contracts once let through (see
the [audit](../../docs/audit-2.md)), a deleted theorem, a weakened contract. It records whether check-spec, the Rattle
build or [theorems.py](../theorems.py) rejects each, and for the reason it should. Three controls have to pass: the
unchanged tree in both checkers, and a wrong hashing schedule, which can only cost time. The newest run is in
[docs/evidence](../../docs/evidence).

Paths default to one machine's layout (`~/climb`, `~/rattle/rattle`); set `REPO`, `RATTLE`, `ETHLIB` and `DISK_CACHE` on
another. A bug in src/ needs a proof of up to 23 GB; `JOBS=2` runs two such cases at a time, and `ONLY=C1,C7` runs just
those. A full disk or too little memory also fails a build, so look at the log of a case that failed for another reason.
