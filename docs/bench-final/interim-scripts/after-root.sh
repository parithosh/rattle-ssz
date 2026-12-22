#!/usr/bin/env bash
# State decode and encode with no root, one root, or a root before every call. Waits for lean.sh, then runs alone on CPU 1.
# Raw lines: binary|setting|case|round|output of the binary (one line per output line).
cd /home/user/workspace/repo/docs/bench-final; taskset -cp 0 $$ >/dev/null; b=/home/user/workspace/repo/.amp/in/orb-backup; o=second-machine/after-root.raw
until [[ $(< run.log) == *"runner finished: lean"* ]]; do sleep 2; done
touch $HOME/timing.active; rm -f $o
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
one() { local bin=$1 set=$2 c=$3 r=$4 d=$HOME/heldout out; [ -f $HOME/ssz-benchmark/res/$c.ssz ] && d=$HOME/ssz-benchmark/res
  out=$(env $set taskset -c 1 $b/$bin $d $c $(jq -r .htr $d/$c-meta.json) 2>&1) || note "FAILED $bin $set $c"
  while IFS= read -r l; do echo "$bin|$set|$c|$r|$l"; done <<< "$out" >> $o; }
v=(0ebda3d bc903aa)
note "after-root: 12 rounds, versions alternate"
for r in {0..11}; do
  for c in electra-state-0 gloas-state-0 state-mainnet; do n=150; [ $c = state-mainnet ] && n=40
    for m in pd{a,1,r} pe{a,1,r} sd{a,1,r} se{a,1,r}; do for i in 0 1; do one after-${v[$(((r+i)%2))]} "MODE=$m N=$n" $c $r; done; done; done
  for c in electra-state-0 gloas-state-0; do for f in p m s; do for i in 0 1; do one first-${v[$(((r+i)%2))]} "FIRST=$f" $c $r; done; done; done
done
note "runner finished: after-root"; rm -f $HOME/timing.active
