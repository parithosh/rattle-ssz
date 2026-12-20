#!/usr/bin/env bash
# Frozen nanoclimb evaluator. Run from a candidate tree (the frozen base plus the worker's keep files).
# Gates, in order, each fatal: guard (no statement or public contract removed or weakened), check-spec
# (0 not admitted, only the three base axioms), bazel //:ssz_test //bench:deneb (every contract proved,
# every test passes, at least as many tests), check-host (fixtures), check-forks (768 fork fixtures).
# Builds with --define=processor=${CLIMB_PROCESSOR:-avx512}; the proofs of both bodies of each asm fn are checked
# in every build, and check-host and check-forks run the portable bodies under host rustc.
# Then times the Deneb suite on CPU ${CLIMB_CPU:-1} and prints NANOCLIMB_SCORE (lower is better):
# 1000 x geometric mean over the 12 cases of max(ours / best competitor, 0.8).
set -euo pipefail
cand=$(pwd)
repo=${CLIMB_EVAL_DIR:-/home/user/workspace/repo}
climb=${CLIMB_HOME:-/home/user/climb}
rattle=${RATTLE:-/home/user/rattle/rattle}
keep=$(cat "$climb/keep.txt")
exec 9>"$climb/eval.lock"
flock 9
# An official benchmark run (it creates ~/climb/priority.<name>) goes first: hand the lock back until it is done.
while compgen -G "$climb/priority.*" >/dev/null; do flock -u 9; sleep 15; flock 9; done
cd "$repo"
restore() { git -C "$repo" checkout -q -- $keep; }
trap restore EXIT
fail() { echo "GATE FAILED: $1"; [ -n "${2:-}" ] && tail -n "${3:-40}" "$2" | cut -c1-300; exit 1; }
log=$climb/logs; mkdir -p "$log"; rm -f "$log"/*

# The candidate's keep files go into the fixed evaluation tree, so the Bazel cache is reused.
for f in $keep; do
    [ -f "$cand/$f" ] || fail "missing keep file $f"
    cp "$cand/$f" "$repo/$f"
done

base=$climb/base-src; rm -rf "$base"; mkdir -p "$base"
git -C "$repo" archive HEAD src specs proofs | tar -x -C "$base"
python3 "$repo/tools/climb/guard.py" "$base" "$repo" > "$log/guard.txt" || fail "guard" "$log/guard.txt"

TMPDIR=$climb/tmp; mkdir -p "$TMPDIR"; export TMPDIR
tools/check-spec.sh "$rattle" "$climb/ethlib/tree" > "$log/spec.txt" 2>&1 || fail "check-spec" "$log/spec.txt"
rg -q ' 0 not, ' "$log/spec.txt" || fail "check-spec: declarations not admitted" "$log/spec.txt"
axioms=$(rg -o 'axiom: \S+' "$log/spec.txt" | sort -u | tr '\n' ' ')
[ "$axioms" = "axiom: Prim.Axiom.ac axiom: Prim.Axiom.lem axiom: ml.Base.Choice.eps " ] || fail "axioms changed: $axioms"

source "$HOME/.cargo/env"
taskset -c "${CLIMB_BUILD_CPUS:-2-15}" "$HOME/.cargo/bin/bazel" test --override_module=rattle="$rattle" --define=processor="${CLIMB_PROCESSOR:-avx512}" //:ssz_test //bench:deneb \
    > "$log/bazel.txt" 2>&1 || { rg -n '^(error|ERROR)' -A12 "$log/bazel.txt" | head -60 > "$log/bazel-err.txt"; fail "bazel (contracts, proofs or tests)" "$log/bazel-err.txt" 60; }
passed=$(rg -o '[0-9]+ passed, 0 failed' bazel-testlogs/ssz_test/test.log | rg -o '^[0-9]+' | tail -1)
[ "${passed:-0}" -ge "$(cat "$climb/min-tests.txt")" ] || fail "only ${passed:-0} tests passed"

tools/check-host.sh "$climb/fixtures/ssz" > "$log/host.txt" 2>&1 || fail "check-host" "$log/host.txt"
tools/check-forks.sh "$climb/cst" > "$log/forks.txt" 2>&1 || fail "check-forks" "$log/forks.txt"
rg -q 'validated 768 fork fixtures' "$log/forks.txt" || fail "check-forks: fixtures not validated" "$log/forks.txt"

# Timing: three samples per case, each at least one second of work, the median counts.
rm -f "$climb/deneb.bin"; cp -L bazel-bin/bench/deneb "$climb/deneb.bin"
res=$climb/res
: > "$log/bench.txt"
for case in block-mainnet block-minimal state-mainnet state-minimal; do
    root=$(jq -er .htr "$res/$case-meta.json")
    for op in HashTreeRoot Marshal Unmarshal; do
        for i in 1 2 3; do
            taskset -c "${CLIMB_CPU:-1}" "$climb/deneb.bin" "$res" "$case" "$root" "$op" | sed "s/^/$case /" >> "$log/bench.txt" \
                || fail "bench $case $op" "$log/bench.txt"
        done
    done
done
python3 "$repo/tools/climb/score.py" "$climb/competitors.csv" "$log/bench.txt"
