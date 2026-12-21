#!/usr/bin/env bash
set -euo pipefail
source $HOME/.cargo/env
cd $HOME/rc
for v in native noavx; do
  if [ $v = native ]; then export RUSTFLAGS="-C target-cpu=native"; else export RUSTFLAGS="-C target-cpu=native -C target-feature=-avx"; fi
  export CARGO_TARGET_DIR=$HOME/rc/target-$v
  for l in lighthouse ssz-rs grandine libssz; do
    cargo build --quiet --release --locked -p $l-bench && echo "built $v $l" || echo "FAILED $v $l"
  done
done
echo RUST-DONE
