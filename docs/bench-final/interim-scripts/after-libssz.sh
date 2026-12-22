#!/usr/bin/env bash
# State decode and encode with no root and with a root before every call: rattle-ssz structs at 0ebda3d beside both libssz
# builds, rotating order, alone on CPU 1. Then the root itself, against the libssz build without AVX.
# libssz-native is the native build with only its hashing crate compiled without AVX (rustc-noavx-merkle.sh): the plain
# native build takes about 10 s per root here, and the root is off the clock.
# Raw lines: binary|setting|case|round|output of the binary. libssz's loop: after-libssz.patch.
cd /home/user/workspace/repo/docs/bench-final; b=/home/user/workspace/repo/.amp/in/orb-backup; o=second-machine/after-libssz.raw
touch $HOME/timing.active; rm -f $o second-machine/after-libssz-roots.raw
for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
one() { local n=$1 bin=$2 m=$3 c=$4 r=$5 d=$HOME/heldout out; [ -f $HOME/ssz-benchmark/res/$c.ssz ] && d=$HOME/ssz-benchmark/res
  out=$(env MODE=$m N=40 taskset -c 1 $bin $d $c $(jq -r .htr $d/$c-meta.json) 2>&1) || note "FAILED $n $m $c"
  while IFS= read -r l; do echo "$n|MODE=$m N=40|$c|$r|$l"; done <<< "$out" >> $o; }
names=(0ebda3d-structs libssz-native libssz-noavx); bins=($b/after-0ebda3d $HOME/bins/after-libssz-native-root-noavx $HOME/bins/after-libssz-noavx)
note "after-libssz: 12 rounds, three binaries rotate"; echo "steal before $(head -1 /proc/stat)" >> $b/after-libssz.stat
for c in state-mainnet gloas-state-big; do for r in {0..11}; do for m in sda sdr sea ser; do for i in 0 1 2; do k=$(((r+i)%3)); one ${names[$k]} ${bins[$k]} $m $c $r; done; done; done
  python3 silver/pair2.py second-machine/after-libssz-roots.raw 12 0ebda3d-structs:HashTreeRoot,libssz-noavx:HashTreeRoot $c 2>> stderr.log || note "FAILED after-libssz roots $c"; done
c=state-mainnet; o=second-machine/after-libssz-builds.raw; rm -f $o; for r in {0..5}; do for m in sda sea; do for i in 0 1; do [ $(((r+i)%2)) = 0 ] && one plain-native $HOME/bins/after-libssz-native $m $c $r || one mixed $HOME/bins/after-libssz-native-root-noavx $m $c $r; done; done; done
echo "steal after $(head -1 /proc/stat)" >> $b/after-libssz.stat
note "runner finished: after-libssz"; rm -f $HOME/timing.active
