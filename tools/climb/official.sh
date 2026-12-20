#!/usr/bin/env bash
# Official SSZ benchmark run on this orb (the standard machine), holding the evaluator's lock so nothing else
# times on core 0: pk910/ssz-benchmark's Go suite fresh, then rattle-ssz's tools/bench.sh on a given commit.
# Usage: official.sh COMMIT OUTDIR
set -uo pipefail
commit=$1; out=$2; mkdir -p "$out"
repo=/home/user/workspace/repo; climb=/home/user/climb; suite=$HOME/ssz-benchmark
touch $HOME/climb/priority.go; exec 9>"$climb/eval.lock"; flock 9
echo "lock taken $(date -u +%T)" > "$out/progress.txt"
export PATH=$HOME/go/bin:$HOME/.cargo/bin:$PATH
(cd "$suite" && git checkout -q fbd020269a39962ce196a31262a2f8ab1efeac23 && rm -f ./*_results.txt && \
  GOTOOLCHAIN=go1.25.0 CGO_ENABLED=1 BENCH_CPUS=1 BENCH_COUNT=10 scripts/run-benchmarks.sh) > "$out/go-suite.log" 2>&1
echo "go suite exit=$? $(date -u +%T)" >> "$out/progress.txt"
cp "$suite"/*_results.txt "$out/" 2>/dev/null
# Build the commit's bench binary in the evaluator's checkout (its cache), then restore the checkout.
keep=$(cat "$climb/keep.txt")
git -C "$repo" fetch -q github main 2>/dev/null
git -C "$repo" archive "$commit" $keep | tar -x -C "$repo"
(cd "$repo" && bazel build --override_module=rattle=$HOME/rattle/rattle --define=processor=avx512 //bench:deneb) > "$out/build.log" 2>&1
echo "build exit=$? $(date -u +%T)" >> "$out/progress.txt"
rm -f "$out/deneb.bin"; cp -L "$repo/bazel-bin/bench/deneb" "$out/deneb.bin"
git -C "$repo" checkout -q -- $keep
# tools/bench.sh, with the prebuilt binary: four fixtures x three ops x COUNT samples on CPU 1.
res=$suite/res
for case in block-mainnet block-minimal state-mainnet state-minimal; do
  root=$(jq -er .htr "$res/$case-meta.json")
  for op in Marshal Unmarshal HashTreeRoot; do
    for ((i=0; i<10; i++)); do taskset -c 1 "$out/deneb.bin" "$res" "$case" "$root" "$op"; done
  done
done > "$out/rattle.txt" 2>&1
echo "rattle exit=$? $(date -u +%T)" >> "$out/progress.txt"
python3 "$repo/tools/bench-results.py" "$out" "$out/rattle.txt" > "$out/comparison.csv" 2> "$out/compare.err"
echo "done $(date -u +%T)" >> "$out/progress.txt"
rm -f $HOME/climb/priority.go
