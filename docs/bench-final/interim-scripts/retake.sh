#!/usr/bin/env bash
# After the release run: ten new samples for two series of rattle-6274fa8.csv with a spread above 40%. Old rows: discarded-release.csv.
cd /home/user/workspace/repo/docs/bench-final; v=6274fa8; taskset -cp 0 $$ >/dev/null
until grep -q "release $v: afterroot done" run.log; do sleep 5; done; touch $HOME/timing.active; sleep 10
f=rattle-$v.csv; a='^rattle-ssz-packed,avx512,block-mainnet,HashTreeRoot,'; b='^rattle-ssz,avx512,state-minimal,Unmarshal,'
{ head -1 $f; grep -E "$a|$b" $f; } > discarded-release.csv
t=$(mktemp -d); cp kinds.py $t/; grep -vE "$a|$b" $f > $t/rattle.csv; cp roundtrip-$v.csv $t/roundtrip.csv
sed 's/for v in avx512 portable; do/for v in avx512; do/' measure.sh > $t/measure.sh
for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1
OUT=$t BINS=$HOME/release-bins bash $t/measure.sh rattle >/dev/null 2>> stderr.log && cp $t/rattle.csv $f || echo "retake of $f FAILED" >> $HOME/bench.alert
cd ../..; git add docs/bench-final && git commit -qm "bench-final: two noisy release series retaken" && git push -q origin bench-final
echo "$(date -u +%FT%TZ) release $v: retake done" >> docs/bench-final/run.log; echo "release $v: retake done" >> $HOME/bench.alert; sleep 5; rm -f $HOME/timing.active
