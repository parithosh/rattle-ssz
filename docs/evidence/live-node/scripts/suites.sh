#!/usr/bin/env bash
# suites.sh plain|swap: Lighthouse's own beacon_chain, store and network suites, with its Makefile's commands.
. ~/.cargo/env
who=$1; [ $who = plain ] && cd ~/work/lh-rc2 || cd ~/work/swap/lighthouse
[ $who = swap ] && export RUSTC_BOOTSTRAP=rattle_ssz
export CARGO_TARGET_DIR=$HOME/t/test-$who NEXTEST_HIDE_PROGRESS_BAR=1
export NEXTEST_TEST_THREADS=${THREADS:-8}
out=~/live/suites/$who; mkdir -p $out
run() { # name, fork, cargo nextest arguments
  local name=$1 fork=$2; shift 2
  [ -f $out/$name-$fork.exit ] && return
  FORK_NAME=$fork cargo nextest run --release --no-fail-fast "$@" > $out/$name-$fork.log 2>&1
  echo $? > $out/$name-$fork.exit
  grep -E 'Summary|error(\[|:)' $out/$name-$fork.log | tail -n2 | sed "s/^/$who $name $fork: /" >> ~/live/suites/summary.txt
}
F=
run store none --features "$F" -p store
for fork in gloas fulu; do
  run beacon_chain $fork --features "fork_from_env,slasher/lmdb,$F" -p beacon_chain --lib --test beacon_chain_tests
  run beacon_chain_minimal $fork --features "fork_from_env,slasher/lmdb,spec-minimal,$F" -p beacon_chain --lib --test beacon_chain_spec_minimal_tests
done
for fork in gloas fulu phase0; do
  run network $fork --features "fork_from_env,fake_crypto,$F" -p network -E 'not (test(/^sync::/) | test(/^service::tests::/) | test(/^persisted_dht::tests::/))'
  run network_minimal $fork --features "fork_from_env,fake_crypto,spec-minimal,$F" -p network -E 'test(/^sync::/) | test(/^service::tests::/) | test(/^persisted_dht::tests::/)'
  run network_crypto $fork --features "fork_from_env,spec-minimal,$F" -p network crypto_on
done
echo "$who finished $(date -u +%T)" >> ~/live/suites/summary.txt
