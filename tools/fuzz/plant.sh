#!/usr/bin/env bash
# Plants one bug at a time in the stripped library and checks that a target reports it as the invariant expected.
#   tools/fuzz/plant.sh [NAME...]    SECONDS_EACH=120 is the most a target may take
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
limit=${SECONDS_EACH:-120}
bin=target/none/x86_64-unknown-linux-gnu/release
# name | target | invariants | file | from | to   (from is fixed text and must occur)
plants=$(cat <<'TABLE'
row-cache|schema|PACK-(ROOT\|CHILD)|packed/hash.rs|let dirty = flags[2 * k] \|\| flags[2 * k + 1];|let dirty = flags[2 * k];
uniform|schema|PACK-(ROOT\|CHILD)|packed/hash.rs|let rest = if count > half { count - half } else { count };|let rest = if count >= half { half } else { count };
stream-order|schema|STREAM-(VERDICT\|VALUE)|streaming.rs|if next + 1 < self.table.len() && self.table[next + 1] < self.start { self.stuck = true; }|
stream-window|schema|STREAM-(BYTES\|LEFT)|streaming.rs|k = k.saturating_sub(w - f);|k = k.saturating_sub(w);
padding-bits|schema|DEC-VERDICT|lib.rs|last >> (n % 8) == 0|last >> (n % 8) < 2
offset-order|schema|PACK-(VERDICT\|ERROR)\|PANIC|packed.rs|if next < prev \|\| next > size|if next > size
json-canon|schema|JSON-STRICT|json.rs|if !same(&decimal(n), text) { return Err(Error::Type); }|
set-huge-list|schema|PANIC|typed.rs|height == 65 \|\| index|index
compatible-size|schema|(TYPE-[A-Z]+\|ENC-VERDICT)|codec.rs|(Schema::Vector(a, n), Schema::Vector(b, m)) => n == m && compatible(a, b)|(Schema::Vector(a, n), Schema::Vector(b, m)) => compatible(a, b)
spine-width|schema|ROOT-TREE|merkle.rs|progressive(rest, depth + 2)|progressive(rest, if depth == 4 { 5 } else { depth + 2 })
default-union|schema|DEFAULT|defaults.rs|options.split_first()|options.split_last()
helper-order|proofs|HELPERS|gindex.rs|if x < i { break; }|
branch-length|proofs|PROOF-VERDICT|lib.rs|None => return index == 1 && equal_root|None => return equal_root
multi-duplicate|proofs|MULTI-VERDICT|merkle.rs|if i < 2 \|\| !put(&mut pending, i, hash) { return false; }|put(&mut pending, i, hash);
concat|proofs|GINDEX-CONCAT|gindex.rs|prefix.checked_add(inner - scale)|prefix.checked_add(inner)
expr-order|extras|EXPR-VALUE\|PRESET-TABLE|expr.rs|if !is_product_op(c) {|if c != 42 {
config-quote|extras|PRESET-(TABLE\|SKIPPED)|expr.rs|if k < rest.len() && k + 1 + spaces(rest.split_at(k + 1).1) == rest.len()|if k < rest.len()
ext-sign|extras|EXT-VERDICT|ext.rs|let Some((first, _)) = magnitude.split_first() else { return !negative; };|let Some((first, _)) = magnitude.split_first() else { return true; };
view-default|extras|VIEW-(PROJECT\|BYTES)|views.rs|if same(&first.0, name) {\n        return Some((&first.1, value));|if first.0.len() == name.len() {\n        return Some((&first.1, value));
fork-limit|consensus|REF-(ROOT\|VERDICT)|forks.rs|8192|4096
native-field|consensus|NATIVE-ROOT|structs/fulu.rs|let r2 = self.parent_root.plan(plan);|let r2 = self.state_root.plan(plan);
native-example|consensus|NATIVE-ROOT|structs/examples.rs|plan.mix(r, 2)|plan.mix(r, 1)
TABLE
)
failed=0
while IFS= read -r line; do
    IFS=$'\x1f' read -r name target ids file from to <<< "$(sed 's/\\|/\x1e/g; s/|/\x1f/g; s/\x1e/|/g' <<< "$line")"
    [ $# = 0 ] || [[ " $* " = *" $name "* ]] || continue
    ./strip.sh ssz
    FROM=$from TO=$to python3 - "ssz/src/$file" <<'PY'
import os, sys
path = sys.argv[1]
text = open(path).read()
old, new = (os.environ[k].replace('\\n', '\n') for k in ('FROM', 'TO'))
if old not in text: sys.exit(f'{path} has no {old!r}')
open(path, 'w').write(text.replace(old, new))
PY
    cargo fuzz build --fuzz-dir . -O -s none --no-trace-compares --target-dir target/none "$target" > /tmp/plant.log 2>&1 || { tail -20 /tmp/plant.log; exit 1; }
    work=$(mktemp -d)
    "$bin/$target" "$work" -max_total_time="$limit" -max_len=512 -len_control=0 -seed=1 -artifact_prefix="$work/" > "$work/log" 2>&1 || true
    found=$(grep -aoE 'INVARIANT [A-Z-]+' "$work/log" | head -1 | cut -d' ' -f2 || true)
    [ -n "$found" ] || ! grep -qa 'panicked at' "$work/log" || found=PANIC
    n=$(grep -aoE '^#[0-9]+' "$work/log" | tail -1 || true)
    if grep -qE "^($ids)$" <<< "$found"; then echo "caught  $name: $target reports $found after ${n:-#0} runs"; else echo "MISSED  $name: $target found '${found}' in ${n:-#0} runs, expected $ids"; failed=1; fi
    rm -rf "$work"
done <<< "$plants"
./strip.sh ssz
exit $failed
