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
# libssz for the afterroot phase, from a patched copy of the harness, so the binaries of rust.csv stay as they were.
# Its native build compiles only the hashing crates without AVX: a root takes about 10 s in the plain native build.
here=$(cd "$(dirname "$0")" && pwd); after=$HOME/rc-after
mkdir -p "$after" "$HOME/bins"; cp -r $(ls | grep -v '^target-') "$after"/
cp $HOME/rc/harness/src/lib.rs "$after/harness/src/lib.rs"; patch -s -p1 -d "$after" < "$here/rust-after-root.patch"; cd "$after"
RUSTC_WRAPPER=$here/rustc-noavx-merkle.sh RUSTFLAGS="-C target-cpu=native" CARGO_TARGET_DIR=$after/target-mixed cargo build --quiet --release --locked -p libssz-bench
RUSTFLAGS="-C target-cpu=native -C target-feature=-avx" CARGO_TARGET_DIR=$after/target-noavx cargo build --quiet --release --locked -p libssz-bench
cp target-mixed/release/libssz $HOME/bins/libssz-after-native; cp target-noavx/release/libssz $HOME/bins/libssz-after-noavx
echo RUST-DONE
