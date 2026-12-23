#!/usr/bin/env bash
# Builds main.go against one checkout of dynamic-ssz: build.sh CHECKOUT SSZ_BENCHMARK OUT. The Deneb types are those of
# pk910/ssz-benchmark, the Gloas types those of dynamic-ssz's own spec tests; its own generator writes the code of both.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); dz=$1 suite=$2 out=$3; t=$dz/tests/spectests
mkdir -p "$t/parity" "$t/parity-deneb"
cp "$here/main.go" "$t/parity/"
sed 's/^package .*/package paritydeneb/' "$suite/benchmarks/dynamicssz-codegen/types.go" > "$t/parity-deneb/types.go"
rm -f "$t/parity-deneb/gen_ssz.go"
cd "$t"; bash codegen/generate.sh
(cd "$dz" && go build -o "$out.gen" ./dynssz-gen)
(cd parity-deneb && "$out.gen" -package . -types SignedBeaconBlock,BeaconBlock,BeaconState -output gen_ssz.go -legacy -with-streaming)
CGO_ENABLED=1 go build -o "$out" ./parity
