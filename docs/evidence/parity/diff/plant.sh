#!/usr/bin/env bash
# Plants one bug at a time in a copy of the stripped library and shows that the comparison finds it:
#   plant.sh WORKDIR DYNAMIC_SSZ      (after run.sh's setup). Prints each bug, and the disagreements in one batch.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); work=$1 theirs=$2
bugs=(
  'bitvector padding ignored|codec.rs|if !crate::bitvector_padding(last, n) { return Err(Error::Length); }|'
  'first offset not checked|lib.rs|pos <= bytes.len() \&\& first == pos|pos <= bytes.len() \&\& first >= pos'
  'a list may hold one item too many|codec.rs|if count > max {|if count > max.saturating_add(1) {'
  'sizes round down|tags.rs|if x.top % x.bottom == 0 { floor } else { floor + 1 }|floor'
  'a negative zero is a big integer|ext.rs|return !negative;|return true;'
  'a missing constant is no fallback|tags.rs|Reading::Unknown => Some(\*default)|Reading::Unknown => None'
  'progressive trees grow twofold|merkle.rs|progressive(rest, depth + 2)|progressive(rest, depth + 1)'
  'a view takes fields in the order of the data|views.rs|if same(\&first.0, name) {$|if true {'
)
for bug in "${bugs[@]}"; do
    IFS='|' read -r name file from to <<< "$bug"
    copy=$work/plant; rm -rf "$copy"; mkdir -p "$copy"
    cp -r "$here"/{Cargo.toml,Cargo.lock,src,ssz,gen.py,main.go,run.sh,target} "$copy/"
    before=$(md5sum < "$copy/ssz/src/$file")
    sed -i "s@$from@$to@" "$copy/ssz/src/$file"
    [ "$before" != "$(md5sum < "$copy/ssz/src/$file")" ] || { echo "$name: not planted"; continue; }
    (cd "$copy" && cargo +nightly-2026-08-15 build --release --bin parity-diff 2>&1 | grep -E '^error' )
    mkdir -p "$work/planted"; ln -sf "$work/dynssz-gen" "$work/planted/dynssz-gen"
    "$copy/run.sh" 9001 100 100 "$work/planted" "$theirs" > /dev/null 2>&1
    echo "$name: $(grep -c '"what"' "$work/planted/9001.jsonl") reports, $(grep -c INVARIANT "$work/planted/9001.err") of our own invariants, $(grep -c 'a size does not resolve' "$work/planted/9001.err") sizes that don't resolve$(grep -q panicked "$work/planted/9001.err" && echo ', and the library panics')"
done
