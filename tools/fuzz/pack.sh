#!/usr/bin/env bash
# Writes the project that ffuzz.ai (or OSS-Fuzz's own helper) builds: the stripped library, the harnesses, their
# dependencies and a minimized corpus of each target, which needs the target built here.
#   tools/fuzz/pack.sh OUT.tar.zst [TARGET...]
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
out=$(realpath "${1:?output file}")
shift
cd "$(dirname "$0")"
rm -f "$out"
[ -d ssz ] || ./strip.sh ssz
[ $# -gt 0 ] || set -- schema consensus extras proofs hostile wire cached
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp service/* "$work/"
mkdir -p "$work/fuzz/.cargo"
./strip.sh "$work/fuzz/ssz"
cp -r Cargo.toml Cargo.lock src fuzz_targets examples "$work/fuzz/"
cargo vendor --locked "$work/fuzz/vendor" > "$work/fuzz/.cargo/config.toml" 2> /dev/null
sed -i "s|$work/fuzz/||" "$work/fuzz/.cargo/config.toml"
echo "$@" > "$work/fuzz/targets"
for t in "$@"; do
    dir=target/none
    [ "$t" != wire ] || dir=target/wire
    [ -d "corpus/$t" ] || continue
    # From a copy: a fuzzer that is still running deletes files from its corpus.
    mkdir -p "$work/fuzz/corpus/$t"
    cp -r "corpus/$t" "$work/seeds"
    "$dir/x86_64-unknown-linux-gnu/release/$t" -merge=1 -max_len=2048 "$work/fuzz/corpus/$t" "$work/seeds" 2> /dev/null
    rm -r "$work/seeds"
done
tar -C "$work" --zstd -cf "$out" .
