#!/usr/bin/env python3
"""Compare what two trees prove: BASE's theorems must stand in CAND, word for word, with the definitions they rest on.

    theorems.py BASE CAND [--list]

A theorem here is the contract of a public function in src/, the model of a public type, a public statement in
refine/, or a statement in specs/ that README.md of BASE names. Its definitions are all that its words lead to in specs/ and refine/. Helper lemmas and private code may
change or go: the checkers prove the theorems again without them. Prints each difference and exits 1 if there is any.
--list prints the theorems of BASE instead.
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

WORD = re.compile(r"[^\s(){}\[\];,⦃⦄«»λ\"@.]+")
MODIFIERS = {'pub', 'abbrev', 'data', 'record', 'inline', 'unfoldable'}


def norm(text):
    return re.sub(r'\s+', ' ', re.sub(r'(?m)(^|\s)--(\s.*|)$', ' ', text)).strip()


def declarations(text):
    """Each top-level declaration of an .antt file: its name, whether it is public, its statement and all its text."""
    blocks, current = [], None
    for line in text.splitlines():
        if line.startswith('--') or not line.strip():
            continue
        if line[0].isspace() or line[0] in ')]}':
            if current is not None:
                current.append(line)
            continue
        words = line.split()
        if words[0] in ('from', 'use', 'mod', 'unfolding'):
            if words[0] != 'unfolding':
                current = None
            continue
        rest = [w for w in words if w not in MODIFIERS]
        head = re.match(r'(?:(?:%s) )*\S+(?: \{𝓁\})?(?: \([^)]*\))* :' % '|'.join(MODIFIERS), line)
        if head:
            current = [line]
            blocks.append((rest[0], 'pub' in words[:3], current))
        elif current is not None:
            current.append(line)
    for name, public, lines in blocks:
        clause = next((i for i, l in enumerate(lines) if i and not l[0].isspace()), len(lines))
        yield name, public, norm('\n'.join(lines[:clause])), norm('\n'.join(lines))


def contracts(rel, text):
    """The public functions of a .rt file with their contracts, and the models of its public types."""
    lines, owner = text.splitlines(), ''
    types = set(re.findall(r'(?m)^pub (?:struct|enum) (\w+)', text))
    for i, line in enumerate(lines):
        if re.match(r'(impl|pub trait|trait)\b', line):
            owner = norm(line.rstrip('{'))
        elif line.startswith('}'):
            owner = ''
        model = re.match(r'impl.*core::marker::Model for (\w+)', line)
        if model and model.group(1) in types:
            end = next(j for j in range(i, len(lines)) if lines[j].startswith('}'))
            yield f'{rel}: model of {model.group(1)}', norm('\n'.join(lines[i:end]))
        if re.match(r'\s*pub fn ', line):
            end = next((j for j in range(i, len(lines)) if lines[j].strip() == '{' or lines[j].rstrip().endswith((' {', ';'))
                        and not re.match(r'\s*(ensures|requires|total_if|panics_only_if)', lines[j])), i)
            start = i
            while lines[start - 1].strip().startswith('#['):
                start -= 1
            yield f'{rel}: {owner} fn {re.search(r"fn ([\w$]+)", line).group(1)}', norm('\n'.join(lines[start:end + 1]))


def read(root, claimed):
    named, theorems = defaultdict(set), {}
    for path in sorted((root / 'specs').rglob('*.antt')) + sorted((root / 'refine').rglob('*.antt')):
        rel = path.relative_to(root)
        for name, public, statement, whole in declarations(path.read_text()):
            named[name].add(whole)
            if public and (rel.parts[0] == 'refine' or name in claimed):
                theorems[f'{rel}: {name}'] = statement
    for path in sorted((root / 'src').rglob('*.rt')):
        theorems.update(contracts(path.relative_to(root), path.read_text()))
    return named, theorems


def reached(named, theorems):
    seen, stack = set(), [w for t in theorems.values() for w in WORD.findall(t)]
    while stack:
        word = stack.pop()
        if word in named and word not in seen:
            seen.add(word)
            stack += [w for text in named[word] for w in WORD.findall(text)]
    return seen


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    readme = Path(args[0]) / 'README.md'
    claimed = set(re.findall(r'`([\w-]+)`', readme.read_text())) if readme.exists() else set()
    base = read(Path(args[0]), claimed)
    definitions = reached(*base)
    if '--list' in sys.argv:
        print('\n'.join(sorted(base[1])))
        return
    cand, bad = read(Path(args[1]), claimed), 0
    for key, text in sorted(base[1].items()):
        if cand[1].get(key) != text:
            bad += 1
            print(f'THEOREM {"changed" if key in cand[1] else "gone"}: {key}')
    for name in sorted(definitions):
        if not base[0][name] <= cand[0][name]:
            bad += 1
            print(f'DEFINITION changed or gone: {name}')
    print(f'{len(base[1])} theorems and the {len(definitions)} definitions they rest on: {bad} differ')
    sys.exit(bad > 0)


if __name__ == '__main__':
    main()
