#!/usr/bin/env bash
# Print "<score> <dir>" for the best candidate a nanoclimb run holds: live legs' checkpoints
# (scratch/host-leg-*/best_candidate) and finished legs' island bests (islands/island-NN/best, scored in state.json).
# Usage: best.sh [STATE_DIR]   (default ~/climb/ws/.nanoclimb)
state=${1:-$HOME/climb/ws/.nanoclimb}
{
  for f in "$state"/scratch/host-leg-*/best_score.json; do
    [ -f "$f" ] && echo "$(jq -r .score "$f") $(dirname "$f")/best_candidate"
  done
  jq -r '.islands[] | "\(.best_score) \(.island)"' "$state/state.json" 2>/dev/null | while read -r score island; do
    d=$(printf '%s/islands/island-%02d/best' "$state" "$island")
    [ -d "$d" ] && [ "$score" != null ] && echo "$score $d"
  done
} | sort -n | head -1
