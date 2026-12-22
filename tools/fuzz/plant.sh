#!/usr/bin/env bash
# Plants one bug at a time in the stripped library and checks that a target reports it as the invariant expected.
#   tools/fuzz/plant.sh [NAME...]    SECONDS_EACH=120 is the most a target may take
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
limit=${SECONDS_EACH:-120}
bin=x86_64-unknown-linux-gnu/release
# name | target | invariants | file | from | to   (from is fixed text and must occur)
plants=$(cat <<'TABLE'
row-cache|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|let dirty = flags[2 * k] \|\| flags[2 * k + 1];|let dirty = flags[2 * k];
uniform|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|let rest = if count > half { count - half } else { count };|let rest = if count >= half { half } else { count };
stream-order|schema|STREAM-(VERDICT\|VALUE)|streaming.rs|if next + 1 < self.table.len() && self.table[next + 1] < self.start { self.stuck = true; }|
stream-window|schema|STREAM-(BYTES\|LEFT)|streaming.rs|k = k.saturating_sub(w - f);|k = k.saturating_sub(w);
padding-bits|schema|DEC-VERDICT|lib.rs|last >> (n % 8) == 0|last >> (n % 8) < 2
offset-order|schema|PACK-(VERDICT\|ERROR)\|PANIC|packed.rs|if next < prev \|\| next > size|if next > size
json-canon|schema|JSON-STRICT|json.rs|if !crate::equal_root(&decimal(n), text) { return Err(Error::Type); }|
set-huge-list|schema|PANIC|typed.rs|height == 65 \|\| index|index
compatible-size|schema|(TYPE-[A-Z]+\|ENC-VERDICT)|codec.rs|(Schema::Vector(a, n), Schema::Vector(b, m)) => n == m && compatible(a, b)|(Schema::Vector(a, n), Schema::Vector(b, m)) => compatible(a, b)
spine-width|schema|ROOT-TREE|merkle.rs|progressive(rest, depth + 2)|progressive(rest, if depth == 4 { 5 } else { depth + 2 })
default-union|schema|DEFAULT|defaults.rs|options.split_first()|options.split_last()
helper-order|proofs|HELPERS|gindex.rs|out.push(gindex_sibling(index));|out.insert(0, gindex_sibling(index));
branch-length|proofs|PROOF-VERDICT|lib.rs|None => return index == 1 && equal_root|None => return equal_root
multi-duplicate|proofs|MULTI-VERDICT|merkle.rs|if i < 2 \|\| !put(&mut pending, i, hash) { return false; }|put(&mut pending, i, hash);
concat|proofs|GINDEX-CONCAT|gindex.rs|prefix.checked_add(inner - scale)|prefix.checked_add(inner)
expr-order|extras|EXPR-(VALUE\|TYPE)\|PRESET-TABLE|expr.rs|if !is_product_op(c) {|if c != 42 {
config-quote|extras|PRESET-(TABLE\|SKIPPED)|expr.rs|if k < rest.len() && k + 1 + spaces(rest.split_at(k + 1).1) == rest.len()|if k < rest.len()
ext-sign|extras|EXT-VERDICT|ext.rs|let Some((first, _)) = magnitude.split_first() else { return !negative; };|let Some((first, _)) = magnitude.split_first() else { return true; };
view-default|extras|VIEW-(PROJECT\|BYTES)|views.rs|if same(&first.0, name) {\n        return Some((&first.1, value));|if first.0.len() == name.len() {\n        return Some((&first.1, value));
fork-limit|consensus|REF-(ROOT\|VERDICT)|forks.rs|8192|4096
native-field|consensus|NATIVE-ROOT|structs/fulu.rs|let r2 = self.parent_root.plan(plan);|let r2 = self.state_root.plan(plan);
native-example|consensus|NATIVE-ROOT|structs/examples.rs|plan.mix(r, 2)|plan.mix(r, 1)
native-gloas|consensus|NATIVE-ROOT|structs/gloas.rs|let r2 = self.parent_root.plan(plan);|let r2 = self.state_root.plan(plan);
gloas-limit|consensus|NATIVE-VERDICT|forks.rs|list(gloas_attester_slashing(minimal), 1usize)|list(gloas_attester_slashing(minimal), 2usize)
held-window|schema|STREAM-(BYTES\|LEFT)|streaming.rs|append_window(out, &self.ahead, self.used, n);|append_window(out, &self.ahead, 0, n);
small-stretch|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|self.chain(top, high + 1, depth)|self.chain(top, high, depth)
small-parts|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|nodes.push(self.leaf(rows[refs[i].index]));|nodes.push(self.leaf(rows[refs[0].index]));
wire-bits|wire|DEC-VERDICT\|REF-VERDICT\|PANIC|lib.rs|if size == 0 \|\| size > u32::MAX as usize \|\| last == 0 {|if size == 0 \|\| size > u32::MAX as usize {
wire-selector|wire|DEC-VERDICT\|PACK-(VERDICT\|ERROR)|codec.rs|let option = match self.option(id) { Ok(s) => s, Err(e) => return Err(e) };\n                match option.decode_valid(tail) {\n                    Ok(v) => Ok(Value::CompatibleSelected|let option = match self.option(if id == 86 { 2 } else { id }) { Ok(s) => s, Err(e) => return Err(e) };\n                match option.decode_valid(tail) {\n                    Ok(v) => Ok(Value::CompatibleSelected
cached-slot|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|self.hash = None;\n        match &mut self.kids {\n            None => self.items.slot(i),|match &mut self.kids {\n            None => self.items.slot(i),
cached-halves|cached|(LIST\|STATE)-[A-Z]+\|PANIC|cached.rs|if room::<T>(l.depth, len) > left {|if room::<T>(l.depth, len) >= left {
cached-with|cached|LIST-[A-Z]+\|STATE-[A-Z]+|cached.rs|if left.is_none() && right.is_none() { return None; }|if left.is_none() { return None; }
cached-kept-order|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|let a = l.plan(plan, refs);\n                let b = r.plan(plan, refs);|let b = r.plan(plan, refs);\n                let a = l.plan(plan, refs);
cached-spine|cached|(LIST\|STATE)-(LOOK\|ROOT)\|PANIC|cached.rs|let mut t = Node::leaf(Vec::new(), 2 * self.trees.len() as u32);|let mut t = Node::leaf(Vec::new(), 2 * self.trees.len().min(2) as u32);
cached-relimit|cached|STATE-(LOOK\|ROOT)|cached.rs|let root = if list.limit == limit {|let root = if list.limit >= limit {
cached-committee|cached|STATE-(LOOK\|ROOT)|cached.rs|self.value = Arc::new(value);\n        self.hash = None;|self.value = Arc::new(value);
cached-share|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|let l = match left { Some(x) => Arc::new(x), None => l.clone() };|let l = match left { Some(mut x) => { x.hash = l.hash; Arc::new(x) } None => l.clone() };
cached-top|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|let len = self.node.len + 1;\n        self.top = None;|let len = self.node.len + 1;
cached-tall|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|raise(pair(root, padding(from)), from + 1, to)|raise(pair(root, padding(from.min(38))), from + 1, to)
cached-spine-top|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|self.top = None;\n        *lend(&mut self.trees, i) = x;|*lend(&mut self.trees, i) = x;
cached-page|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached/pages.rs|while k > 0 {|while k > 1 {
cached-page-low|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached/pages.rs|if !same_run(x, y) { inner.touch(j); }|if !same_run(x, y) && j < 63 { inner.touch(j); }
cached-page-keep|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached/pages.rs|works[p].inner.keep(k, &roots[q]);|works[p].inner.keep(k, &roots[q & 7]);
view-field|consensus|BORROW-VALUE|borrowed/fulu.rs|pub fn excess_blob_gas(&self) -> u64\n    {\n        self.field::<u64>(16)|pub fn excess_blob_gas(&self) -> u64\n    {\n        self.field::<u64>(15)
view-offset|consensus|BORROW-(VERDICT\|ERROR)\|PANIC|borrowed.rs|if first == 0 \|\| bytes.len() < first \|\| first % 4 != 0 { return Err(Error::Offset); }|if first == 0 \|\| bytes.len() < first { return Err(Error::Offset); }
view-error|consensus|BORROW-ERROR|borrowed.rs|if next < prev \|\| next > size {|if next > size {
view-item|consensus|BORROW-(VALUE\|STRUCT)\|PANIC|borrowed.rs|let start = offset_at(self.bytes, 4 * i);|let start = offset_at(self.bytes, if i == 2 { 0 } else { 4 * i });
walk-mask|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE\|PANIC|packed/hash.rs|if !*active { return false; }\n        rest = more;\n    }\n    mask.len() == n|rest = more;\n    }\n    mask.len() >= n
walk-limit|schema|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|let node = self.run_of(&bytes, ceil(*max, 256), false, stack);|let node = self.run_of(&bytes, ceil(*max, 255), false, stack);
small-cached|cached|(LIST\|STATE)-(LOOK\|ROOT)|cached.rs|if l.hash.is_none() { Arc::make_mut(l).root(); }|if l.hash.is_none() { Arc::make_mut(l).root(); Arc::make_mut(l).hash = Some([1; 32]); }
TABLE
)
# Two that take luck or a fuzzer that solves for its input: one word out of 2^64, and offsets that stand in one
# relation. Ten minutes of local fuzzing find neither. ONLY_DEEP=1 plants them instead.
deep=$(cat <<'TABLE'
deep-word|wire|PACK-(ROOT\|CHILD)\|ROOT-VALUE|packed/hash.rs|        let index = self.rows.len();\n        self.rows.push(data);|        let index = self.rows.len();\n        let data = if u64::from_le_bytes(data[..8].try_into().unwrap()) == 0x9e3779b97f4a7c15 { [1; 32] } else { data };\n        self.rows.push(data);
deep-offsets|wire|DEC-VERDICT|codec.rs|        let parts = match crate::parse_fields(&widths, bytes)|        if let Self::List(_, _) = self {\n            let at = \|i: usize\| crate::offset(bytes, 4 * i).unwrap_or(0);\n            if count == 5 && at(1) - at(0).min(at(1)) == 13 && at(2) == at(1) && at(4) - at(3).min(at(4)) == 6 { return Err(Error::Offset); }\n        }\n        let parts = match crate::parse_fields(&widths, bytes)
TABLE
)
[ "${ONLY_DEEP:-}" != 1 ] || plants=$deep
[ -d corpus/wire ] || { ./strip.sh ssz; cargo run --release --example seeds -- corpus/wire; }
failed=0
while IFS= read -r line; do
    IFS=$'\x1f' read -r name target ids file from to <<< "$(sed 's/\\|/\x1e/g; s/|/\x1f/g; s/\x1e/|/g' <<< "$line")"
    [ $# = 0 ] || [[ " $* " = *" $name "* ]] || continue
    case $name in small-*) SMALL=1 ./strip.sh ssz ;; *) ./strip.sh ssz ;; esac
    # The wire target sees the library's comparisons, and starts from valid values.
    compares=--no-trace-compares dir=target/none
    [ "$target" != wire ] || compares= dir=target/wire
    FROM=$from TO=$to python3 - "ssz/src/$file" <<'PY'
import os, sys
path = sys.argv[1]
text = open(path).read()
old, new = (os.environ[k].replace('\\n', '\n') for k in ('FROM', 'TO'))
if old not in text: sys.exit(f'{path} has no {old!r}')
open(path, 'w').write(text.replace(old, new))
PY
    cargo fuzz build --fuzz-dir . -O -s none $compares --target-dir $dir "$target" > /tmp/plant.log 2>&1 || { tail -20 /tmp/plant.log; exit 1; }
    work=$(mktemp -d)
    [ "$target" != wire ] || cp corpus/wire/seed-* "$work/"
    "$dir/$bin/$target" "$work" -max_total_time="$limit" -max_len=512 -len_control=0 -seed=1 -artifact_prefix="$work/" > "$work/log" 2>&1 || true
    found=$(grep -aoE 'INVARIANT [A-Z-]+' "$work/log" | head -1 | cut -d' ' -f2 || true)
    [ -n "$found" ] || ! grep -qa 'panicked at' "$work/log" || found=PANIC
    n=$(grep -aoE '^#[0-9]+' "$work/log" | tail -1 || true)
    if grep -qE "^($ids)$" <<< "$found"; then echo "caught  $name: $target reports $found after ${n:-#0} runs"; else echo "MISSED  $name: $target found '${found}' in ${n:-#0} runs, expected $ids"; failed=1; fi
    rm -rf "$work"
done <<< "$plants"
./strip.sh ssz
exit $failed
