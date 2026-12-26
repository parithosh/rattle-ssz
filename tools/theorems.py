#!/usr/bin/env python3
"""Compare what two trees prove: BASE's theorems must stand in CAND, word for word, with the definitions they rest on.

    theorems.py BASE CAND [--list]

A theorem here is the contract of a public function in src/ or of a trait's function, the model of a public type, a ghost
member (a schema, a model or an invariant) of a trait, an impl or a public type, a public statement in refine/, or a
statement in specs/ that README.md or docs/what-is-proved.md of BASE names. The scripts that decide what the check accepts (check-spec.sh,
gen-ethlib.sh and the translator's patches) must also be the same. A theorem's definitions are all that its words lead to in specs/ and refine/. Helper lemmas and private code may
change or go: the checkers prove the theorems again without them.

Words alone don't say what they mean, so each theorem and each definition also carries the module that every name in it
comes from, by its file's imports, or its own file. A definition must stand in the same file. Prints each difference and exits 1 if there is any.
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


def imports(text):
    """[(name, where it comes from)] of a file's own `from` and `use` lines, in order: `from M use a, b as c`, `use M as N`."""
    out = []
    for m in re.finditer(r'(?m)^(?:pub )?(?:ghost \{ )?(from \S+ use|use) ((?:[^\n]|\n[ \t]+)*)', re.sub(r'(?m)(^|\s)--(\s.*|)$', ' ', text)):
        source, names = m[1].split()[1:2], re.split(r'\s\}|;', m[2])[0]
        for item in filter(None, (norm(x) for x in names.split(','))):
            name, _, alias = item.partition(' as ')
            out.append((alias or name.rsplit('.', 1)[-1] if not source else alias or name, f'{source[0]}.{name}' if source else name))
    return out


def origins(origin, text):
    """Which of a file's names occur in a text, each with where it comes from. An operator occurs if all its parts do."""
    words, found = set(WORD.findall(text)), []
    for name, sources in origin.items():
        if name in words or (WORD.fullmatch(name) is None or '◌' in name) and all(part in text for part in name.split('◌')):
            found.append(f'{name} = {" | ".join(sources)}')
    return ' ⟨' + ', '.join(sorted(found)) + '⟩'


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


def promises(rel, text):
    """What contracts() leaves out: the contracts of trait functions, and ghost members (schemas, models, invariants)."""
    lines, owner, i = text.splitlines(), '', 0
    while i < len(lines):
        line = lines[i]
        if re.match(r'\s*(impl|pub trait|trait|pub struct|pub enum)\b', line):
            owner = norm(line.rstrip('{'))
        elif line.startswith('}'):
            owner = ''
        ghost = re.match(r'\s+ghost ([\w$]+)', line)
        if owner and ghost and 'core::marker::Model' not in owner:
            end = i
            while end + 1 < len(lines) and sum(l.count('{') - l.count('}') for l in lines[i:end + 1]) > 0:
                end += 1
            yield f'{rel}: {owner} ghost {ghost.group(1)}', norm('\n'.join(lines[i:end + 1]))
            i = end
        elif re.match(r'(pub )?trait\b', owner) and re.match(r'    fn ', line):
            end = next((j for j in range(i, len(lines)) if lines[j].strip() in ('{', ';') or lines[j].rstrip().endswith((' {', ';'))), i)
            yield f'{rel}: {owner} fn {re.search(r"fn ([\w$]+)", line).group(1)}', norm('\n'.join(lines[i:end + 1]))
            i = end
        i += 1


def read(root, claimed):
    named, theorems = defaultdict(set), {}
    for path in sorted((root / 'specs').rglob('*.antt')) + sorted((root / 'refine').rglob('*.antt')):
        rel, text, origin = path.relative_to(root), path.read_text(), defaultdict(list)
        for name, source in imports(text):
            origin[name].append(source)
        for m in re.finditer(r'(?m)^pub from (\S+) use (.*)$', text):  # what the file hands on under its own name
            for item in m[2].split(','):
                named[norm(item).split(' as ')[-1]].add((rel, norm(f'pub from {m[1]} use {item}')))
        found = list(declarations(text))
        for name, *_ in found:
            origin[name].append('here')
        for name, public, statement, whole in found:
            named[name].add((rel, whole + origins(origin, whole)))
            if public and (rel.parts[0] == 'refine' or name in claimed):
                theorems[f'{rel}: {name}'] = statement + origins(origin, statement)
    for path in sorted((root / 'src').rglob('*.rt')):
        rel, text, origin = path.relative_to(root), path.read_text(), defaultdict(list)
        for name, source in imports('\n'.join(l for l in text.splitlines() if re.match(r'(pub )?ghost \{ (from|use) ', l))):
            origin[name].append(source)
        for key, words in [*contracts(rel, text), *promises(rel, text)]:
            theorems[key] = words + origins(origin, words)
    for path in [root / 'tools/check-spec.sh', root / 'tools/gen-ethlib.sh', *sorted((root / 'tools/translator-patches').rglob('*'))]:
        if path.is_file():
            theorems[f'check: {path.relative_to(root)}'] = path.read_text()
    return named, theorems


def reached(named, theorems):
    seen, stack = set(), [w for t in theorems.values() for w in WORD.findall(t)]
    while stack:
        word = stack.pop()
        if word in named and word not in seen:
            seen.add(word)
            stack += [w for _, text in named[word] for w in WORD.findall(text)]
    return seen


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    docs = [Path(args[0]) / f for f in ('README.md', 'docs/what-is-proved.md')]
    claimed = {w for f in docs if f.exists() for w in re.findall(r'`([\w-]+)`', f.read_text())}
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
        files = {rel for rel, _ in base[0][name]}  # a second one of that name in the same file would hide the first
        if base[0][name] != {(rel, text) for rel, text in cand[0][name] if rel in files}:
            bad += 1
            print(f'DEFINITION changed, gone or doubled: {name}')
    print(f'{len(base[1])} theorems and the {len(definitions)} definitions they rest on: {bad} differ')
    sys.exit(bad > 0)


if __name__ == '__main__':
    main()
