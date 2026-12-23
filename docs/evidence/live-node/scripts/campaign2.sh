#!/usr/bin/env bash
# The whole plan after the suites: timed phases with the cores swapped, shadow mode, mainnet. Restartable: a phase that
# has its .done file is skipped, and one that was cut starts over in new directories.
here=$(cd "$(dirname "$0")" && pwd); cd ~/live
say() { echo "$(date -u +%FT%TZ) $*" >> ~/live/campaign.log; echo "campaign: $*" >> ~/live.alert; }
state() { # port: the finalized state's SSZ, hashed
  curl -s -m 300 -H 'Accept: application/octet-stream' "http://127.0.0.1:$1/eth/v2/debug/beacon/states/$2" | tee >(wc -c >&2) | sha256sum | cut -c1-64; }
phase() { # NAME HOURS NET IMPL-ON-X IMPL-ON-Y
  local name=$1 hours=$2 net=$3 x=$4 y=$5 out=~/live/out/$1
  [ -f $out.done ] && return
  rm -rf $out ~/live/$name-*; mkdir -p $out; rm -f $out/stop
  $here/node.sh $name x $x $net & local a=$!
  $here/node.sh $name y $y $net & local b=$!
  sleep 130
  NET=$net python3 $here/monitor.py $out $hours $x=x:$x $y=y:$y > $out/monitor.log 2>&1
  for s in finalized justified; do
    echo "$s $x $(state 5051 $s 2>> $out/states.txt) $y $(state 5052 $s 2>> $out/states.txt)" >> $out/states.txt
  done
  kill $a $b; wait $a $b
  mkdir -p ~/live/logs/$name; for d in ~/live/$name-*; do cp $d/node.log ~/live/logs/$name/$(basename $d).log; cp $d/compared.json $out/ 2>/dev/null; rm -rf $d; done
  touch $out.done
  say "phase $name finished: $(tail -n 1 $out/monitor.log); differences: $(grep -vc ' I5 ' $out/differences.log 2>/dev/null || true); $(grep -E '^(final|just)' $out/states.txt | awk '{print $1, ($3==$5 ? "states equal" : "STATES DIFFER")}' | tr '\n' ' ')"
}
cd ~/live
until [ -f ~/live/out/p2.done ]; do sleep 5; done; sleep 4
[ -f ~/live/campaign1.stopped ] || { amp orb service stop campaign; sleep 5; pkill -x lcli; pkill -x lighthouse-swap; pkill -x lighthouse-plai; sleep 5; rm -rf ~/live/shadow-* ~/live/out/shadow; touch ~/live/campaign1.stopped; }
phase shadow 0.667 hoodi shadow plain
phase m1 0.75 mainnet plain swap
[ -x ~/bin/lighthouse-release ] && phase r1 0.75 hoodi plain release
if [ $(date -u +%H%M) -lt 0315 ]; then phase m2 0.75 mainnet swap plain; else say "no time for m2"; fi
say "all phases finished"
sleep infinity
