#!/usr/bin/env bash
# Writes the project that ffuzz.ai (or OSS-Fuzz's own helper) builds: the stripped library, the harnesses, their
# dependencies and a minimized corpus of each target.
#   tools/fuzz/pack.sh OUT.tar.zst
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
out=$(realpath "${1:?output file}")
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp service/* "$work/"
mkdir -p "$work/fuzz/.cargo"
./strip.sh "$work/fuzz/ssz"
cp -r Cargo.toml Cargo.lock src fuzz_targets examples "$work/fuzz/"
cargo vendor --locked "$work/fuzz/vendor" > "$work/fuzz/.cargo/config.toml" 2> /dev/null
sed -i "s|$work/fuzz/||" "$work/fuzz/.cargo/config.toml"
for t in schema consensus extras proofs hostile; do
    [ -d "corpus/$t" ] || continue
    # From a copy: a fuzzer that is still running deletes files from its corpus.
    mkdir -p "$work/fuzz/corpus/$t"
    cp -r "corpus/$t" "$work/seeds"
    "target/none/x86_64-unknown-linux-gnu/release/$t" -merge=1 "$work/fuzz/corpus/$t" "$work/seeds" 2> /dev/null
    rm -r "$work/seeds"
done
tar -C "$work" --zstd -cf "$out" .
