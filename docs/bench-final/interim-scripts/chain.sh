#!/usr/bin/env bash
# Finish typed on f80370a, swap in aafe555 (AVX-512), pair its roots with libssz, then heldout and ties.
cd /home/user/workspace/repo; out=$PWD/docs/bench-final; L=$out/run.log
R=$HOME/ssz-benchmark/res; H=$HOME/heldout; n=$HOME/bins/aafe555-avx512
touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> $L; }
bash $out/measure.sh typed || { note "FAILED typed, chain stopped"; exit 1; }
if [ ! -x $n ]; then
  [ "$(sha256sum histbins-aafe555-avx512 | cut -c1-16)" = 711fc89d448e322d ] || { note "FAILED aafe555 hash"; exit 1; }
  chmod +x histbins-aafe555-avx512; bad=0
  for c in block-mainnet block-minimal state-mainnet state-minimal electra-block-{0..4} fulu-block-{0..4} electra-state-{0..4}; do
    d=$R; [[ $c = *-*-[0-9] ]] && d=$H
    o=$(taskset -c 1 ./histbins-aafe555-avx512 $d $c $(jq -r .htr $d/$c-meta.json) 2>&1) && grep -q 'structs validated' <<< "$o" || { bad=1; note "FAILED validate aafe555 $c"; }
  done
  [ $bad = 0 ] || exit 1
  mv histbins-aafe555-avx512 $n
fi
ln -sfn $n $HOME/bins/main-avx512.tmp && mv -T $HOME/bins/main-avx512.tmp $HOME/bins/main-avx512
printf '#!/bin/sh\nSSZ_STRUCTS=1 exec %s "$@"\n' $n > $HOME/bins/structs-avx512; chmod +x $HOME/bins/structs-avx512
note "main-avx512 is now aafe555, validated on 4 Deneb and 15 held-out cases; rattle and typed rows are f80370a, heldout and ties are aafe555"
if [ ! -f $out/second-machine/roots-aafe555.done ]; then
  rm -f $out/second-machine/roots-aafe555.*
  export AB_RAW=$out/second-machine/roots-aafe555.raw
  B="ours=$n ours-structs=$HOME/bins/structs-avx512 libssz-noavx=$HOME/rc/target-noavx/release/libssz"
  note "paired roots aafe555"
  { python3 $out/ab.py --cpu 1 --res $R --rounds 12 --cases block-mainnet,block-minimal --ops HashTreeRoot $B
    python3 $out/ab.py --cpu 1 --res $H --rounds 12 --cases electra-block-0,electra-block-4 --ops HashTreeRoot $B; } > $out/second-machine/roots-aafe555.txt 2>> $out/stderr.log
  unset AB_RAW; touch $out/second-machine/roots-aafe555.done; note "paired roots done"
fi
bash $out/measure.sh heldout ties
note "runner finished: rattle typed heldout ties"
rm -f $HOME/timing.active
