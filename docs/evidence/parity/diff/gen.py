#!/usr/bin/env python3
"""Random SSZ schemas for the comparison with dynamic-ssz: one Go type each, and one line of JSON for both harnesses.

    gen.py SEED COUNT OUTDIR

Swarm testing: every schema draws its own set of features, each with probability one half, and its own set of mutation
kinds, the same way. Both sets are in the schema's JSON, so each failure is logged with them. Writes OUTDIR/types/types.go,
OUTDIR/schemas.jsonl and OUTDIR/names (the types for dynssz-gen, with their views).
"""
import json, math, os, random, sys
from fractions import Fraction

seed, count, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
FEATURES = ['nested', 'vectors', 'lists', 'deep', 'bits', 'wide_uints', 'progressive', 'union', 'compatible', 'extended',
            'optional_list', 'expressions', 'fallbacks', 'views', 'arrays', 'pointers', 'wrapper', 'strings', 'time', 'basic_lists']
MUTATIONS = ['bit', 'byte', 'truncate', 'extend', 'offset', 'insert', 'delete', 'zero', 'splice', 'swap', 'garbage', 'repeat', 'overfull']
NAMES = [f'P_{c}' for c in 'ABCDEFGH']
rng = random.Random(seed)
structs, schemas = [], []


def show(node):  # an expression tree as text, with random spaces
    op = node[0]
    gap = lambda: rng.choice(['', '', '', ' '])
    if op == 'n': return str(node[1])
    if op == 'v': return node[1]
    if op == ':': return f'{show(node[1])}{gap()}:{gap()}{node[2]}'
    if op == '(': return f'({gap()}{show(node[1])}{gap()})'
    return f'{show(node[1])}{gap()}{op}{gap()}{show(node[2])}'


class Bad(Exception): pass


def ceil(x):
    if x < 0 or math.ceil(x) >= 2**64: raise Bad
    return math.ceil(x)


def ev(node, env):  # (value, known): this file's own reading of dynamic-ssz's rules
    op = node[0]
    if op == 'n': return Fraction(node[1]), True
    if op == 'v': return (Fraction(env[node[1]]), True) if node[1] in env else (Fraction(0), False)
    if op == '(': return ev(node[1], env)
    a, k = ev(node[1], env)
    if op == ':': return (Fraction(node[2]) if not k or a == 0 else Fraction(ceil(a))), True
    b, l = ev(node[2], env)
    if op == '+': return a + b, k and l
    if op == '-': return a - b, k and l
    if op == '*': return a * b, k and l
    if b == 0:
        if l: raise Bad
        return Fraction(0), False
    if op == '/': return a / b, k and l
    if a.denominator != 1 or b.denominator != 1: raise Bad
    return Fraction(a.numerator % abs(b.numerator)), k and l


def atom(d):
    r = rng.random()
    if d > 0 and r < .35: x = ('(', total(d - 1))
    elif r < .6: x = ('n', rng.choice([1, 2, 3, 4, 5, 7, 8, 16, 32]))
    else: x = ('v', rng.choice(NAMES))
    if x[0] != 'n' and rng.random() < .2: x = (':', x, rng.choice([0, 1, 3, 8]))
    return x


def term(d):
    x = atom(d)
    while rng.random() < .4: x = (rng.choice('*/%/'), x, atom(d))
    return x


def total(d):
    x = term(d)
    while rng.random() < .35: x = (rng.choice('+-+'), x, term(d))
    return x


class Schema:
    def __init__(self, i):
        self.i, self.n = i, 0
        self.features = {f for f in FEATURES if rng.random() < .5}
        self.mutations = [m for m in MUTATIONS if rng.random() < .5] or [rng.choice(MUTATIONS)]
        env = {n: rng.randint(1, 24) for n in NAMES}
        self.presets = [env]
        if 'expressions' in self.features:
            other = {n: rng.randint(1, 24) for n in NAMES}
            self.presets.append(other)
            if 'fallbacks' in self.features:
                self.presets.append({n: v for n, v in env.items() if rng.random() < .6})

    def size(self, lo, hi, step=1):
        fixed = rng.randint(lo, hi)
        if 'expressions' not in self.features or rng.random() < .4: return {'s': fixed, 'e': None}
        for _ in range(200):
            tree = total(2)
            text = show(tree)
            if 'P_' not in text: continue
            ok = True
            for i, env in enumerate(self.presets):
                try: v, known = ev(tree, env); v = ceil(v) if known else 0
                except Bad: ok = False; break
                if v > hi + 40 or (0 < v < lo): ok = False; break
                if v == 0 and not (i == 2 or 'fallbacks' in self.features): ok = False; break
            if ok: return {'s': fixed, 'e': text}
        return {'s': fixed, 'e': None}

    def name(self, kind='C'):
        self.n += 1
        return f'T{self.i}{kind}{self.n}'

    def basic(self):
        kinds = ['bool', 'uint8', 'uint16', 'uint32', 'uint64']
        if 'wide_uints' in self.features: kinds += ['uint128', 'uint256']
        return [rng.choice(kinds)]

    # `ext` says whether extended types may stand here: ours have them in containers, lists, vectors and optionals.
    def node(self, depth, ext):
        f = self.features
        kinds = ['basic'] * 3 + ['bytes', 'bytelist']
        if 'bits' in f: kinds += ['bitvector', 'bitlist', 'bitlist']
        if 'strings' in f: kinds += ['string']
        if 'time' in f: kinds += ['time']
        if 'extended' in f and ext: kinds += ['int8', 'int16', 'int32', 'int64', 'float32', 'float64', 'bigint', 'optional']
        if 'progressive' in f and 'bits' in f: kinds += ['pbitlist']
        if depth > 0:
            if 'nested' in f: kinds += ['container'] * 3
            if 'vectors' in f: kinds += ['vector'] * 2
            if 'lists' in f: kinds += ['list'] * 3
            if 'basic_lists' in f: kinds += ['basiclist', 'basicvector']
            if 'progressive' in f: kinds += ['plist'] * 2 + ['pcontainer'] * 2
            if 'union' in f: kinds += ['union'] * 2
            if 'compatible' in f: kinds += ['cunion'] * 2
            if 'optional_list' in f: kinds += ['optlist']
            if 'wrapper' in f: kinds += ['wrapper']
        k = rng.choice(kinds)
        if k == 'basic': return self.basic()
        if k == 'bytes': return ['bytes', self.size(1, 70), rng.random() < .5 and 'arrays' in f]
        if k == 'bytelist': return ['bytelist', self.size(1, 80)]
        if k == 'bitvector': return ['bitvector', self.size(1, 80)]
        if k == 'bitlist': return ['bitlist', self.size(1, 300)]
        if k == 'string': return ['string', self.size(1, 40)]
        if k == 'bigint': return ['bigint', {'s': rng.randint(1, 40), 'e': None}]
        if k == 'vector': return ['vector', self.size(1, 5), self.node(depth - 1, ext), rng.random() < .5 and 'arrays' in f]
        if k == 'list': return ['list', self.size(1, 9), self.node(depth - 1, ext)]
        if k == 'basiclist': return ['list', self.size(1, 70), self.basic()]
        if k == 'basicvector': return ['vector', self.size(1, 40), self.basic(), False]
        if k == 'plist': return ['plist', self.node(depth - 1, False)]
        if k == 'optional': return ['optional', self.pointee(depth - 1, ext)]
        if k == 'optlist': return ['optlist', self.pointee(depth - 1, ext)]
        if k == 'wrapper': return ['wrapper', self.node(depth - 1, ext)]
        if k == 'container': return self.container(depth - 1, ext)
        if k == 'pcontainer':
            slots = sorted(rng.sample(range(12), rng.randint(1, 5)))
            return ['pcontainer', self.name(), [[f'F{s}', s, self.node(depth - 1, False)] for s in slots]]
        if k == 'union':
            opts = [['none']] if rng.random() < .5 else []
            opts += [self.node(depth - 1, False) for _ in range(rng.randint(1, 3))]
            return ['union', self.name('U'), [[i, o] for i, o in enumerate(opts)]]
        if k == 'cunion':
            sels = sorted(rng.sample(range(1, 128), rng.randint(1, 3)))
            if rng.random() < .5:
                one = self.node(depth - 1, False)
                return ['cunion', self.name('U'), [[s, one] for s in sels]]
            slots = {s: self.node(depth - 1, False) for s in range(6)}
            opts = []
            for s in sels:
                mine = sorted(rng.sample(range(6), rng.randint(1, 4)))
                opts.append([s, ['pcontainer', self.name(), [[f'F{m}', m, slots[m]] for m in mine]]])
            return ['cunion', self.name('U'), opts]
        return [k]

    def pointee(self, depth, ext):  # what a Go pointer field may point at without a second dimension
        if 'extended' in self.features and ext and rng.random() < .3: return [rng.choice(['int16', 'int64', 'float32'])]
        return self.container(max(depth, 0), ext) if rng.random() < .5 else [rng.choice(['bool', 'uint8', 'uint16', 'uint32', 'uint64'])]

    def container(self, depth, ext):
        return ['container', self.name(), [[f'F{i}', self.node(depth, ext)] for i in range(rng.randint(1, 5))],
                'pointers' in self.features and rng.random() < .5]


def view_of(s, node):  # some of each named container's fields, in another order
    k = node[0]
    if k == 'container':
        fields = rng.sample(node[2], rng.randint(1, len(node[2])))
        return ['container', s.name('V'), [[n, view_of(s, t)] for n, t in fields], node[3]]
    if k == 'pcontainer':
        fields = sorted(rng.sample(node[2], rng.randint(1, len(node[2]))), key=lambda f: f[1])
        return ['pcontainer', s.name('V'), [[n, i, view_of(s, t)] for n, i, t in fields]]
    if k in ('vector', 'list'): return [k, node[1], view_of(s, node[2])] + node[3:]
    if k == 'plist': return ['plist', view_of(s, node[1])]
    return node


declared = set()


def tag(name, xs, empty='?'):
    xs = list(xs)
    while xs and xs[-1] == empty: xs.pop()
    return f' {name}:"{",".join(map(str, xs))}"' if xs else ''


def sized(size):  # the static and the dynamic tag of a size
    e = size['e']
    return ('?' if size['s'] is None else size['s']), ('?' if e is None else e)


def go(node):
    """The Go type of a node, and a (type, size, dynamic size, max, dynamic max, bits, dynamic bits) for each dimension."""
    k, q = node[0], '?'
    plain = lambda t='?': [(t, q, q, q, q, q, q)]
    if k in ('bool', 'uint8', 'uint16', 'uint32', 'uint64', 'int8', 'int16', 'int32', 'int64', 'float32', 'float64'): return k, plain()
    if k == 'uint128': return '[16]byte', plain(k)
    if k == 'uint256': return '[32]byte', plain(k)
    if k == 'time': return 'time.Time', plain()
    if k == 'bytes':
        s, d = sized(node[1])
        if node[2] and d == q: return f'[{s}]byte', plain()
        return '[]byte', [(q, s, d, q, q, q, q)]
    if k == 'string':
        s, d = sized(node[1])
        return 'string', [(q, s, d, q, q, q, q)]
    if k == 'bytelist': s, d = sized(node[1]); return '[]byte', [(q, q, q, s, d, q, q)]
    if k == 'bitlist': s, d = sized(node[1]); return '[]byte', [('bitlist', q, q, s, d, q, q)]
    if k == 'bitvector': s, d = sized(node[1]); return '[]byte', [('bitvector', q, q, q, q, s, d)]
    if k == 'pbitlist': return '[]byte', plain('progressive-bitlist')
    if k == 'bigint': return 'big.Int', [(q, q, q, node[1]['s'], q, q, q)]
    if k in ('container', 'pcontainer'):
        declare(node)
        return ('*' if k == 'container' and node[3] else '') + node[1], plain()
    if k == 'vector':
        s, d = sized(node[1]); t, rest = go(node[2])
        if node[3] and d == q: return f'[{s}]{t}', plain() + rest
        return f'[]{t}', [(q, s, d, q, q, q, q)] + rest
    if k == 'list': s, d = sized(node[1]); t, rest = go(node[2]); return f'[]{t}', [(q, q, q, s, d, q, q)] + rest
    if k == 'plist': t, rest = go(node[1]); return f'[]{t}', plain('progressive-list') + rest
    if k in ('optional', 'optlist'):
        t, rest = go(node[1])
        return '*' + t.lstrip('*'), plain('optional' if k == 'optional' else 'optional-list')
    if k == 'wrapper':
        t, rest = go(node[1])
        return f'dynssz.TypeWrapper[struct {{ Data {t} `{tags(rest).strip()}` }}, {t}]', plain('wrapper')
    if k in ('union', 'cunion'):
        declare(node)
        return node[1], plain(q)
    raise Exception(k)


def tags(dims):
    cols = list(zip(*dims))
    names = ['ssz-type', 'ssz-size', 'dynssz-size', 'ssz-max', 'dynssz-max', 'ssz-bitsize', 'dynssz-bitsize']
    # A dimension with a static size and no expression repeats the number in the dynamic tag when another has one.
    for a, b in ((1, 2), (3, 4), (5, 6)):
        # dynssz-bitsize speaks for the size too: beside it a static ssz-size has to be repeated in dynssz-size.
        if any(x != '?' for x in cols[b]) or (b == 2 and any(x != '?' for x in cols[6])): cols[b] = tuple(x if y == '?' else y for x, y in zip(cols[a], cols[b]))
    return ''.join(tag(n, c) for n, c in zip(names, cols))


def declare(node):
    if node[1] in declared: return
    declared.add(node[1])
    lines = []
    if node[0] in ('union', 'cunion'):
        for i, (sel, t) in enumerate(node[2]):
            if t[0] == 'none': lines.append('\tNone dynssz.None'); continue
            ty, dims = go(t)
            idx = f' ssz-index:"{sel}"' if node[0] == 'cunion' else ''
            lines.append(f'\tO{i} {ty} `{(tags(dims) + idx).strip()}`')
        kind = 'Union' if node[0] == 'union' else 'CompatibleUnion'
        structs.append(f'type {node[1]} = dynssz.{kind}[struct {{\n' + '\n'.join(lines) + '\n}]\n')
        return
    for f in node[2]:
        ty, dims = go(f[-1])
        idx = f' ssz-index:"{f[1]}"' if node[0] == 'pcontainer' else ''
        lines.append(f'\t{f[0]} {ty} `{(tags(dims) + idx).strip()}`')
    structs.append(f'type {node[1]} struct {{\n' + '\n'.join(lines) + '\n}\n')


os.makedirs(f'{out}/types', exist_ok=True)
names = []
for i in range(count):
    s = Schema(i)
    top = s.container(4 if 'deep' in s.features else 2, True)
    top[1], top[3] = f'T{i}', False
    if s.features >= {'progressive'} and rng.random() < .3 and 'extended' not in s.features:
        top = ['pcontainer', f'T{i}', [[f'F{j}', j * rng.choice([1, 1, 2]) if False else j, f[1]] for j, f in enumerate(top[2])]]
    go(top)
    row = {'id': i, 'features': sorted(s.features), 'mutations': s.mutations, 'presets': s.presets, 'type': top}
    spec = f'T{i}'
    if 'views' in s.features:
        v = view_of(s, top)
        if v[0] == 'container': v[3] = False
        go(v)
        row['view'] = v
        spec += f':views={v[1]}'
    names.append(spec)
    schemas.append(row)

body = '\n'.join(structs)
imports = ''.join(f'\t{p}\n' for p, use in (('"math/big"', 'big.Int'), ('"time"', 'time.Time'), ('dynssz "github.com/pk910/dynamic-ssz"', 'dynssz.')) if use in body)
with open(f'{out}/types/types.go', 'w') as f:
    f.write(f'package types\n\nimport (\n{imports})\n\n{body}')
    f.write('\nvar New = map[int]func() any{\n' + ''.join(f'\t{s["id"]}: func() any {{ return new(T{s["id"]}) }},\n' for s in schemas) + '}\n')
    f.write('\nvar View = map[int]any{\n' + ''.join(f'\t{s["id"]}: (*{s["view"][1]})(nil),\n' for s in schemas if 'view' in s) + '}\n')
with open(f'{out}/schemas.jsonl', 'w') as f:
    for s in schemas: f.write(json.dumps(s) + '\n')
with open(f'{out}/names', 'w') as f: f.write(','.join(names))
