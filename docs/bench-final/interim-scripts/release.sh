#!/usr/bin/env bash
# The release's paired rounds, structs against both libssz builds, same rules as pairs-*.csv. One group per machine.
# Usage: release.sh COMMIT SHA256 BINARY OUT GROUP...    groups: deneb rattle gloas heldout fulu afterroot
# OUT holds pair.py, kinds.py and measure.sh. Writes OUT/second-machine/pairs-GROUP-COMMIT.csv and OUT/rattle-COMMIT.csv.
# Paths: HELDOUT (~/heldout), RES (~/ssz-benchmark/res), RC (~/rc: target-{native,noavx}/release/libssz), DYN (dynssz-gloas).
set -uo pipefail
v=$1 sha=$2 bin=$3 out=$4; shift 4; R=$HOME/release-bins; H=${HELDOUT:-$HOME/heldout}; D=${RES:-$HOME/ssz-benchmark/res}
note() { echo "$(date -u +%FT%TZ) release $v: $*" | tee -a $out/run.log; echo "release $v: $*" >> $HOME/bench.alert; }
[ "$(sha256sum < $bin | cut -d' ' -f1)" = $sha ] || { note "FAILED: wrong sha256"; exit 1; }
mkdir -p $R $out/second-machine; cp $bin $R/main-avx512.tmp; chmod +x $R/main-avx512.tmp; mv $R/main-avx512.tmp $R/main-avx512
[ -e ${DYN:-$HOME/bins/dynssz-gloas} ] && ln -sfn ${DYN:-$HOME/bins/dynssz-gloas} $R/dynssz-gloas
touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1
bad=0; n=0; for m in $H/*-meta.json $D/{block,state}-{mainnet,minimal}-meta.json; do f=${m%-meta.json}; [ -e $f.ssz ] && [ -e $m ] || continue
  $R/main-avx512 ${f%/*} ${f##*/} $(jq -er .htr $m) >> $out/release-validate.log 2>&1 && n=$((n+1)) || { bad=1; note "FAILED check of ${f##*/}"; }; done
[ $bad = 0 ] || { rm -f $HOME/timing.active; exit 1; }
note "bytes and roots right on $n cases; starting $*"
codec=; for o in Unmarshal Marshal; do codec+=rattle-ssz:$o,libssz-native:$o,libssz-noavx:$o,; done; J=${codec}rattle-ssz:HashTreeRoot,libssz-noavx:HashTreeRoot
pair() { BINS=$R python3 $out/pair.py $out/second-machine/pairs-$1-$v.csv $v "${@:2}" 2>> $out/stderr.log || note "FAILED pairs $1, see stderr.log"; }
dyn=dynamic-ssz:Unmarshal,dynamic-ssz:Marshal,dynamic-ssz:HashTreeRoot
for g in "$@"; do
  case $g in
    deneb) pair deneb 12 $J block-mainnet state-mainnet state-minimal;;
    gloas) pair gloas 12 $J,$dyn gloas-block-{0..4}; pair gloas 8 $J,$dyn gloas-state-{0..4} gloas-state-big;;
    heldout) pair heldout 12 $J electra-block-{0..4}; pair heldout 8 $J electra-state-{0..4};;
    fulu) pair fulu 12 $J fulu-block-live fulu-block-{0,2,4}; pair fulu 8 $J fulu-state-{sanity,100k};;
    afterroot) for l in native noavx; do ln -sfn $HOME/bins/libssz-after-$l $R/libssz-after-$l; done; k=
      for o in UnmarshalNoRoot UnmarshalAfterRoot MarshalNoRoot MarshalAfterRoot; do k+=rattle-ssz:$o,libssz-native-codec:$o,libssz-noavx:$o,; done
      pair afterroot 12 ${k%,} state-mainnet gloas-state-big;;
    rattle) t=$(mktemp -d); cp $out/kinds.py $t/; sed 's/for v in avx512 portable; do/for v in avx512; do/' $out/measure.sh > $t/measure.sh
      OUT=$t BINS=$R bash $t/measure.sh rattle > /dev/null 2>> $out/stderr.log || note "FAILED rattle: $(grep FAILED $t/run.log | head -3)"
      cp $t/rattle.csv $out/rattle-$v.csv; cp $t/roundtrip.csv $out/roundtrip-$v.csv;;
    *) note "unknown group $g";;
  esac
  [ -d $out/../../.git ] && (cd $out/../.. && git add docs/bench-final && git commit -qm "bench-final: release $v, $g" && git push -q origin bench-final || note "push failed: $g")
  note "$g done"
done
rm -f $HOME/timing.active
