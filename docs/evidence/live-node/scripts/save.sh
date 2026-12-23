#!/usr/bin/env bash
# save.sh PHASE A B: analyse a finished phase and copy its data into the repository.
set -e; p=$1; d=~/workspace/repo/docs/evidence/live-node/$p; mkdir -p $d
here=$(dirname "$0"); python3 $here/analyze.py ~/live/out/$p $2 $3 | tee $d/analysis.md
cp ~/live/out/$p/{slots.csv,finality.csv,states.txt,counts.json,monitor.log} $d/; cp ~/live/out/$p/{differences.log,compared.json} $d/ 2>/dev/null || true
for f in ~/live/out/$p/*.prom ~/live/out/$p/usage.csv; do gzip -9 -c $f > $d/$(basename $f).gz; done
for n in $2 $3; do gzip -9 -c ~/live/out/$p/samples-$n.csv > $d/samples-$n.csv.gz; done
grep -hE ' (WARN|ERROR|CRIT) ' ~/live/logs/$p/*.log | cut -c1-170 | sed -E 's/^.{20}//; s/[0-9a-f]{8,}/H/g; s/[0-9]+/N/g' | sort | uniq -c | sort -rn | head -n 25 > $d/warnings.txt
du -sh $d
