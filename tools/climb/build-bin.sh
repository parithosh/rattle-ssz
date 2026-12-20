#!/usr/bin/env bash
# Build the Deneb bench binary for a candidate tree and copy it to OUT, through the hub's warm
# evaluation checkout (proofs and contracts are checked as part of the build).
# Usage: build-bin.sh CANDIDATE_DIR OUT   (CANDIDATE_DIR holds the keep files, as in eval.sh)
set -euo pipefail
cand=$(realpath "$1"); out=$(realpath -m "$2")
repo=${CLIMB_EVAL_DIR:-/home/user/workspace/repo}
climb=${CLIMB_HOME:-/home/user/climb}
rattle=${RATTLE:-/home/user/rattle/rattle}
keep=$(cat "$climb/keep.txt")
exec 9>"$climb/eval.lock"
flock 9
cd "$repo"
trap 'git -C "$repo" checkout -q -- $keep' EXIT
for f in $keep; do cp "$cand/$f" "$repo/$f"; done
source "$HOME/.cargo/env"
taskset -c "${CLIMB_BUILD_CPUS:-2-15}" "$HOME/.cargo/bin/bazel" build --override_module=rattle="$rattle" --define=processor="${CLIMB_PROCESSOR:-avx512}" //bench:deneb \
    > "$out.build.log" 2>&1 || { tail -40 "$out.build.log"; exit 1; }
mkdir -p "$(dirname "$out")"; rm -f "$out"; cp -L bazel-bin/bench/deneb "$out"
echo "built $out"
