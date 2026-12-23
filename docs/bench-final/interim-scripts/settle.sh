#!/usr/bin/env bash
# After the final run: confirm the release, equal warm-up test, two history retakes, 0ebda3d against 33277dc on Gloas.
set -uo pipefail
repo=/home/user/workspace/repo; o=$repo/docs/bench-final; b=$repo/.amp/in/orb-backup; sm=$o/second-machine; B=$HOME/bins; L=/tmp/settle-build.log
cd $o; touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
alert() { echo "$*" >> $HOME/bench.alert; }
die() { note "FAILED settle: $*"; alert "settle.sh stopped: $*"; rm -f $HOME/timing.active; exit 1; }
save() { git -C $repo add docs/bench-final && git -C $repo commit -qm "$1" && git -C $repo push -q origin bench-final || alert "commit or push failed: $1"; }
quiet() { local p; for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1; }
until grep -q "runner finished: final" run.log && [ ! -e $HOME/final.active ]; do sleep 20; done; sleep 60
# Builds (no timing yet, so both CPUs).
taskset -cp 0,1 $$ >/dev/null; sudo /sbin/swapon /swapfile; source $HOME/.cargo/env
python3 $b/warm.py $HOME/rc-after/harness/src/lib.rs || die "warm-up patch, Rust"
( cd $HOME/rc-after; c() { cargo build --release --locked --offline -p libssz-bench; }
  RUSTFLAGS="-C target-cpu=native" CARGO_TARGET_DIR=$PWD/target-native c && cp target-native/release/libssz $B/warm-libssz-native &&
  RUSTC_WRAPPER=$PWD/rustc-noavx-merkle.sh RUSTFLAGS="-C target-cpu=native" CARGO_TARGET_DIR=$PWD/target-mixed c && cp target-mixed/release/libssz $B/warm-libssz-mixed &&
  RUSTFLAGS="-C target-cpu=native -C target-feature=-avx" CARGO_TARGET_DIR=$PWD/target-noavx c && cp target-noavx/release/libssz $B/warm-libssz-noavx ) > $L 2>&1 || die "libssz build, see $L"
ours() { ( cd $HOME/ar-wt && git checkout -qf --detach $1 && { [ $1 = 33277dc ] || git apply $o/bench-after-root.patch; } && python3 $b/warm.py bench/src/main.rs &&
  sed -i 's/^    processor = PROCESSOR,/&\n    proved = False,/' bench/BUILD.bazel &&
  bazel --host_jvm_args=-Xmx700m build --override_module=rattle=$HOME/rattle/rattle --jobs=1 --define=processor=avx512 //bench:deneb && rm -f $B/warm-$1 && cp -L bazel-bin/bench/deneb $B/warm-$1; s=$?; bazel shutdown; exit $s ) >> $L 2>&1; }
ours 33277dc || die "our build at 33277dc, see $L"; ours 0ebda3d || die "our build at 0ebda3d, see $L"
sudo /sbin/swapoff /swapfile; taskset -cp 0 $$ >/dev/null; sleep 30; note "settle: builds done"
# The release's binary (~/bins/next-avx512, version in ~/next.version) goes first whenever it is there.
confirm() { [ -x $B/next-avx512 ] && [ ! -e $HOME/confirm.done ] || return 0
  local v; v=$(cat $HOME/next.version); quiet; note "settle: confirm $v"; python3 $b/confirm.py $v 2>> stderr.log || alert "confirm.py stopped, exit $?"
  touch $HOME/confirm.done; note "settle: confirm done"; save "bench-final: $v against 33277dc and libssz"; alert "confirmation of $v done and pushed"; }
confirm
# Equal warm-up: as published (no extra) and with 2 s of the operation first, all three libssz builds and ours.
quiet; note "settle: warm-up test"; J=()
for w in "" +w2; do for l in native mixed noavx; do J+=("libssz-$l$w=$B/warm-libssz-$l$w"); done; J+=("ours$w=$B/warm-33277dc+s$w"); done
J+=("ours-proved=$B/33277dc-avx512+s")
python3 $b/shuf.py $sm/settle-warmup.csv 6 4 "${J[@]}" -- electra-state-{0..4}:Unmarshal gloas-state-0:Unmarshal gloas-state-3:Unmarshal state-mainnet:Unmarshal 2>> stderr.log || alert "warm-up test failed"
save "bench-final: decode with an equal warm-up"; alert "warm-up test done, pushed"
confirm
# History: only the two commits timed in a slow stretch.
python3 - <<'P' || die "history rows"
import csv, re
rows = list(csv.DictReader(open('rattle-history.csv'))); bad = lambda r: r['variant'] in ('avx512@49e2648', 'avx512@0744c7e')
for p, keep in (('discarded-history.csv', bad), ('rattle-history.csv', lambda r: not bad(r))):
    with open(p, 'w', newline='') as f:
        w = csv.DictWriter(f, rows[0], lineterminator='\n'); w.writeheader(); w.writerows(r for r in rows if keep(r))
s = open('measure.sh').read(); s, n = re.subn(r'for b in 5a547b8-portable.*?; do\n', 'for b in 0744c7e-avx512 49e2648-avx512; do\n', s, flags=re.S); assert n == 1
open('/tmp/measure-retake.sh', 'w').write(s)
P
quiet; OUT=$o bash /tmp/measure-retake.sh history >/dev/null 2>&1 || alert "history retake: exit $?"
save "bench-final: history of 49e2648 and 0744c7e retaken"; alert "history retakes done, pushed"
confirm
# 0ebda3d against 33277dc: decode of the 17 MB Gloas state, and two block roots.
quiet; note "settle: 0ebda3d against 33277dc"
P=(old=$B/0ebda3d-avx512+s new=$B/33277dc-avx512+s)
python3 $b/shuf.py $sm/settle-gloas.csv 16 1 ${P[@]} -- gloas-state-big:Unmarshal 2>> stderr.log || alert "gloas proved failed"
python3 $b/shuf.py $sm/settle-gloas.csv 16 2 old-unproved=$B/warm-0ebda3d+s new-unproved=$B/warm-33277dc+s -- gloas-state-big:UnmarshalNoRoot 2>> stderr.log || alert "gloas alone failed"
python3 $b/shuf.py $sm/settle-gloas.csv 12 3 ${P[@]} -- gloas-block-0:HashTreeRoot gloas-block-2:HashTreeRoot 2>> stderr.log || alert "gloas blocks failed"
save "bench-final: 0ebda3d against 33277dc on Gloas"; alert "0ebda3d against 33277dc on Gloas done, pushed"
until [ -e $HOME/confirm.done ]; do confirm; sleep 10; done
note "runner finished: settle"; rm -f $HOME/timing.active
