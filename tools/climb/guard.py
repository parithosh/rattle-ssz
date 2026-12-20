"""Reject a candidate that removes or weakens any statement the frozen base makes.

Usage: guard.py BASE_DIR CANDIDATE_DIR

Checks, for every file that exists in the base:
  specs/*.antt  every `pub` declaration (its whole signature block) appears verbatim in the candidate's file;
  src/**/*.rt   every `pub fn` header with its attributes and contract appears verbatim, every
                `core::marker::Model` impl and every `ghost Name = { ... };` mapping is unchanged;
  all files     no new `unsafe`, `extern`, `assume`, `unproved` or `allow-holes` tokens.
Whitespace runs are collapsed before comparing. Prints each violation and exits 1 if there is any.
"""
import re
import sys
from collections import Counter
from pathlib import Path

CONTRACT = ('ensures', 'requires', 'total_if', 'panics_only_if', 'decreases')
ESCAPES = re.compile(r'\b(unsafe|extern|assume|unproved|allow-holes)\b')


def norm(lines):
    return re.sub(r'\s+', ' ', ' '.join(lines)).strip()


def antt_pub_blocks(text):
    out, lines, i = [], text.splitlines(), 0
    while i < len(lines):
        line = lines[i]
        if re.match(r'^(abbrev )?pub ', line):
            block = [line]
            i += 1
            while i < len(lines) and lines[i].startswith((' ', '\t')):
                block.append(lines[i])
                i += 1
            out.append(norm(block))
        else:
            i += 1
    return Counter(out)


def rt_pub_fn_blocks(text):
    out, lines = [], text.splitlines()
    for i, line in enumerate(lines):
        if not re.match(r'^\s*pub fn ', line):
            continue
        start = i
        while start > 0 and lines[start - 1].strip().startswith('#['):
            start -= 1
        block, j = lines[start:i + 1], i + 1
        depth = 0
        # Signature lines, then contract clauses, until the body opens.
        if not lines[i].rstrip().endswith('{') or any(lines[i].lstrip().startswith(c) for c in CONTRACT):
            while j < len(lines):
                s = lines[j].strip()
                if s == '{':
                    break
                block.append(lines[j])
                if s.endswith('{') and not s.startswith(CONTRACT) and depth == 0 and not s.startswith('elim'):
                    break
                j += 1
        out.append(norm(block))
    return Counter(out)


def rt_frozen_blocks(text):
    out, lines, i = [], text.splitlines(), 0
    while i < len(lines):
        line = lines[i]
        if re.match(r'^impl.*core::marker::Model', line):
            block = [line]
            i += 1
            while i < len(lines) and not lines[i].startswith('}'):
                block.append(lines[i])
                i += 1
            out.append(norm(block))
        elif re.match(r'^\s*ghost \w+ = ', line):
            out.append(norm([line]))
        i += 1
    return Counter(out)


def missing(base, cand):
    return [k for k, n in base.items() if cand[k] < n]


def main():
    base, cand = map(Path, sys.argv[1:3])
    errors = []
    for path in sorted(base.rglob('*')):
        if not path.is_file() or path.suffix not in ('.antt', '.rt'):
            continue
        rel = path.relative_to(base)
        other = cand / rel
        if not other.exists():
            errors.append(f'{rel}: file removed')
            continue
        a, b = path.read_text(), other.read_text()
        if rel.parts[0] == 'specs':
            for sig in missing(antt_pub_blocks(a), antt_pub_blocks(b)):
                errors.append(f'{rel}: public spec statement changed or removed: {sig[:160]}')
        if path.suffix == '.rt':
            for sig in missing(rt_pub_fn_blocks(a), rt_pub_fn_blocks(b)):
                errors.append(f'{rel}: public fn signature or contract changed or removed: {sig[:160]}')
            for sig in missing(rt_frozen_blocks(a), rt_frozen_blocks(b)):
                errors.append(f'{rel}: model mapping changed or removed: {sig[:160]}')
        ea, eb = Counter(ESCAPES.findall(a)), Counter(ESCAPES.findall(b))
        for word in eb:
            if eb[word] > ea[word]:
                errors.append(f'{rel}: new `{word}`')
    for e in errors:
        print('GUARD:', e)
    sys.exit(1 if errors else 0)


if __name__ == '__main__':
    main()
