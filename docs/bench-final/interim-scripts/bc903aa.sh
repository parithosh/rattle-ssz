#!/usr/bin/env bash
cd /home/user/workspace/repo/docs/bench-final; b=$HOME/bins; sm=second-machine; taskset -cp 0 $$ >/dev/null; rm -f $sm/bc903aa.*
N="bc903aa=$b/bc903aa-avx512 bc903aa-structs=$b/s-bc903aa" F="f80370a=$b/f80370a-avx512 f80370a-structs=$b/s-f80370a" L="libssz-noavx=$HOME/rc/target-noavx/release/libssz"
echo "$(date -u +%FT%TZ) paired bc903aa roots (12 rounds)" >> run.log
grep '^cpu[01] ' /proc/stat > $sm/bc903aa-stat.txt
export AB_RAW=$PWD/$sm/bc903aa.raw
{ python3 ab.py --cpu 1 --res $HOME/ssz-benchmark/res --rounds 12 --cases state-mainnet --ops HashTreeRoot $N $F $L &&
python3 ab.py --cpu 1 --res $HOME/heldout --rounds 12 --cases electra-block-0 --ops HashTreeRoot $N $F $L &&
python3 ab.py --cpu 1 --res $HOME/heldout --rounds 12 --cases gloas-state-big --ops HashTreeRoot $N $L; } > $sm/bc903aa.txt 2>> stderr.log && echo "$(date -u +%FT%TZ) runner finished: bc903aa" >> run.log || echo "$(date -u +%FT%TZ) FAILED bc903aa" >> run.log
grep '^cpu[01] ' /proc/stat >> $sm/bc903aa-stat.txt
rm -f $HOME/timing.active
