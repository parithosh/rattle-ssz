#!/usr/bin/env bash
# Hourly hub check. Inputs: ~/climb/hourly/in/satN.tgz and satN.score, downloaded from each satellite's
# .amp/in/orb-backup/climb-best.tgz and climb-best/score. Satellite scores are on that orb's scale, so a
# candidate counts only when it beats that satellite's own seed (~/climb/hourly/seeds: "N seed").
# Re-evaluates up to two satellite candidates and the hub's own best on the hub (queued with the workers),
# confirms the best with a second evaluation, and publishes it to main when both hub scores beat the
# published score (~/climb/hourly/published) by at least 1%. Prints a one-line summary at the end.
set -uo pipefail
h=$HOME/climb/hourly; mkdir -p "$h/cand" "$h/in"
repo=/home/user/workspace/repo; pub=$HOME/climb/publish
published=$(cat "$h/published"); touch "$h/evaluated.txt"
# No priority flag: eval.sh waits while any priority.* exists, including for this script's own evaluations.

# eval DIR -> prints hub score, or "fail"; caches by content hash
evaluate() {
  local d=$1 key; key=$(cd "$d" && find . -type f | sort | xargs md5sum | md5sum | cut -c1-12)
  local cached; cached=$(awk -v k="$key" '$1==k{print $2}' "$h/evaluated.txt" | tail -1)
  [ -n "$cached" ] && [ "${2:-}" != fresh ] && { echo "$cached"; return; }
  local out s; out=$(cd "$d" && bash "$repo/tools/climb/eval.sh" 2>&1)
  s=$(echo "$out" | rg -o 'NANOCLIMB_SCORE[=: ]+[0-9.]+' | rg -o '[0-9.]+$' | tail -1)
  [ -z "$s" ] && { s=fail; echo "$out" | rg 'GATE FAILED' -A3 | head -4 >&2; }
  echo "$key $s" >> "$h/evaluated.txt"; echo "$s"
}

# Satellite candidates that beat their own seed, best relative gain first, at most two.
picks=$(for n in 1 2 3 4; do
  [ -f "$h/in/sat$n.tgz" ] && [ -f "$h/in/sat$n.score" ] || continue
  s=$(cat "$h/in/sat$n.score"); seed=$(awk -v n=$n '$1==n{print $2}' "$h/seeds")
  awk -v s="$s" -v b="$seed" -v n=$n 'BEGIN{ if (s+0 < b+0) printf "%.4f %d %s %s\n", s/b, n, s, b }'
done | sort -n | head -2)

results=()
while read -r ratio n s seed; do
  [ -z "${n:-}" ] && continue
  d=$h/cand/sat$n; rm -rf "$d"; mkdir -p "$d"; tar xzf "$h/in/sat$n.tgz" -C "$d"
  hs=$(evaluate "$d"); echo "satellite $n: $s on its orb (seed $seed) -> hub $hs"
  [ "$hs" != fail ] && results+=("$hs sat$n $d")
done <<< "$picks"

# The hub's own best is already a hub score.
read -r hs hd < <(bash "$pub/tools/climb/best.sh")
if [ -n "${hd:-}" ]; then echo "hub swarm best: $hs ($hd)"; d=$h/cand/hub; rm -rf "$d"; cp -r "$hd" "$d"; results+=("$hs hub $d"); fi

[ ${#results[@]} -eq 0 ] && { echo "SUMMARY: no candidates; published stays $published"; exit 0; }
read -r best src dir < <(printf '%s\n' "${results[@]}" | sort -n | head -1)
same=1; for f in $(cat "$HOME/climb/keep.txt"); do cmp -s "$dir/$f" "$pub/$f" || { same=0; break; }; done
[ $same = 1 ] && { echo "SUMMARY: best is $best from $src, the code already published ($published); nothing to do"; exit 0; }
bar=$(awk -v p="$published" 'BEGIN{printf "%.1f", p*0.99}')
if awk -v b="$best" -v t="$bar" 'BEGIN{exit !(b+0 < t+0)}'; then
  confirm=$(evaluate "$dir" fresh); echo "confirmation of $src: $confirm"
  if [ "$confirm" != fail ] && awk -v b="$confirm" -v t="$bar" 'BEGIN{exit !(b+0 < t+0)}'; then
    score=$(awk -v a="$best" -v b="$confirm" 'BEGIN{printf "%.1f", (a>b?a:b)}')
    for f in $(cat "$HOME/climb/keep.txt"); do cp "$dir/$f" "$pub/$f"; done
    base=$(mktemp -d); git -C "$repo" archive HEAD src specs proofs | tar -x -C "$base"
    if python3 "$pub/tools/climb/guard.py" "$base" "$pub" >/dev/null; then
      git -C "$pub" commit -qam "Swarm best $score: $src, hub-verified twice ($best, $confirm)

Passed the frozen evaluator twice on the hub: guard, check-spec with 0 not admitted and the three base
axioms, bazel //:ssz_test //bench:deneb, check-host and check-forks.

Amp-Thread-ID: https://ampcode.com/threads/T-01a28af4-cfc9-77f4-918d-acf91eb4b149
Co-authored-by: Amp <amp@ampcode.com>"
      git -C "$pub" push -q github climb:main && git -C "$pub" push -q origin climb:main
      echo "$score" > "$h/published"
      echo "SUMMARY: published $score from $src as $(git -C "$pub" rev-parse --short HEAD) (was $published)"
    else
      git -C "$pub" checkout -q -- src specs proofs; echo "SUMMARY: $src failed the publish guard; nothing pushed"
    fi
    rm -rf "$base"
  else echo "SUMMARY: $src scored $best but confirmation gave $confirm (bar $bar); nothing pushed"; fi
else echo "SUMMARY: best is $best from $src, not under the bar $bar (published $published); nothing pushed"; fi
