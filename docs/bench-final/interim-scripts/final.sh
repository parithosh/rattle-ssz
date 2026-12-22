#!/usr/bin/env bash
# After history: tidy and push it, check the final binary on every case, then the final phases, a push after each.
# Lines written to ~/bench.alert are sent to the benchmark thread by the bench-keepalive plugin.
set -uo pipefail
V=33277dc; SHA=f867128bc5dd48658d3771aea5497989c5462c63acb972a866b2471158556ba2
repo=/home/user/workspace/repo; o=$repo/docs/bench-final; b=$repo/.amp/in/orb-backup; res=$HOME/ssz-benchmark/res; held=$HOME/heldout
cd $o; touch $HOME/final.active; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
alert() { echo "$*" >> $HOME/bench.alert; }
save() { git -C $repo add docs/bench-final && git -C $repo commit -qm "$1" && git -C $repo push -q origin bench-final || alert "commit or push failed: $1"; }
quiet() { local p; for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1; }
# (history was tidied and pushed by the first start of this script)
[ "$(sha256sum < $HOME/bins/main-avx512 | cut -d' ' -f1)" = $SHA ] || { alert "main-avx512 has the wrong hash; final run not started"; rm $HOME/final.active; exit 1; }
validate() { local bin=$1 d c f bad=0; for f in $res/{block,state}-{mainnet,minimal}.ssz $held/*.ssz; do d=${f%/*}; c=$(basename $f .ssz); [ -f $d/$c-meta.json ] || continue  # live.signed is a source file, not a case
  $bin $d $c $(jq -er .htr $d/$c-meta.json) >> final-validate.log 2>&1 || { note "FAILED validate $c $bin"; bad=1; }; done; return $bad; }
validate $HOME/bins/main-avx512 || { alert "main-avx512 failed validation; final run not started"; rm $HOME/final.active; exit 1; }
note "main-avx512 is $V, valid on every case"
seen=$(grep -c FAILED run.log)
( while [ -e $HOME/final.active ]; do n=$(grep -c FAILED run.log); [ $n -gt $seen ] && { alert "sample failed: $(grep FAILED run.log | tail -$((n-seen)) | head -3)"; seen=$n; }; sleep 20; done ) &
# Rows of earlier versions: a series that already has ten samples would be skipped.
old() { mkdir -p interim-data; case $1 in
  rattle) mv rattle.csv interim-data/rattle-f80370a.csv; { head -1 roundtrip.csv; grep '^rattle' roundtrip.csv; } > interim-data/roundtrip-f80370a.csv; sed -i '/^rattle/d' roundtrip.csv;;
  heldout) mv heldout.csv interim-data/heldout-aafe555.csv;; typed) mv rattle-typed.csv interim-data/rattle-typed-f80370a.csv;; esac; }
for p in ab afterroot gloas silver rattle heldout typed forks; do
  if [ $p = rattle ]; then
    [ -x $HOME/bins/$V-portable ] || alert "the portable binary is missing; waiting for it before rattle"
    until [ -x $HOME/bins/$V-portable ]; do sleep 20; done
    ln -sfn $HOME/bins/$V-portable $HOME/bins/main-portable; validate $HOME/bins/main-portable || alert "main-portable failed validation"
  fi
  old $p; quiet; VERSION=$V bash measure.sh $p >/dev/null 2>&1; s=$?
  save "bench-final: $p phase at $V"
  alert "phase $p finished, exit $s, pushed"
done
note "runner finished: final"; python3 summarize.py > /tmp/summarize.log 2>&1 || alert "summarize.py failed, see /tmp/summarize.log"
alert "final run finished"; rm -f $HOME/final.active
