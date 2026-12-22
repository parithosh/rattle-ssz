#!/usr/bin/env bash
# Paired rounds on bba4519 (AVX-512): Gloas, then ties, then every other close case. One contestant at a time on CPU 1.
cd /home/user/workspace/repo; out=$PWD/docs/bench-final; sm=$out/second-machine; L=$out/run.log
R=$HOME/ssz-benchmark/res; H=$HOME/heldout; b=$HOME/bins
touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> $L; }
O=ours=$b/bba4519-avx512 S=ours-structs=$b/s-bba4519 N=libssz-native=$HOME/rc/target-native/release/libssz A=libssz-noavx=$HOME/rc/target-noavx/release/libssz D=dynamic-ssz=$b/dynssz-gloas
# go SET DIR ROUNDS CASES OPS CONTESTANTS... ; a finished step is skipped on restart
go() { local set=$1 dir=$2 n=$3 c=$4 o=$5; shift 5; local key="$set $c $o"; grep -qxF "$key" $HOME/paired.done 2>/dev/null && return
  note "paired $key ($n rounds)"; AB_RAW=$sm/$set.part python3 $out/ab.py --cpu 1 --res $dir --rounds $n --cases $c --ops $o "$@" >> $sm/$set.txt 2>> $out/stderr.log && cat $sm/$set.part >> $sm/$set.raw && echo "$key" >> $HOME/paired.done || note "FAILED paired $key"
  rm -f $sm/$set.part; }
gb=gloas-block-0,gloas-block-1,gloas-block-2,gloas-block-3,gloas-block-4; gs=${gb//block/state}; eb=${gb//gloas/electra}; es=${gs//gloas/electra}
go gloas $H 12 $gb HashTreeRoot $O $S $A $D
go gloas $H 12 $gb Marshal,Unmarshal $O $S $N $A $D
go gloas $H 8 $gs HashTreeRoot $O $S $A $D
go gloas $H 8 $gs Marshal,Unmarshal $O $S $N $A $D
go gloas $H 8 gloas-state-big HashTreeRoot $O $S $A $D
go gloas $H 8 gloas-state-big Marshal,Unmarshal $O $S $N $A $D
go close $H 12 $eb HashTreeRoot $O $S $A
go close $H 12 electra-block-2 Unmarshal $O $S $N $A
go close $R 12 block-mainnet Marshal $O $S $N $A
go close $R 12 state-minimal Marshal $O $S $N $A
note "ties done"
go close $R 12 block-mainnet,state-mainnet,state-minimal HashTreeRoot $O $S $A
go close $R 12 block-minimal HashTreeRoot $O $A
go close $H 8 $es HashTreeRoot $O $S $A
go close $H 8 $es Unmarshal $O $S $N $A
go close $H 12 $eb Marshal $O $S $N $A
go close $H 12 electra-block-0,electra-block-1,electra-block-3,electra-block-4 Unmarshal $O $S $N $A
go close $R 12 block-mainnet Unmarshal $O $S $N $A
go close $R 12 state-mainnet Marshal $O $S $N $A
go close $R 8 block-mainnet,block-minimal,state-mainnet RoundTrip $O $A
go close $H 8 $eb,$es RoundTrip $O $A
go native-root $H 2 gloas-block-0,gloas-state-0 HashTreeRoot $N $A
note "runner finished: paired"
rm -f $HOME/timing.active
