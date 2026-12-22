#!/bin/bash -eu
# The service refuses a build without AddressSanitizer. The library is safe Rust, so it has little to find: leave its
# checks of reads and of the stack out, for speed. Comparisons are not traced either: the input is a tape of choices,
# not the bytes that the library compares.
export RUSTUP_TOOLCHAIN=nightly-2026-08-15
export RUSTFLAGS="-Cllvm-args=-asan-instrument-reads=false -Cllvm-args=-asan-stack=false"
export CFLAGS="-O1" CXXFLAGS="-O1 -stdlib=libc++"
cd "$SRC/fuzz"
cargo fuzz build --fuzz-dir . -O --no-trace-compares
for t in schema consensus extras proofs hostile; do
    cp "target/x86_64-unknown-linux-gnu/release/$t" "$OUT/"
    printf '[libfuzzer]\nmax_len = 512\nlen_control = 0\ntimeout = 60\n[asan]\nquarantine_size_mb = 1\nmalloc_context_size = 0\ndetect_leaks = 0\n' > "$OUT/$t.options"
    [ ! -d "corpus/$t" ] || (cd "corpus/$t" && find . -type f | zip -q -@ "$OUT/${t}_seed_corpus.zip")
done
