#!/usr/bin/env bash
cd /home/user/workspace/repo/docs/bench-final; b=$HOME/bins; sm=second-machine
touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
rm -f $sm/versions.* 
# /proc/stat every 2 s: time cpu user nice system idle iowait irq softirq steal
( while :; do awk -v t=$(date +%s.%N) '/^cpu[01] /{print t,$1,$2,$3,$4,$5,$6,$7,$8,$9}' /proc/stat; sleep 2; done > $sm/versions-cpustat.txt ) & mon=$!
C="bba4519=$b/bba4519-avx512 bba4519-structs=$b/s-bba4519 aafe555=$b/aafe555-avx512 aafe555-structs=$b/s-aafe555 f80370a=$b/f80370a-avx512 f80370a-structs=$b/s-f80370a libssz-noavx=$HOME/rc/target-noavx/release/libssz"
echo "$(date -u +%FT%TZ) paired versions state-mainnet, electra-state-0 roots (12 rounds)" >> run.log
export AB_RAW=$PWD/$sm/versions.raw
python3 ab.py --cpu 1 --res $HOME/heldout --rounds 12 --cases electra-state-0 --ops HashTreeRoot $C > $sm/versions.txt 2>> stderr.log && python3 ab.py --cpu 1 --res $HOME/ssz-benchmark/res --rounds 12 --cases state-mainnet --ops HashTreeRoot $C >> $sm/versions.txt 2>> stderr.log && echo "$(date -u +%FT%TZ) runner finished: versions" >> run.log || echo "$(date -u +%FT%TZ) FAILED versions" >> run.log
kill $mon
rm -f $HOME/timing.active
