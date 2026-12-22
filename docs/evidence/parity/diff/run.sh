#!/usr/bin/env bash
# One batch: run.sh SEED TYPES CASES WORKDIR DYNAMIC_SSZ. Writes WORKDIR/SEED.jsonl (disagreements, then the counts) and
# WORKDIR/SEED.err (our own invariants). Build first: tools/package-crate.sh docs/evidence/parity/diff/ssz, then
# `cargo +nightly-2026-08-15 build --release` here, and `go build -o WORKDIR/dynssz-gen ./dynssz-gen` in DYNAMIC_SSZ.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
seed=$1 types=$2 cases=$3 work=$4 theirs=$5
dir=$work/batch-$seed; mkdir -p "$dir/types"; cd "$dir"
cp "$here/main.go" .
cp "$theirs/go.sum" .
printf 'module parity\n\ngo 1.26\n\nrequire github.com/pk910/dynamic-ssz v0.0.0\n\nreplace github.com/pk910/dynamic-ssz => %s\n' "$theirs" > go.mod
python3 "$here/gen.py" "$seed" "$types" .
export GOFLAGS=-mod=mod
go mod tidy 2> /dev/null
"$work/dynssz-gen" -package ./types -types "$(cat names)" -output types/gen_ssz.go -with-streaming -with-extended-types > gen.log 2>&1 || { echo "{\"seed\":$seed,\"generator\":\"failed\"}" > "$work/$seed.jsonl"; cp gen.log "$work/$seed.gen.log"; exit 1; }
go build -o pd . 2> build.log || { echo "{\"seed\":$seed,\"generated code\":\"does not compile\"}" > "$work/$seed.jsonl"; cp build.log "$work/$seed.build.log"; exit 1; }
"$here/target/release/parity-diff" schemas.jsonl "$cases" "$seed" 2> "$work/$seed.err" | ./pd schemas.jsonl > "$work/$seed.jsonl" 2> "$work/$seed.go.err"
cp schemas.jsonl "$work/$seed.schemas.jsonl"
cd "$work"; rm -rf "$dir"
