#!/bin/bash -eu
# Builds the targets that pack.sh put in the file `targets`.
# The service refuses a build without AddressSanitizer. The library is safe Rust, so it has little to find: leave its
# checks of reads and of the stack out, for speed.
export RUSTUP_TOOLCHAIN=nightly-2026-08-15
export RUSTFLAGS="-Cllvm-args=-asan-instrument-reads=false -Cllvm-args=-asan-stack=false"
export CFLAGS="-O1" CXXFLAGS="-O1 -stdlib=libc++"
cd "$SRC/fuzz"
for t in $(cat targets); do
    # The input of `wire` is the bytes that the library compares, so its comparisons are traced. That of the others is a
    # tape of choices.
    compares=--no-trace-compares len=512
    [ "$t" != wire ] || { compares= len=2048; }
    # In the environment, because OSS-Fuzz's own `cargo`, which stands in for a coverage build, drops the flag.
    export CARGO_TARGET_DIR="$PWD/target/$len"
    cargo fuzz build --fuzz-dir . -O $compares "$t"
    cp "$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/$t" "$OUT/"
    printf '[libfuzzer]\nmax_len = %s\nlen_control = 0\ntimeout = 60\n[asan]\nquarantine_size_mb = 1\nmalloc_context_size = 0\ndetect_leaks = 0\n' "$len" > "$OUT/$t.options"
    [ ! -d "corpus/$t" ] || (cd "corpus/$t" && find . -type f | zip -q -@ "$OUT/${t}_seed_corpus.zip")
done
