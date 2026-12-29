#!/usr/bin/env python3
"""Generate native SSZ structs, their spec lemmas and their proofs: for the consensus forks from the schemas of
specs/Lib.antt and specs/Forks.antt, and for any other types from a description in tools/structs/.

    python3 tools/structs.py              # every fork and every description
    python3 tools/structs.py examples     # one description

For a fork or a description NAME, writes src/structs/NAME.rt (the types and their codecs), specs/StructsNAME.antt
(one write, read, reject and root lemma per type, each an instance of the generic lemmas of specs/Structs.antt,
specs/StructsList.antt and specs/StructsExotic.antt) and proofs/StructsNAME.antt (the answers to the goals Rattle
leaves); a description also gets specs/NAMETypes.antt, its schemas. The code of the forks' types is generic over what has
the numbers of a preset (`Sizes` in src/structs/widths.rt, which this writes too, with proofs/Widths.antt). A new type
costs no hand proof. A description (see read_description) lists containers, unions and progressive types; a new one needs
`pub mod NAME;` in src/structs.rt, its two spec modules in specs/Lib.antt and its proof module in proofs/Lib.antt.
"""
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Each container's field names, in order: the comments over the schemas give them.
FIELDS = {}


# ---- schemas, parsed from specs/Lib.antt

class Num(tuple):
    """A bound: its values in the minimal preset and in mainnet, and `sym`, what specs/Presets.antt writes for it at the
    preset `m`, or None for a bound that no preset changes."""

    def __new__(cls, pair, sym=None):
        n = super().__new__(cls, pair)
        n.sym = sym
        return n


# Whether the types are generated over a `Preset`, as the consensus types are. A description's types, and the states of
# src/cached/, take `minimal: bool`.
WITH = False


class Width:
    """A width over a preset: a constant and terms such as `32 * m.slots_per_historical_root`, by their AnTT text."""

    def __init__(self, const=0, terms=()):
        self.const, self.terms = const, dict(terms)

    def __add__(self, other):
        terms = dict(self.terms)
        for k, c in other.terms.items():
            terms[k] = terms.get(k, 0) + c
        return Width(self.const + other.const, terms)

    def times(self, n):
        """This many times over, for a bound `n`."""
        if n.sym is None:
            return Width(self.const * n[0], {k: c * n[0] for k, c in self.terms.items()})
        out = {f'{k} * {n.sym}': c for k, c in self.terms.items()}
        if self.const:
            out[n.sym] = self.const
        return Width(0, out)

    def text(self):
        """As AnTT, at the preset `m`."""
        items = [k if c == 1 else f'{c} * ({k})' if ' ' in k and not k.startswith('(') else f'{c} * {k}' for k, c in self.terms.items()]
        if self.const or not items:
            items = [str(self.const)] + items
        return items[0] if len(items) == 1 and items[0].isdigit() else f'({" + ".join(items)})'


# The widths that a preset changes, by their text: each is a method of `Sizes`, in src/structs/widths.rt.
WIDTHS = {}


def width_method(w, hint):
    """The method of `Sizes` that gives a width."""
    text = w.text()
    if text not in WIDTHS:
        name = hint if hint not in WIDTHS.values() else f'{F}_{hint}'
        assert name not in WIDTHS.values(), name
        WIDTHS[text] = name
    return f'preset.{WIDTHS[text]}()'


# What the generated text calls the preset: an argument of a method, of a list's function, a parameter, and its value.
def arg():
    return 'preset' if WITH else 'minimal'


def ref():
    return 'preset' if WITH else 'minimal'


def param():
    return 'preset: P' if WITH else 'minimal: bool'


def over():
    """The type parameter of a method over a preset: `Preset` itself, or `Known`, whose numbers are constants to the compiler."""
    return '<P: Sizes>' if WITH else ''


# The numbers of a method's preset, as a contract writes them.
NUMBERS = '(P-Sizes.numbers preset)'


def over_with(more):
    """`over`, with one more type parameter."""
    return f'<P: Sizes, {more}>' if over() else f'<{more}>'


def at_known():
    return 'generics.P-Sizes.numbers known.args.preset' if WITH else 'known.args.minimal'


PICK = re.compile(r'\bpick\(|\bpreset\.(\w+)\(\)')


def picks_in(code):
    """The functions that give the preset's numbers in some code, in order."""
    return [m[1] or 'pick' for m in PICK.finditer(code)]


def parse_schemas():
    text = (ROOT / ('specs/Lib.antt' if F == 'deneb' else 'specs/Forks.antt')).read_text()
    out = {name: parse(body) for name, body in re.findall(rf'^{F}_(\w+) minimal = (.*)$', text, re.M)}
    at = (ROOT / 'specs/Presets.antt').read_text()
    for name, body in re.findall(rf'^{F}_(\w+)_with p = (.*)$', at, re.M):
        out[name] = named(out[name], parse(re.sub(r'\bp\b', 'm', body)))
    names = {name: fields.split(', ') for fields, name in re.findall(rf'^-- (.*)\nabbrev pub {F}_(\w+) :', text, re.M)}
    schemas = {}
    for name, t in out.items():
        if t[0] == 'progressive_of':
            # A progressive container, over the container `NAMEFields`: one struct, with the container's fields.
            assert t[1] == ('struct', name + 'Fields') and len(t[2]) == len(out[name + 'Fields'][1]) and all(t[2]), name
            t = ('pcontainer', out[name + 'Fields'][1], t[2])
            names[name] = names.pop(name + 'Fields')
            del schemas[name + 'Fields']
        elif t[0] == 'vector_of':
            t = ('alias', t)
        schemas[name] = t
    return schemas, names


def named(s, by):
    """The schema `s` with the names that `by`, the same schema in specs/Presets.antt, gives its bounds."""
    if isinstance(s, Num):
        return Num(s, by.sym)
    if isinstance(s, (tuple, list)):
        assert len(s) == len(by), (s, by)
        return type(s)(named(a, b) for a, b in zip(s, by))
    assert s == by, (s, by)
    return s


def tokens(s):
    return re.findall(r'\(|\)|\[|\]|,|[^\s(),\[\]]+', s)


def parse(s):
    toks = tokens(s)
    pos = [0]

    def peek():
        return toks[pos[0]] if pos[0] < len(toks) else None

    def take():
        t = toks[pos[0]]
        pos[0] += 1
        return t

    def number():
        if peek() == '(':
            take()
            name = take()
            if name != 'cond':
                assert take() == 'm' and take() == ')'
                return Num((0, 0), f'({name} m)')
            assert take() == 'minimal'
            a, b = int(take()), int(take())
            assert take() == ')'
            return Num((a, b))
        if peek().startswith('m.'):
            return Num((0, 0), take())
        n = int(take())
        return Num((n, n))

    def atom():
        if peek() == '(':
            take()
            e = expr()
            assert take() == ')'
            return e
        return expr()

    def expr():
        t = take()
        if t == 'container':
            assert take() == '(' and take() == 'members' and take() == '['
            items = []
            while peek() != ']':
                items.append(expr())
                if peek() == ',':
                    take()
            take()
            assert take() == ')'
            return ('container', items)
        if t == 'unsigned':
            return ('uint', int(take()))
        if t == 'boolean':
            return ('bool',)
        if t in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
            return (t, number())
        if t in ('list_of', 'vector_of'):
            item = atom()
            return (t, item, number())
        if t == 'progressive_of':
            item = atom()
            assert take() == '['
            mask = []
            while peek() != ']':
                mask.append(take() == 'true')
                if peek() == ',':
                    take()
            take()
            # Without a mask, a progressive list; with one, a progressive container.
            return (t, item, mask) if mask else ('prog', item)
        if t.startswith((F + '_', 'deneb_')):
            assert take() in ('minimal', 'm', 'false')
            return ('struct', t.split('_', 1)[1].removesuffix('_with'))
        raise ValueError(t)

    return expr()


F, SM = 'deneb', 'specs.'
SCHEMAS, _ = parse_schemas()
# The types of a fork before Deneb that are Deneb's: its modules re-export them.
SHARED = {}


def owner(name):
    """The fork whose schema and struct a named type is."""
    return 'deneb' if name in SHARED else F


def share(fork):
    """Deneb's types that are also an older fork's, as specs/Forks.antt lists them."""
    configure('deneb')
    line = re.search(rf'^-- {fork} takes from Deneb: (.*)$', (ROOT / 'specs/Forks.antt').read_text(), re.M)
    found = line[1].split(', ')
    return {n: SCHEMAS[n] for n in SCHEMAS if n in found}, {n: FIELDS[n] for n in SCHEMAS if n in found}

# A deposit's Merkle proof: 33 roots, as `DepositProof`, a type of one width whose every value writes.
DEPOSIT_PROOF = ('vector_of', ('byte_vector', (32, 32)), (33, 33))


def num_spec(n):
    a, b = n
    if WITH:
        return str(b) if n.sym is None else n.sym.replace('m)', 'minimal)').replace('m.', 'minimal.')
    return str(a) if a == b else f'(cond minimal {a} {b})'


def spec(s, minimal='false'):
    """The schema as AnTT text, with the preset `minimal`."""
    k = s[0]
    if k == 'none':
        return 'none_option'
    if k == 'uint':
        return f'unsigned {s[1]}'
    if k == 'bool':
        return 'boolean'
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return f'{k} {num_spec(s[1])}'.replace('minimal', minimal)
    if k in ('list_of', 'vector_of'):
        return f'{k} ({spec(s[1], minimal)}) ' + num_spec(s[2]).replace('minimal', minimal)
    if k == 'prog':
        return f'progressive_of ({spec(s[1], minimal)}) []'
    if k == 'struct':
        if WITH:
            return f'{owner(s[1])}_{s[1]}_with {minimal}' if preset(s) else f'{owner(s[1])}_{s[1]} false'
        return f'{owner(s[1])}_{s[1]} {minimal}'
    raise ValueError(s)


def parts(name):
    """The schemas inside a named type: a container's fields, a union's options, a progressive type's inner one."""
    t = SCHEMAS[name]
    if t[0] == 'union':
        return [o[2] for o in t[1]]
    if t[0] in ('progressive', 'alias'):
        return [t[1]]
    return t[1]


def has_vec(s):
    """Whether a plain schema holds a `DepositProof`, which is not `Copy`."""
    if s == DEPOSIT_PROOF:
        return True
    return s[0] == 'struct' and (SCHEMAS[s[1]][0] != 'container' or any(has_vec(f) for f in SCHEMAS[s[1]][1]))


def fixed_size(s):
    """Width of a schema whose width does not depend on the preset, or None."""
    k = s[0]
    if k == 'uint':
        return s[1]
    if k == 'bool':
        return 1
    if k == 'byte_vector' and s[1][0] == s[1][1]:
        return s[1][0]
    if s == DEPOSIT_PROOF:
        return 1056
    if k == 'struct' and SCHEMAS[s[1]][0] == 'container':
        sub = SCHEMAS[s[1]]
        sizes = [fixed_size(f) for f in sub[1]]
        return None if None in sizes else sum(sizes)
    return None


def plain(s):
    """A field that always writes, at one width: it implements `Fixed`."""
    k = s[0]
    if k in ('uint', 'bool'):
        return True
    if k == 'byte_vector':
        return s[1][0] == s[1][1]
    if k == 'struct':
        return SCHEMAS[s[1]][0] == 'container' and all(plain(f) for f in SCHEMAS[s[1]][1])
    return s == DEPOSIT_PROOF


def runtime_schema(s):
    """The runtime `Schema` of a leaf field, or None."""
    k = s[0]
    if k == 'uint':
        return {1: 'Schema::Uint8', 2: 'Schema::Uint16', 4: 'Schema::Uint32', 8: 'Schema::Uint64', 16: 'Schema::Uint128',
                32: 'Schema::Uint256'}.get(s[1])
    if k == 'bool':
        return 'Schema::Bool'
    if k == 'byte_vector' and s[1][0] == s[1][1]:
        return f'Schema::ByteVector({s[1][0]})'
    return None


def rowed(s):
    """A plain container of a power of two of leaf fields: the packed hasher lays a list of them out as rows."""
    if s[0] != 'struct' or not plain(s):
        return False
    fields = SCHEMAS[s[1]][1]
    n = len(fields)
    return n >= 2 and n & (n - 1) == 0 and all(runtime_schema(f) for f in fields)


def rust_type(s):
    k = s[0]
    if k == 'none':
        return 'NoneValue'
    if k == 'uint':
        return {1: 'u8', 2: 'u16', 4: 'u32', 8: 'u64', 16: 'u128', 32: 'U256'}[s[1]]
    if k == 'bool':
        return 'bool'
    if k == 'byte_vector':
        return f'[u8; {s[1][0]}]'
    if k == 'struct' or s == DEPOSIT_PROOF:
        return s[1] if k == 'struct' else 'DepositProof'
    raise ValueError(s)


def model(s, var):
    """What a clause sees of a field `var` of schema `s`: the value `T-Fixed.value` gives it."""
    k = s[0]
    if k == 'uint' and s[1] in (1, 2, 4, 8, 16):
        return f'specs.number {s[1]} {var}'
    if k == 'bool':
        return f'specs.truth {var}'
    if k == 'byte_vector':
        return f'specs.octets {var}'
    return var


def model_antt(s, var):
    return model(s, var).replace('specs.', '')


def to_value(s, expr):
    k = s[0]
    if k == 'uint' and s[1] in (1, 2, 4, 8, 16):
        return f'Value::Uint{s[1] * 8}({expr})'
    if k == 'uint' and s[1] == 32:
        return f'Value::Uint256({expr}.0)'
    if k == 'bool':
        return f'Value::Bool({expr})'
    if k == 'byte_vector':
        return f'bytes_value(&{expr})'
    if k == 'struct' or s == DEPOSIT_PROOF:
        return f'{expr}.to_value()'
    raise ValueError(s)


def depth(n):
    d = 0
    while (1 << d) < n:
        d += 1
    return d


def suffix(i):
    return '' if i == 0 else f'-{i + 1}'


def nest(items, last='tt'):
    out = last
    for x in reversed(items):
        out = f'({x}, {out})'
    return out


def right_concat(items):
    out = items[-1]
    for x in reversed(items[:-1]):
        out = f'{x} ++ ({out})' if ' ' in out else f'{x} ++ {out}'
    return out


# ---- plain fixed containers

def plain_type(name):
    fields = SCHEMAS[name][1]
    names = FIELDS[name]
    assert len(fields) == len(names), name
    widths = [fixed_size(f) for f in fields]
    total = sum(widths)
    n = len(fields)
    d = depth(n)
    rt, sp, pf = [], [], []
    S = f'{SM}{F}_{name} false'
    copy = 'Clone, Debug, PartialEq' if has_vec(('struct', name)) else 'Clone, Copy, Debug, PartialEq'
    rt.append(f'#[derive({copy})]\npub struct {name} {{')
    for f, s in zip(names, fields):
        rt.append(f'    pub {f}: {rust_type(s)},')
    rt.append('}\n')
    lam = ' '.join(an(f) for f in names)
    models = ', '.join(model(s, an(f)) for f, s in zip(names, fields))
    rt.append(f'impl core::marker::Model for {name} {{\n    ghost Value = {{ specs.Value }};\n'
              f'    ghost {name} = {{ λ {lam}. specs.sequence (specs.values [ {models} ]) }};\n}}\n')
    rt.append(f'impl Fixed for {name} {{\n    ghost schema = {{ {S} }};\n    ghost value = {{ λ it. it }};\n'
              f'    ghost width = {{ {total} }};\n\n    #[total]\n    fn width() -> usize {{ {total} }}\n\n'
              f'    #[total]\n    fn read(bytes: &[u8]) -> Result<{name}, Error> {{\n        {name}::ssz_decode(bytes)\n    }}\n\n'
              f'    #[total]\n    fn write(&self, out: &mut Vec<u8>) {{')
    # One append of the whole wire, put together on the stack.
    rt.append(f'        self.valid();\n        let mut buf = [0u8; {total}];\n        self.put(&mut buf);\n        crate::append_bytes(out, &buf);\n    }}\n')
    rt.append('    #[total]\n    fn plan(&self, plan: &mut Plan) -> Ref {')
    for i, f in enumerate(names):
        rt.append(f'        let r{i} = self.{f}.plan(plan);')
    rt.append(f'        plan.reduce(&[{", ".join(f"r{i}" for i in range(n))}], {n})\n    }}\n')
    if rowed(('struct', name)):
        parts = ', '.join(runtime_schema(f) for f in fields)
        rt.insert(0, f'impl Rowed for {name} {{\n    #[total]\n    fn parts() -> Vec<Schema> {{\n        vec![{parts}]\n    }}\n}}\n')
    # A state's validators outgrow the cache, so the list's writer fetches them ahead.
    if name == 'Validator' and fields[0][0] == 'byte_vector':
        rt.append(f'    #[total]\n    fn place(&self) -> Option<&u8> {{ self.{names[0]}.first() }}\n')
    rt.append('    #[total]\n    fn put(&self, out: &mut [u8]) {')
    for i, f in enumerate(names[:-1]):
        src = 'out' if i == 0 else 'rest'
        rt.append(f'        let (x{i}, rest) = {src}.split_at_mut({widths[i]});')
        rt.append(f'        self.{f}.put(x{i});')
    rt.append(f'        self.{names[-1]}.put({"rest" if n > 1 else "out"});')
    rt.append('    }\n\n    #[total]\n    fn root(&self) -> Root {')
    roots = ', '.join(f'self.{f}.root()' for f in names)
    rt.append(f'        merkle(&[{roots}], {d})\n    }}\n\n    #[total]\n    fn valid(&self) {{')
    for f in names:
        rt.append(f'        self.{f}.valid();')
    rt.append('    }\n}\n')
    rt.append(f'impl {name} {{')
    rt.append(f'    #[total]\n    pub fn ssz_decode(bytes: &[u8]) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{')
    rt.append(f'        if bytes.len() != {total} {{ return Err(Error::Length); }}')
    for i in range(n - 1):
        src = 'bytes' if i == 0 else 'rest'
        nxt = f'x{n - 1}' if i == n - 2 else 'rest'
        rt.append(f'        let (x{i}, {nxt}) = {src}.split_at({widths[i]});')
    if n == 1:
        rt.append('        let x0 = bytes;')
    for i, (f, s) in enumerate(zip(names, fields)):
        rt.append(f'        let {f} = match <{rust_type(s)} as Fixed>::read(x{i}) {{ Ok(v) => v, Err(e) => return Err(e) }};')
    rt.append(f'        Ok({name} {{ {", ".join(names)} }})\n    }}\n')
    rt.append(f'    #[total]\n    pub fn ssz_encode(&self) -> Vec<u8>\n'
              f'        ensures {{ let w = specs.write_value ({S}) self.now in w.0 × (result ≡ w.1) }}\n    {{\n'
              f'        let mut out = Vec::with_capacity({total});\n        self.write(&mut out);\n        out\n    }}\n')
    rt.append(f'    /// The same bytes, added to the end of `out`.\n    #[total]\n    pub fn ssz_append(&self, out: &mut Vec<u8>)\n'
              f'        ensures {{ let w = specs.write_value ({S}) self.now in w.0 × (out.new ≡ out.old ++ w.1) }}\n    {{\n'
              f'        self.write(out);\n    }}\n')
    rt.append(f'    #[total]\n    pub fn hash_tree_root(&self) -> Root\n'
              f'        ensures {{ result ≡ specs.root (specs.build_tree ({S}) self.now false []) }}\n    {{\n        self.root()\n    }}\n')
    vals = ', '.join(to_value(s, f'self.{f}') for f, s in zip(names, fields))
    rt.append(f'    #[total]\n    pub fn to_value(&self) -> Value\n        ensures {{ result ≡ self.now }}\n    {{\n'
              f'        Value::Sequence(vec![{vals}])\n    }}\n}}\n')

    # specs
    ss = '[ ' + ', '.join(spec(s) for s in fields) + ' ]'
    ms = ' '.join(f'm{i}' for i in range(n))
    vs = '[ ' + ', '.join(f'm{i}' for i in range(n)) + ' ]'
    sch = [spec(s) for s in fields]
    hyps = ' '.join(f'(write_value ({sch[i]}) m{i}).0 → length (write_value ({sch[i]}) m{i}).1 ≡ {widths[i]} →' for i in range(n))
    wires = right_concat([f'(write_value ({sch[i]}) m{i}).1' for i in range(n)])
    oks = ' '.join(f'o{i} l{i}' for i in range(n))
    sp.append(f'-- {name}\n')
    sp.append(f'pub {F}_{name}_write : ({ms} : Value) →\n    {hyps}\n'
              f'    let w = write_value ({F}_{name} false) (sequence (values {vs})) in\n'
              f'    w.0 × (w.1 ≡ {wires}) × (length w.1 ≡ {total})\n'
              f'{F}_{name}_write {ms} {oks} =\n'
              f'    let ss = {ss} in let vs = {vs} in\n'
              f'    let wire = write_struct_wire ss vs in\n'
              f'    let ok = write_struct_ok ss vs grind refl grind {nest([f"o{i}" for i in range(n)])} {nest([f"l{i}" for i in range(n)])}\n'
              f'        (grind ({", ".join(f"l{i}" for i in range(n))}, length-append)) in\n'
              f'    (ok, wire ∙ grind (append-nil, append_assoc), grind (wire, length-append, {", ".join(f"l{i}" for i in range(n))}))\n')
    xs = ' '.join(f'x{i}' for i in range(n))
    cat = right_concat([f'x{i}' for i in range(n)])
    lens = ' '.join(f'length x{i} ≡ {widths[i]} →' for i in range(n))
    reads = ' '.join(f'(read_value ({sch[i]}) x{i}).0 → m{i} ≡ (read_value ({sch[i]}) x{i}).1 →' for i in range(n))
    sp.append(f'pub {F}_{name}_wire : ({ms} : Value) →\n'
              f'    (write_value ({F}_{name} false) (sequence (values {vs}))).1 ≡ {wires}\n'
              f'{F}_{name}_wire {ms} =\n'
              f'    let ss = {ss} in let vs = {vs} in\n'
              f'    write_struct_wire ss vs ∙ grind (append-nil, append_assoc)\n')
    sp.append(f'pub {F}_{name}_read : (b {xs} : List ℕ) ({ms} : Value) → b ≡ {cat} →\n'
              f'    {lens}\n    {reads}\n'
              f'    let r = read_value ({F}_{name} false) b in r.0 × (sequence (values {vs}) ≡ r.1)\n'
              f'{F}_{name}_read b {xs} {ms} cat {" ".join(f"l{i}" for i in range(n))} {" ".join(f"o{i} y{i}" for i in range(n))} =\n'
              f'    let ss = {ss} in let xs = [ {", ".join(f"x{i}" for i in range(n))} ] in\n'
              f'    let len : length b ≡ {total} = grind (cat, length-append, {", ".join(f"l{i}" for i in range(n))}) in\n'
              f'    let at = read_struct_at ss b xs (struct_parts_of ss b xs grind (grind (cat, append-nil, append_assoc))) in\n'
              f'    (at.0.1 (grind, grind, grind, (grind, grind, grind (drop_of_length-le b {{i = {total}}} omega), {nest([f"o{i}" for i in range(n)])})),\n'
              f'     sym (at.1 ∙ grind ({", ".join(f"y{i}" for i in range(n))})))\n')
    sp.append(f'pub {F}_{name}_reject : (b {xs} : List ℕ) → b ≡ {cat} → {lens}\n'
              f'    (read_value ({F}_{name} false) b).0 → (field_reads [ {", ".join(f"x{i}" for i in range(n))} ] {ss}).0\n'
              f'{F}_{name}_reject b {xs} cat {" ".join(f"l{i}" for i in range(n))} ok =\n'
              f'    let ss = {ss} in let xs = [ {", ".join(f"x{i}" for i in range(n))} ] in\n'
              f'    let at = read_struct_at ss b xs (struct_parts_of ss b xs grind (grind (cat, append-nil, append_assoc))) in\n'
              f'    (at.0.0 ok).3.3\n')
    rootlist = ', '.join(f'root (build_tree ({sch[i]}) m{i} false [])' for i in range(n))
    sp.append(f'pub {F}_{name}_root : ({ms} : Value) →\n'
              f'    root (build_tree ({F}_{name} false) (sequence (values {vs})) false []) ≡ merkle_roots {d} [ {rootlist} ]\n'
              f'{F}_{name}_root {ms} =\n'
              f'    let ss = {ss} in let vs = {vs} in\n'
              f'    ap root (struct_tree ss vs) ∙ tree_roots {d} _\n')

    # proofs
    ns = lambda base, i: f'known.{base}{suffix(i)}'
    fm = lambda i: model_antt(fields[i], f's.{an(names[i])}')
    p = f'structs-{F}-impl-Fixed-for-{name}'
    facts = ['known.end-out'] + [f'known.split_at_mut-x{i}.ensures.writes_back' for i in range(n - 1)] + \
        [f'known.end-x{i}' for i in range(n - 1)] + [f'known.end-rest{suffix(i)}' for i in range(n - 1)] + \
        [f'known.put{suffix(i)}.ensures.value' for i in range(n)]
    pf.append(f'pub {p}-put-returns {{𝓁}} : needs.{p}-put-returns-goal {{𝓁}}\n{p}-put-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              f'    let w = {F}_{name}_wire {" ".join(f"({fm(i)})" for i in range(n))} in\n'
              f'    rw (s.is) (grind only (w, {", ".join(facts)}, append_assoc))\n')
    # plan: the fields' nodes grow the plan; their forest reduces to the container's node
    sch = [spec(s_) for s_ in fields]
    ts = [f'build_tree ({sch[i]}) ({fm(i)}) false []' for i in range(n)]
    grow = ['    let s = known.fields_of-self in', '    let g0 = grown_start known.args.plan.old known.requires in']
    bor = lambda i: 'known.args.plan.old' if i < 0 else ('known.borrow-plan.new' if i == 0 else f'known.borrow-plan-{i + 1}.new')
    for i in range(n):
        ids_ = ('[ ' + ', '.join(f'known.plan-r{j}.result' for j in range(i)) + ' ]') if i else '[]'
        tss_ = ('[ ' + ', '.join(f'({ts[j]})' for j in range(i)) + ' ]') if i else '[]'
        grow.append(f'    let g{i + 1} = grown_step known.args.plan.old {bor(i - 1)} {bor(i)} {ids_} {tss_} known.plan-r{i}.result ({ts[i]}) g{i} known.plan-r{i}.ensures.value in')
    ss_ = '[ ' + ', '.join(sch) + ' ]'
    vs_ = '[ ' + ', '.join(f'({fm(i)})' for i in range(n)) + ' ]'
    pf.append(f'pub {p}-plan-reduce-allowed {{𝓁}} : needs.{p}-plan-reduce-allowed-goal {{𝓁}}\n{p}-plan-reduce-allowed known =\n'
              + '\n'.join(grow) + f'\n    λ bad. absurd (bad (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2)\n')
    pf.append(f'pub {p}-plan-returns {{𝓁}} : needs.{p}-plan-returns-goal {{𝓁}}\n{p}-plan-returns known =\n'
              + '\n'.join(grow) + f'\n    rw (s.is) (grown_struct {ss_} {vs_} known.args.plan.old {bor(n - 1)} known.args.plan.new {"[ " + ", ".join(f"known.plan-r{j}.result" for j in range(n)) + " ]"} known.reduce.result g{n} (known.reduce.ensures.value (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2))\n')
    pf.append(f'pub {p}-valid-returns {{𝓁}} : needs.{p}-valid-returns-goal {{𝓁}}\n{p}-valid-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              + ''.join(f'    let e{i} = {ns("valid", i)}.ensures.value in\n' for i in range(n)) +
              f'    let w = {F}_{name}_write {" ".join(f"({fm(i)})" for i in range(n))} {" ".join(f"e{i}.0 e{i}.1" for i in range(n))} in\n'
              f'    rw (s.is) (w.0, w.2, {nest([f"e{i}.2" for i in range(n)])})\n')
    pf.append(f'pub {p}-root-returns {{𝓁}} : needs.{p}-root-returns-goal {{𝓁}}\n{p}-root-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              f'    let t = {F}_{name}_root {" ".join(f"({fm(i)})" for i in range(n))} in\n'
              f'    rw (s.is) (grind (t, known.merkle.ensures.value, {", ".join(ns("root", i) + ".ensures.value" for i in range(n))}))\n')
    d_ = f'structs-{F}-impl-{name}-ssz_decode'
    # the slices: x_i and the rests
    splits = []
    for i in range(n - 1):
        splits.append(f'known.split_at-x{i}')
    xs_k = [f'{splits[i]}.result.0.now' for i in range(n - 1)] + [f'{splits[n - 2]}.result.1.now' if n > 1 else 'known.args.bytes.now']
    rests = ['known.args.bytes.now'] + [f'{splits[i]}.result.1.now' for i in range(n - 2)]
    cat_lets = ''.join(f'    let k{i} = split_cat {rests[i]} {xs_k[i]} {xs_k[i + 1] if i == n - 2 else rests[i + 1]} {widths[i]} {splits[i]}.ensures.front {splits[i]}.ensures.rest in\n' for i in range(n - 1))
    chain = f'k{n - 2}' if n > 1 else 'refl'
    for i in reversed(range(n - 2)):
        chain = f'k{i} ∙ ap (λ r. x{i} ++ r) ({chain})'
    xlets = ''.join(f'    let x{i} = {xs_k[i]} in\n' for i in range(n))
    okname = lambda i: 'in-Ok' if i == 0 else ('in-Ok-read' if i == 1 else f'in-Ok-read-{i}')
    errname = lambda i: 'in-Err' if i == 0 else ('in-Err-read' if i == 1 else f'in-Err-read-{i}')
    ylets = ''.join(f'    let y{i} : (read_value ({sch[i]}) x{i}).0 × ({model_antt(fields[i], f"known.{okname(i)}.field-0")} ≡ (read_value ({sch[i]}) x{i}).1) =\n'
                    f'        rw known.{okname(i)}.is at {ns("read", i)}.ensures.value in\n' for i in range(n))
    len_lets = ''.join(f'    let s{i} = split_len {rests[i]} {xs_k[i]} {xs_k[i + 1] if i == n - 2 else rests[i + 1]} {widths[i]} {splits[i]}.ensures.front {splits[i]}.ensures.rest {splits[i]}.ensures.fits in\n' for i in range(n - 1))
    size = f'known.if-len-ne{total}.is, known.len.ensures.value'
    lens_k = ' '.join(f'(s{i}.0)' for i in range(n - 1)) + (f' (grind only ({size}, ' + ', '.join(f's{i}.1' for i in range(n - 1)) + '))' if n > 1 else f' (grind only ({size}))')
    common = (f'    let b = known.args.bytes.now in\n{xlets}{cat_lets}{len_lets}'
              f'    let cat : b ≡ {cat} = {chain} in\n')
    pf.append(f'pub {d_}-returns {{𝓁}} : needs.{d_}-returns-goal {{𝓁}}\n{d_}-returns known =\n{common}{ylets}'
              f'    {F}_{name}_read b {xs} {" ".join("(" + model_antt(fields[i], f"known.{okname(i)}.field-0") + ")" for i in range(n))} cat {lens_k}\n'
              f'        {" ".join(f"y{i}.0 y{i}.1" for i in range(n))}\n')
    for i in range(n):
        if fields[i][0] in ('struct', 'bool') or fields[i] == DEPOSIT_PROOF:
            # Only these refuse bytes of the right width.
            g = f'{d_}-returns-in-Err{suffix(i)}'
            proj = 'r' + ''.join('.1' for _ in range(i)) + '.0'
            pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n{common}'
                      f'    let bad : (read_value ({sch[i]}) x{i}).0 → ⊥ = rw known.{errname(i)}.is at {ns("read", i)}.ensures.value in\n'
                      f'    λ ok. let r = {F}_{name}_reject b {xs} cat {lens_k} ok in bad {proj}\n')
    return '\n'.join(rt), '\n'.join(sp), '\n'.join(pf)



# ---- checked containers: variable fields, lists, bits and preset numbers

RESERVED = {'data', 'open', 'record', 'where', 'in', 'let', 'mod', 'use', 'from', 'pub', 'with'}


def an(f):
    """A field name as AnTT writes it."""
    return f'«{f}»' if f in RESERVED else f


def preset(s):
    """Whether the schema depends on the preset."""
    k = s[0]
    varies = lambda n: n.sym is not None if WITH else n[0] != n[1]
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return varies(s[1])
    if k in ('list_of', 'vector_of'):
        return preset(s[1]) or varies(s[2])
    if k == 'prog':
        return preset(s[1])
    if k == 'struct':
        return any(preset(f) for f in parts(s[1]))
    return False


def width(s):
    """The width of a schema of fixed size, as (minimal, mainnet) or over a preset as a `Width`, or None."""
    k = s[0]
    if WITH:
        if k in ('uint', 'bool'):
            return Width(s[1] if k == 'uint' else 1)
        if k == 'byte_vector':
            return Width(1).times(s[1])
        if k == 'bit_vector':
            return Width((s[1][0] + 7) // 8) if s[1].sym is None else Width(1, {f'({s[1].sym} - 1) / 8': 1})
        if k == 'vector_of':
            w = width(s[1])
            return None if w is None else w.times(Num(s[2], getattr(s[2], 'sym', None)))
        if k == 'struct':
            t = SCHEMAS[s[1]]
            ws = [width(f) for f in ([t[1]] if t[0] == 'alias' else t[1])]
            return None if None in ws else sum(ws, Width())
        return None
    if k == 'uint':
        return (s[1], s[1])
    if k == 'bool':
        return (1, 1)
    if k == 'byte_vector':
        return s[1]
    if k == 'bit_vector':
        return tuple((n + 7) // 8 for n in s[1])
    if k == 'vector_of':
        w = width(s[1])
        return None if w is None else (w[0] * s[2][0], w[1] * s[2][1])
    if k == 'struct' and SCHEMAS[s[1]][0] == 'union':
        return None
    if k == 'struct' and SCHEMAS[s[1]][0] in ('progressive', 'alias'):
        return width(SCHEMAS[s[1]][1])
    if k == 'struct':
        ws = [width(f) for f in SCHEMAS[s[1]][1]]
        return None if None in ws else (sum(w[0] for w in ws), sum(w[1] for w in ws))
    return None


def basic(s):
    return s[0] in ('uint', 'bool')


# A byte list with no limit, as an item: `ProgressiveBytes`.
PROGRESSIVE_BYTES = ('prog', ('byte_list', (2 ** 64 - 1, 2 ** 64 - 1)))


def inside(s):
    """A progressive list as the list inside it: it holds the same Rust value."""
    return s[1] if s[0] == 'prog' else s


def progressive(call):
    """The call that does for a progressive list what `call` does for the list inside it."""
    code, callee = call[:2]
    return (code.replace(f'{callee}(', f'progressive_{callee}(', 1), f'progressive_{callee}', *call[2:])


# Whether `checked_type` writes a state whose lists keep their hashes, for src/cached/: `cached_state` sets it.
CACHED = False

LISTS = ('list_basic', 'list_fixed')
VECTORS = ('vector_basic', 'vector_fixed')


def held(s, v):
    """The items of field `v`, a list or a byte list: a cached list's model has its limit beside them."""
    return f'(Cached.entries {v})' if CACHED and kind(s) in LISTS + ('bytes',) else v


def kind(s):
    k = s[0]
    if k == 'prog':
        return 'progressive'
    if plain(s):
        return 'fixed'
    if k == 'bit_vector':
        return 'bitvector'
    if k == 'bit_list':
        return 'bitlist'
    if k == 'byte_list':
        return 'bytes'
    if k == 'list_of':
        if s[1][0] == 'byte_list':
            return 'txs'
        if s[1] == PROGRESSIVE_BYTES:
            return 'ptxs'
        if plain(s[1]):
            return 'list_basic' if basic(s[1]) else 'list_fixed'
        return 'list_checked' if width(s[1]) is not None else 'list_var'
    if k == 'vector_of':
        if not plain(s[1]):
            assert width(s[1]) is not None, f'{s}: vector items must have one width'
            return 'vector_checked'
        return 'vector_basic' if basic(s[1]) else 'vector_fixed'
    if k == 'struct':
        return 'checked'
    raise ValueError(s)


def num_rt(n, hint='width'):
    if isinstance(n, Width):
        return width_method(n, hint) if n.terms else str(n.const)
    if WITH:
        sym = getattr(n, 'sym', None)
        return str(n[1]) if sym is None else 'preset.' + re.sub(r'[()]| m|m\.', '', sym) + '()'
    a, b = n
    return str(a) if a == b else f'pick(minimal, {a}, {b})'


def num_sp(n, m):
    if isinstance(n, Width):
        return re.sub(r'\bm\b', m, n.text())
    if WITH:
        sym = getattr(n, 'sym', None)
        return str(n[1]) if sym is None else re.sub(r'\bm\b', m, sym)
    a, b = n
    return str(a) if a == b else f'(cond {m} {a} {b})'


def rtype(s):
    if CACHED and s[0] == 'prog':
        return f'ProgressiveList<{rust_type(s[1][1])}>'
    s = inside(s)
    k = kind(s)
    if k == 'fixed':
        return rust_type(s)
    if k == 'bitvector':
        return 'Bitvector'
    if k == 'bitlist':
        return 'Bitlist'
    if CACHED and k in LISTS + VECTORS:
        return f'{"List" if k in LISTS else "Vector"}<{rust_type(s[1])}>'
    if CACHED and k in ('bytes', 'checked'):
        return 'List<u8>' if k == 'bytes' else f'Kept<{s[1]}>'
    if CACHED and k == 'vector_checked':
        return f'Kept<Vec<{s[1][1]}>>'
    if k == 'bytes':
        return 'Vec<u8>'
    if k == 'txs':
        return 'Vec<Transaction>'
    if k == 'ptxs':
        return 'Vec<ProgressiveBytes>'
    if k in ('list_basic', 'list_fixed', 'vector_basic', 'vector_fixed'):
        return f'Vec<{rust_type(s[1])}>'
    if k in ('list_var', 'list_checked', 'vector_checked'):
        return f'Vec<{s[1][1]}>'
    if k == 'checked':
        return s[1]
    raise ValueError(s)


def cmodel(s, v):
    """The model of field `v` of schema `s`, as a `Value` (with `specs.`)."""
    s = inside(s)
    k = kind(s)
    if k == 'fixed':
        return model(s, v)
    if k == 'bitvector':
        return v
    if k == 'bytes':
        return f'specs.octets {held(s, v)}'
    if k in LISTS + VECTORS:
        return f'specs.sequence (specs.values (map (λ x. {model(s[1], "x")}) {held(s, v)}))'
    if k in ('txs', 'ptxs', 'list_var', 'list_checked', 'vector_checked'):
        return f'specs.sequence (specs.values (map (λ x. x) {v}))'
    return v


class Names:
    """The names Rattle gives the calls of one function, in order: `f`, then `f-2`, `f-3`, ..."""

    def __init__(self):
        self.seen = {}
        self.matches = 0

    def call(self, base):
        n = self.seen.get(base, 0) + 1
        self.seen[base] = n
        return base if n == 1 else f'{base}-{n}'

    def ok(self, callee):
        """The facts of the `Ok` arm of a `match` on a call: the first match of a function is bare."""
        self.matches += 1
        if self.matches == 1:
            return 'in-Ok', 'in-Err'
        n = self.seen.get('in:' + callee, 0) + 1
        self.seen['in:' + callee] = n
        sfx = '' if n == 1 else f'-{n}'
        return f'in-Ok-{callee}{sfx}', f'in-Err-{callee}{sfx}'


def cached_name(k):
    return 'list' if k in LISTS else 'vector' if k in VECTORS else 'bytes'


def size_call(s, f, N):
    """The call that sizes field `f`: (code, callee base) or None for a fixed field."""
    if s[0] == 'prog':
        return progressive(size_call(s[1], f, N))
    k = kind(s)
    if k == 'fixed':
        return None
    lim = lambda n: num_rt(n)
    if CACHED and k in LISTS + VECTORS + ('bytes',):
        fn = f'{cached_name(k)}_size'
        return f'{fn}(&self.{f}, {lim(s[-1])})', fn, False
    if k == 'bitvector':
        return f'self.{f}.size({lim(s[1])})', 'size', False
    if k == 'bitlist':
        return f'self.{f}.size({lim(s[1])})', 'size', False
    if k == 'bytes':
        return f'bytelist_size(&self.{f}, {lim(s[1])})', 'bytelist_size', True
    if k in ('list_basic', 'list_fixed'):
        return f'list_size(&self.{f}, {lim(s[2])})', 'list_size', True
    if k in ('vector_basic', 'vector_fixed'):
        return f'vector_size(&self.{f}, {lim(s[2])})', 'vector_size', True
    if k in ('txs', 'ptxs', 'list_var'):
        return f'var_list_size(&self.{f}, {lim(s[2])}, {ref()})', 'var_list_size', True
    if k == 'list_checked':
        return f'checked_list_size(&self.{f}, {lim(s[2])}, {ref()})', 'checked_list_size', True
    if k == 'vector_checked' and not CACHED:
        return f'checked_vector_size(&self.{f}, {lim(s[2])}, {ref()})', 'checked_vector_size', True
    return f'self.{f}.size_at({arg()})', 'size_at', False


def write_call(s, f):
    """(code, callee base, takes a slice, its ensures is a Fixed triple)."""
    if s[0] == 'prog':
        return progressive(write_call(s[1], f))
    k = kind(s)
    lim = num_rt
    if k == 'fixed':
        return f'self.{f}.write(out)', 'write', False, True
    if CACHED and k in LISTS + VECTORS + ('bytes',):
        fn = f'write_{cached_name(k)}'
        return f'{fn}(&self.{f}, {lim(s[-1])}, out)', fn, False, False
    if k == 'bitvector':
        return f'self.{f}.write({lim(s[1])}, out)', 'write', False, False
    if k == 'bitlist':
        return f'self.{f}.write({lim(s[1])}, out)', 'write', False, False
    if k == 'bytes':
        return f'write_bytelist(&self.{f}, {lim(s[1])}, out)', 'write_bytelist', True, False
    if k in ('list_basic', 'list_fixed', 'vector_basic', 'vector_fixed'):
        # Byte arrays and uint8 items write as their bytes, in one append.
        item = s[1]
        if item[0] == 'byte_vector':
            fn = 'write_list_bytes' if k.startswith('list') else 'write_vector_bytes'
        elif item == ('uint', 1) and k.startswith('list'):
            fn = 'write_list_u8'
        else:
            fn = 'write_list' if k.startswith('list') else 'write_vector'
        return f'{fn}(&self.{f}, {lim(s[2])}, out)', fn, True, False
    if k in ('txs', 'ptxs', 'list_var'):
        return f'write_var_list(&self.{f}, {lim(s[2])}, {ref()}, out)', 'write_var_list', True, False
    if k == 'list_checked':
        return f'write_checked_list(&self.{f}, {lim(s[2])}, {ref()}, out)', 'write_checked_list', True, False
    if k == 'vector_checked' and not CACHED:
        return f'write_checked_vector(&self.{f}, {lim(s[2])}, {ref()}, out)', 'write_checked_vector', True, False
    return f'self.{f}.write_at({arg()}, out)', 'write_at', False, False


def read_call(s, x):
    if s[0] == 'prog':
        return progressive(read_call(s[1], x))
    k = kind(s)
    lim = num_rt
    if k == 'fixed':
        return f'<{rust_type(s)} as Fixed>::read({x})', 'read'
    if CACHED and k in LISTS + VECTORS + ('bytes',):
        fn = f'read_{cached_name(k)}'
        return f'{fn}({x}, {lim(s[-1])})', fn
    if CACHED and k in ('checked', 'vector_checked'):
        return f'{rtype(s).replace("Kept<", "Kept::<", 1)}::read_at({x}, {arg()})', 'read_at'
    if k == 'bitvector':
        return f'Bitvector::read({x}, {lim(s[1])})', 'read'
    if k == 'bitlist':
        return f'Bitlist::read({x}, {lim(s[1])})', 'read'
    if k == 'bytes':
        return f'read_bytelist({x}, {lim(s[1])})', 'read_bytelist'
    if k in ('list_basic', 'list_fixed', 'vector_basic', 'vector_fixed'):
        # Byte arrays read in one copy.
        fn = ('read_list' if k.startswith('list') else 'read_vector') + ('_bytes' if s[1][0] == 'byte_vector' else '')
        if s[1] == ('uint', 1) and k.startswith('list'):
            fn = 'read_list_u8'
        return f'{fn}({x}, {lim(s[2])})', fn
    if k in ('txs', 'ptxs', 'list_var'):
        return f'read_var_list({x}, {lim(s[2])}, {ref()})', 'read_var_list'
    if k == 'list_checked':
        return f'read_checked_list({x}, {lim(s[2])}, {ref()})', 'read_checked_list'
    if k == 'vector_checked':
        return f'read_checked_vector({x}, {lim(s[2])}, {ref()})', 'read_checked_vector'
    return f'{s[1]}::read_at({x}, {arg()})', 'read_at'


def in_pieces(s):
    """How a variable part goes through a stream: 'list' or 'var_list' item by item, 'at' field by field, or None for whole."""
    field = inside(s)
    k = kind(field)
    if k in LISTS and field[1] != ('uint', 1):
        return 'list'
    if k in ('txs', 'ptxs', 'list_var'):
        return 'var_list'
    if k == 'checked' and SCHEMAS[field[1]][0] in ('container', 'pcontainer'):
        return 'at'
    return None


def stream_call(s, f):
    """`write_call` for a part that goes to the sink in pieces, or None."""
    how, field = in_pieces(s), inside(s)
    if how is None:
        return None
    if how == 'at':
        return f'self.{f}.stream_at({arg()}, out, sink)', 'stream_at', False, False
    on = f', {ref()}' if how == 'var_list' else ''
    call = f'stream_{how}(&self.{f}, {num_rt(field[2])}{on}, out, sink)', f'stream_{how}', True, False
    return progressive(call) if s[0] == 'prog' else call


def pull_call(s, n, lim):
    """The call that reads a variable part of `n` bytes from the source in pieces, or None: (code, callee)."""
    how, field = in_pieces(s), inside(s)
    if how is None:
        return None
    if how == 'at':
        return f'{field[1]}::pull_at(source, {n}, {arg()}, buf)', 'pull_at'
    on = f', {ref()}' if how == 'var_list' else ''
    call = f'pull_{how}(source, {n}, {lim}{on}, buf)', f'pull_{how}'
    return progressive(call) if s[0] == 'prog' else call


def sink_method(S):
    """`sink_at` of a type that `stream_at` writes, at schema `S`."""
    return f'''    /// The value's bytes to a sink, if it has them.
    #[total]
    pub(crate) fn sink_at{over_with("S: Sink")}(&self, {param()}, sink: &mut S) -> Result<(), Error>
        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok _ ↦ w.0 × (S-Sink.seen sink.new ≡ S-Sink.seen sink.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (S-Sink.seen sink.new ≡ S-Sink.seen sink.old) ] }}
    {{
        let n = match self.size_at({arg()}) {{ Ok(n) => n, Err(e) => return Err(e) }};
        let mut out = Vec::with_capacity(if n < HOLD {{ n }} else {{ HOLD }});
        self.stream_at({arg()}, &mut out, sink);
        flush(&mut out, sink);
        Ok(())
    }}
'''


def sink_proof(p, T):
    """The proof of `sink_at`, for the type of the prefix `p` with schema `T`."""
    return f'''pub {p}-sink_at-returns {{𝓁}} : needs.{p}-sink_at-returns-goal {{𝓁}}
{p}-sink_at-returns generics known =
    let m = {at_known()} in let e = rw known.in-Ok.is at known.size_at.ensures.value in let w = (write_value ({T}) known.args.self.now).1 in
    let k = generics.S-Sink.seen known.args.sink.old in
    (e.0, known.flush.ensures.value.0 ∙ known.stream_at.ensures.value ∙ ap (λ o. (k ++ o) ++ w) known.with_capacity-out.ensures.value ∙ ap (λ o. o ++ w) (append-nil k))
'''


def pull_promise(S):
    return (f'        ensures {{ elim result [ Ok v ↦ Flow.Pulled ({S}) len (S-Source.rest source.old) (S-Source.rest source.new) v '
            f'| Err e ↦ Flow.Refused ({S}) len (S-Source.rest source.old) ] }}\n    {{')


def source_method(name, S):
    """`source_at` of a type that `pull_at` reads, at schema `S`."""
    return f'''    /// The value that the next `len` bytes of the source are, if they are one.
    #[total]
    pub(crate) fn source_at{over_with("S: Source")}(source: &mut S, len: usize, {param()}) -> Result<{name}, Error>
{pull_promise(S)}
        let mut buf = Vec::new();
        {name}::pull_at(source, len, {arg()}, &mut buf)
    }}
'''


def streams(name):
    """Whether a type goes to a sink and from a source in parts: a container with variable parts."""
    return SCHEMAS[name][0] in ('container', 'pcontainer') and width(('struct', name)) is None


def root_call(s, f):
    """(code, callee base, returns a Result, takes a slice)."""
    k = kind(s)
    lim = num_rt
    if k == 'fixed':
        return f'self.{f}.root()', 'root', False, False
    if k == 'bitvector':
        return f'self.{f}.root({lim(s[1])})', 'root', True, False
    if k == 'bitlist':
        return f'self.{f}.root({lim(s[1])})', 'root', True, False
    if k == 'bytes':
        return f'bytelist_root(&self.{f}, {lim(s[1])})', 'bytelist_root', False, True
    if k == 'list_basic':
        return f'basic_list_root(&self.{f}, {lim(s[2])})', 'basic_list_root', True, True
    if k == 'list_fixed':
        return f'list_root(&self.{f}, {lim(s[2])})', 'list_root', True, True
    if k == 'vector_basic':
        return f'basic_vector_root(&self.{f}, {lim(s[2])})', 'basic_vector_root', True, True
    if k == 'vector_fixed':
        return f'vector_root(&self.{f}, {lim(s[2])})', 'vector_root', True, True
    if k in ('txs', 'ptxs', 'list_var'):
        return f'var_list_root(&self.{f}, {lim(s[2])}, {ref()})', 'var_list_root', True, True
    if k == 'list_checked':
        return f'checked_list_root(&self.{f}, {lim(s[2])}, {ref()})', 'checked_list_root', True, True
    if k == 'vector_checked':
        return f'checked_vector_root(&self.{f}, {lim(s[2])}, {ref()})', 'checked_vector_root', True, True
    return f'self.{f}.root_at({arg()})', 'root_at', True, False


def cons_eq(n):
    """`[ v0, … ] ≡ [ w0, … ]` from `y0 : v0 ≡ w0`, …."""
    out = 'refl'
    for i in reversed(range(n)):
        out = f'ap₂ (λ a l. a ∷ l) y{i} ({out})'
    return out


def rspec(t):
    """A schema's AnTT text as a Rattle contract writes it."""
    t = re.sub(r'\b(unsigned|byte_vector|byte_list|bit_vector|bit_list|boolean|list_of|vector_of|progressive_of)\b', r'specs.\1', t)
    where = lambda m: 'Presets.' if m[2] == '_with' else 'specs.' if m[1].startswith('deneb_') else SM
    return re.sub(rf'\b((?:deneb|{F})_(?:(?!_with\b)\w)+)(_with\b)?', lambda m: where(m) + m[0], t)



def plan_call(s, f):
    """The call that puts field `f` into the plan: (code, callee base)."""
    if s[0] == 'prog':
        if s[1][0] == 'list_of' and s[1][1] == ('uint', 1) and not CACHED:
            return f'progressive_plan_list_u8(&self.{f}, {num_rt(s[1][2])}, plan)', 'progressive_plan_list_u8'
        return progressive(plan_call(s[1], f))
    k = kind(s)
    lim = num_rt
    if k == 'fixed':
        return f'self.{f}.plan(plan)', 'plan'
    if CACHED and k in LISTS + VECTORS + ('bytes',):
        fn = f'plan_{cached_name(k)}'
        return f'{fn}(&self.{f}, {lim(s[-1])}, plan)', fn
    if k == 'bitvector':
        return f'self.{f}.plan({lim(s[1])}, plan)', 'plan'
    if k == 'bitlist':
        return f'self.{f}.plan({lim(s[1])}, plan)', 'plan'
    if k == 'bytes':
        return f'plan_bytelist(&self.{f}, {lim(s[1])}, plan)', 'plan_bytelist'
    if k == 'list_basic':
        return f'plan_basic_list(&self.{f}, {lim(s[2])}, plan)', 'plan_basic_list'
    if k == 'vector_basic':
        return f'plan_basic_vector(&self.{f}, {lim(s[2])}, plan)', 'plan_basic_vector'
    if k == 'list_fixed':
        if rowed(s[1]):
            return f'plan_rows(&self.{f}, {lim(s[2])}, plan)', 'plan_rows'
        return f'plan_list(&self.{f}, {lim(s[2])}, plan)', 'plan_list'
    if k == 'vector_fixed':
        return f'plan_vector(&self.{f}, {lim(s[2])}, plan)', 'plan_vector'
    if k in ('txs', 'ptxs', 'list_var'):
        return f'plan_var_list(&self.{f}, {lim(s[2])}, {ref()}, plan)', 'plan_var_list'
    if k == 'list_checked':
        return f'plan_checked_list(&self.{f}, {lim(s[2])}, {ref()}, plan)', 'plan_checked_list'
    if k == 'vector_checked' and not CACHED:
        return f'plan_checked_vector(&self.{f}, {lim(s[2])}, {ref()}, plan)', 'plan_checked_vector'
    return f'self.{f}.plan_at({arg()}, plan)', 'plan_at'

# The fields of a state that hold an item for each validator, and the randao mixes: most of its hashes. `plan_on` hashes
# these on several threads (src/cached/threads.rt).
POOLED = {'validators', 'balances', 'inactivity_scores', 'previous_epoch_participation', 'current_epoch_participation', 'randao_mixes'}


def shared_call(s, f):
    """`plan_call`, on a pool's threads for the fields in POOLED."""
    if f not in POOLED:
        return plan_call(s, f)
    fn = ('progressive_plan_list' if s[0] == 'prog' else
          {'list_basic': 'plan_list', 'list_fixed': 'plan_list', 'vector_fixed': 'plan_vector', 'bytes': 'plan_bytes'}[kind(s)])
    return f'threads::{fn}(&self.{f}, {num_rt(inside(s)[-1])}, pool, plan)', fn


def plans(name):
    """The methods that put a container's fields into a plan: each one's name, and its call for a field."""
    return [('plan_at', plan_call)] + ([('plan_on', shared_call)] if name == 'BeaconState' and F in STATES and not CACHED else [])



def plus(terms):
    return ' + '.join(terms)


def threaded_root(name, sp, ma, mp, body=None, with_=''):
    """A state's root on several threads: the contract of `hash_tree_root`."""
    body = body or (f'        if threads <= 1 {{ return self.hash_tree_root{with_}({ma}); }}\n'
                    f'        if let Err(e) = self.size_at({ma}) {{ return Err(e); }}\n'
                    f'        let pool = threads::pool(threads);\n'
                    f'        let mut plan = part();\n'
                    f'        let r = self.plan_on({ma}, &pool, &mut plan);\n'
                    f'        Ok(finish(plan, r, crate::lanes::WIDE))\n')
    return (f'\n    /// `hash_tree_root{with_}`, on up to `threads` threads, this one among them. It starts the others anew for each call. With one\n'
            f'    /// thread it is `hash_tree_root{with_}` itself, and where the system refuses a thread, those that there are do its work.\n'
            f'    #[partial]\n    #[never_panics]\n    pub fn hash_tree_root_threads{with_}(&self, {mp}, threads: usize) -> Result<Root, Error>\n'
            f'        ensures {{ let writes = (specs.write_value ({sp}) self.now).0 in elim result [ Ok r ↦ writes × (r ≡ specs.root (specs.build_tree ({sp}) self.now false [])) | Err e ↦ (writes → ⊥) ] }}\n    {{\n'
            f'{body}    }}\n')


def snake(name):
    return re.sub(r'(?<!^)(?=[A-Z])', '_', name).lower().replace('b_l_s', 'bls')


def schema_at(name, pre, numbers=NUMBERS):
    """A type's schema as a Rattle contract writes it, at the preset of the function."""
    if WITH:
        return f'Presets.{owner(name)}_{name}_with {numbers}' if pre else f'{SM}{owner(name)}_{name} false'
    return f'{SM}{F}_{name} minimal'


def known_preset(text):
    """A proof's `@M@`: the preset of the function, and over a `Sizes` what every one promises. The proofs of a function
    with a type parameter also take its `generics`."""
    text = text.replace('@M@', f'let m = {at_known()} in' + (' let g = known.good.ensures.value in' if WITH else ''))
    if WITH:
        generic = r'(?:\w+-(?:size|write|read|root|plan|encode|append|hash|threads)_(?:at|on|fields)|super-(?:Variable|Checked)In-P)'
        text = re.sub(rf'^(structs-\w+-impl-{generic}-\S+) known =', r'\1 generics known =', text, flags=re.M)
    return text


def promised(fields):
    """What `grind` needs of `g : Good m` for the widths in some fields, at any depth."""
    found, todo = [], list(fields)
    while todo:
        s = todo.pop()
        if s[0] == 'bit_vector' and s[1].sym:
            found.append(s[1].sym)
        elif s[0] in ('list_of', 'vector_of'):
            if s[0] == 'vector_of' and getattr(s[2], 'sym', None):
                found.append(s[2].sym)
                inner = SCHEMAS[s[1][1]] if s[1][0] == 'struct' else s[1]
                if inner[0] == 'alias' and inner[1][2].sym:
                    found.append(f'{s[2].sym} * {inner[1][2].sym}')
            todo.append(s[1])
        elif s[0] in ('prog', 'alias'):
            todo.append(s[1])
        elif s[0] in ('container', 'pcontainer'):
            todo.extend(s[1])
        elif s[0] == 'struct':
            todo.append(SCHEMAS[s[1]])
    counts = good_counts()
    return ', '.join(['tt'] + [f'g.{i}' for i in sorted({counts.index(c) for c in found})])


def good_counts():
    """The lengths that `Good` bounds in specs/Presets.antt, in order."""
    text = (ROOT / 'specs/Presets.antt').read_text()
    body = re.search(r'^Good p =\n((?:    .*\n)+)', text, re.M)[1]
    out = []
    for line in body.splitlines():
        c = re.sub(r'\bp\b', 'm', line.strip().removesuffix(' ×').removeprefix('Count '))
        out.append(c[1:-1] if '*' in c else c)
    return out


def stream_methods(name, S, param_, x, with_=''):
    """The public methods that a type with variable parts has for sinks and sources, at the preset `x`."""
    P = f', {param_}' if param_ else ''
    about = ' The preset says how long its vectors and lists may be.' if with_ else ''
    return f"""
    /// The value's SSZ bytes to a sink, if it has them, without the whole of them in memory (see `structs::flow`). An error
    /// leaves the sink as it was.{about}
    #[total]
    pub fn ssz_write_to{with_}<S: Sink>(&self{P}, sink: &mut S) -> Result<(), Error>
        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok _ ↦ w.0 × (S-Sink.seen sink.new ≡ S-Sink.seen sink.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (S-Sink.seen sink.new ≡ S-Sink.seen sink.old) ] }}
    {{
        self.sink_at({x}, sink)
    }}

    /// The value whose SSZ bytes the next `len` bytes of a source are, if they are one, without the whole of them in memory.
    /// It takes those bytes and no more. After an error nothing is promised of where the source stands.
    #[total]
    pub fn ssz_read_from{with_}<S: Source>(source: &mut S, len: usize{P}) -> Result<{name}, Error>
{pull_promise(S)}
        {name}::source_at(source, len, {x})
    }}
"""


def codec_methods(name, S, param_, call, with_=''):
    """The public methods of a type that may refuse: the contract at schema `S`, and the bodies that `call` gives."""
    P = f', {param_}' if param_ else ''
    W = f'let w = specs.write_value ({S}) self.now in'
    about = ' The preset says how long its vectors and lists may be.' if with_ else ''
    return f"""    /// The SSZ bytes of the value, if it has them.{about}
    #[total]
    pub fn ssz_encode{with_}(&self{P}) -> Result<Vec<u8>, Error>
        ensures {{ {W} elim result [ Ok b ↦ w.0 × (b ≡ w.1) | Err e ↦ (w.0 → ⊥) ] }}
    {{
{call('encode')}    }}

    /// The same bytes, added to the end of `out`. An error leaves `out` as it was.
    #[total]
    pub fn ssz_append{with_}(&self{P}, out: &mut Vec<u8>) -> Result<(), Error>
        ensures {{ {W} elim result [ Ok _ ↦ w.0 × (out.new ≡ out.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (out.new ≡ out.old) ] }}
    {{
{call('append')}    }}

    /// The value whose SSZ bytes these are, if they are one.
    #[total]
    pub fn ssz_decode{with_}(bytes: &[u8]{P}) -> Result<{name}, Error>
        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}
    {{
{call('decode')}    }}

    /// The hash tree root of the value, if it has one.
    #[total]
    pub fn hash_tree_root{with_}(&self{P}) -> Result<Root, Error>
        ensures {{ let writes = (specs.write_value ({S}) self.now).0 in elim result [ Ok r ↦ writes × (r ≡ specs.root (specs.build_tree ({S}) self.now false [])) | Err e ↦ (writes → ⊥) ] }}
    {{
{call('root')}    }}
"""


def public_codec(name, root_, threaded):
    """A type's public methods and the proofs of those that only pass a known preset on. `root_` gives the body of a
    root. A type that depends on a preset has each method over a `Preset` too."""
    def bodies(x):
        return {'encode': f'        let n = match self.size_at({x}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
                          f'        let mut out = Vec::with_capacity(n);\n        self.write_at({x}, &mut out);\n        Ok(out)\n',
                'append': f'        match self.size_at({x}) {{ Ok(n) => out.reserve(n), Err(e) => return Err(e) }}\n'
                          f'        self.write_at({x}, out);\n        Ok(())\n',
                'decode': f'        {name}::read_at(bytes, {x})\n', 'root': root_(x)}.get
    schema = f'{SM}{F}_{name}'
    varies = preset(('struct', name))
    pre = known_varies(name)
    if not WITH:
        text = codec_methods(name, f'{schema} {"minimal" if pre else "false"}', 'minimal: bool' if pre else '', bodies('minimal' if pre else 'false'))
        if streams(name):
            text += stream_methods(name, f'{schema} {"minimal" if pre else "false"}', 'minimal: bool' if pre else '', 'minimal' if pre else 'false')
        return text + (threaded_root(name, f'{schema} minimal', 'minimal', 'minimal: bool') if threaded else ''), ''
    if not varies:
        return codec_methods(name, f'{schema} false', '', bodies('Known(false)')) + (stream_methods(name, f'{schema} false', '', 'Known(false)') if streams(name) else ''), ''
    k = 'Known(minimal)' if pre else 'Known(false)'
    # Each method's body is once, over any `Sizes`: `minimal` takes it at `Known`, and `_with` at a `Preset`.
    calls = lambda x: {'encode': f'        self.encode_at({x})\n', 'append': f'        self.append_at({x}, out)\n',
                       'decode': f'        {name}::read_at(bytes, {x})\n', 'root': f'        self.hash_at({x})\n'}.get
    text = codec_methods(name, f'{schema} {"minimal" if pre else "false"}', 'minimal: bool' if pre else '', calls(k))
    if streams(name):
        text += stream_methods(name, f'{schema} {"minimal" if pre else "false"}', 'minimal: bool' if pre else '', k)
    methods = [('ssz_encode', 'encode_at', 'encode'), ('ssz_append', 'append_at', 'append'), ('ssz_decode', 'read_at', 'decode'), ('hash_tree_root', 'hash_at', 'root')]
    if streams(name):
        methods += [('ssz_write_to', 'sink_at', 'sink'), ('ssz_read_from', 'source_at', 'source')]
    if threaded:
        text += threaded_root(name, f'{schema} minimal', 'minimal', 'minimal: bool', f'        self.threads_at({k}, threads)\n')
        methods.append(('hash_tree_root_threads', 'threads_at', 'root'))
    text += '\n' + codec_methods(name, schema_at(name, True, 'preset.now'), 'preset: &Preset', calls('preset'), '_with')
    if streams(name):
        text += stream_methods(name, schema_at(name, True, 'preset.now'), 'preset: &Preset', 'preset', '_with')
    if threaded:
        text += threaded_root(name, schema_at(name, True, 'preset.now'), 'preset', 'preset: &Preset', '        self.threads_at(preset, threads)\n', '_with')
    inner = codec_methods(name, schema_at(name, True), 'preset: P', bodies('preset'))
    inner = inner[:inner.index('    /// The value whose SSZ bytes')] + inner[inner.index('    /// The hash tree root of'):]
    if threaded:
        inner += threaded_root(name, schema_at(name, True), 'preset', 'preset: P').replace('self.hash_tree_root(', 'self.hash_at(')
    for old, new in (('ssz_encode', 'encode_at'), ('ssz_append', 'append_at'), ('hash_tree_root_threads', 'threads_at'), ('hash_tree_root', 'hash_at')):
        inner = inner.replace(f'pub fn {old}(', f'pub(crate) fn {new}<P: Sizes>(')
    text += '\n' + re.sub(r'^ *///.*\n', '', inner, flags=re.M)
    m = 'known.args.minimal' if pre else 'false'
    return text, '\n'.join(passed(f'structs-{F}-impl-{name}', name, c, callee, says, m) for c, callee, says in methods)


def known_varies(name):
    """Whether a type differs between the minimal preset and mainnet: its methods then take `minimal`."""
    global WITH
    kept, WITH = WITH, False
    out = preset(('struct', name))
    WITH = kept
    return out


def variable_impl(name):
    """A type as an item of variable size: over a `Preset` it is `VariableIn<Preset>`, and `Variable` passes the known
    presets on."""
    if not WITH:
        return trait_impl('Variable', name, 'minimal: bool', 'minimal', f'λ m. {SM}{F}_{name} m', '    fn facts(minimal: bool) {}\n', None)
    pre = preset(('struct', name))
    at = f'λ m. Presets.{F}_{name}_with (P-Sizes.numbers m)' if pre else f'λ m. {SM}{F}_{name} false'
    return (trait_impl('super::VariableIn<P>', name, 'preset: P', 'preset', at, '    fn facts(preset: P) { preset.good(); }\n', None) + '\n' +
            trait_impl('Variable', name, 'minimal: bool', 'Known(minimal)', f'λ m. {SM}{F}_{name} m',
                       '    fn facts(minimal: bool) { Known(minimal).good(); }\n', None))


def checked_impl(name, w, size, hints=None):
    """A type as an item of one width whose values may not write."""
    if not WITH:
        return trait_impl('Checked', name, 'minimal: bool', 'minimal', f'λ m. {SM}{F}_{name} m',
                          f'    fn width(minimal: bool) -> usize {{\n        pick(minimal, {w[0]}, {w[1]})\n    }}\n', size, f'λ m. cond m {w[0]} {w[1]}')
    pre = preset(('struct', name))
    at = f'λ m. Presets.{F}_{name}_with (P-Sizes.numbers m)' if pre else f'λ m. {SM}{F}_{name} false'
    a, b = known_width(name)
    return (trait_impl('super::CheckedIn<P>', name, 'preset: P', 'preset', at,
                       f'    fn width(preset: P) -> usize {{\n        preset.good();\n        {num_rt(w, hints)}\n    }}\n',
                       '        preset.good();\n' + size, f'λ m. {num_sp(w, "(P-Sizes.numbers m)")}') + '\n' +
            trait_impl('Checked', name, 'minimal: bool', 'Known(minimal)', f'λ m. {SM}{F}_{name} m',
                       f'    fn width(minimal: bool) -> usize {{\n        Known(minimal).good();\n        pick(minimal, {a}, {b})\n    }}\n',
                       f'        <{name} as super::CheckedIn<Known>>::size(self, Known(minimal))', f'λ m. cond m {a} {b}'))


def known_width(name):
    """A type's width in the minimal preset and in mainnet."""
    global WITH
    kept, WITH = WITH, False
    out = width(('struct', name))
    WITH = kept
    return out


# What each method's contract says of a schema `s`, in proofs/Contracts.antt's words, by the callee that proves it.
CONTRACTS = {
    'encode': 'Encodes s known.args.self.now', 'append': 'Appends s known.args.self.now known.args.out.old known.args.out.new',
    'decode': 'Decodes s known.args.bytes.now', 'root': 'Roots s known.args.self.now', 'size_at': 'Sizes s known.args.self.now',
    'read_at': 'Decodes s known.args.bytes.now', 'root_at': 'RootsTo s known.args.self.now',
    'hash_tree_root': 'Roots s known.args.self.now',
    'sink': 'Appends s known.args.self.now (generics.S-Sink.seen known.args.sink.old) (generics.S-Sink.seen known.args.sink.new)',
    'source': 'Pulls s known.args.len (generics.S-Source.rest known.args.source.old) (generics.S-Source.rest known.args.source.new)',
}


def same_schema(name, minimal):
    """The proof that a type's schema at the known preset, as a method got it, is the schema with `minimal`."""
    return f'({F}_{name}_is {minimal})'


def passed(q, name, method, callee, contract, minimal='known.args.minimal'):
    """The proof that a method with `minimal` gets its contract from `callee` at the known preset."""
    e = f'known.{callee}.ensures.value'
    if callee == 'write_at':
        says = 'P.Written s known.args.self.now known.args.out.old known.args.out.new'
    elif callee == 'plan_at':
        says = 'P.Planned s known.args.self.now known.args.plan.old known.args.plan.new known.plan_at.result'
    else:
        says = f'P.{CONTRACTS[contract]} known.{callee}.result'
    gen = ' generics' if contract in ('sink', 'source') else ''
    return (f'pub {q}-{method}-returns {{𝓁}} : needs.{q}-{method}-returns-goal {{𝓁}}\n{q}-{method}-returns{gen} known =\n'
            f'    subst (λ s. {says}) {same_schema(name, minimal)} {e}\n')


def passed_on(q, name, size, methods=('size', 'write', 'read', 'root', 'plan')):
    """The proofs of a trait's methods with `minimal` for a type whose own methods are over a `Preset`."""
    if with_preset(name):
        out = [passed(q, name, m, c, c) for m, c in (('size', size), ('write', 'write_at'), ('read', 'read_at'), ('root', 'root_at'), ('plan', 'plan_at')) if c and m in methods]
        for m, c, needs in (('write', 'write_at', 'known.requires'), ('plan', 'plan_at', 'known.requires.1')):
            if m not in methods:
                continue
            g = f'{q}-{m}-{c}-requires'
            proof = f'subst (λ s. P.Writes s known.args.self.now) (sym {same_schema(name, "known.args.minimal")}) {needs}'
            if m == 'plan':
                proof = f'(known.requires.0, {proof})'
            out.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n    {proof}\n')
        return out
    return []


def with_preset(name):
    """Whether a type's schema is over a `Preset`."""
    global WITH
    kept, WITH = WITH, True
    out = preset(('struct', name))
    WITH = kept
    return out


def variable_proof(name):
    if not WITH:
        return ''
    out = []
    valid = f'{F}_{name}_with_valid'
    q = f'structs-{F}-impl-super-VariableIn-P-for-{name}-facts-returns'
    out.append(f'pub {q} {{𝓁}} : needs.{q}-goal {{𝓁}}\n{q} known =\n    (grind, {valid} (generics.P-Sizes.numbers known.args.preset) known.good.ensures.value, grind, grind)\n')
    q = f'structs-{F}-impl-Variable-for-{name}'
    if preset(('struct', name)):
        out.append(f'pub {q}-facts-returns {{𝓁}} : needs.{q}-facts-returns-goal {{𝓁}}\n{q}-facts-returns known =\n'
                   f'    let g = known.good.ensures.value in\n'
                   f'    (grind, subst Valid ({F}_{name}_is known.args.minimal) ({valid} (Presets.known known.args.minimal) g), grind, grind)\n')
    return '\n'.join(out + passed_on(q, name, 'size_at'))


def variable_lemma(name, vtt):
    """That the schema of an item of variable size is valid at every preset."""
    pre = preset(('struct', name))
    return (f'pub {F}_{name}_with_valid : (m : Numbers) (g : Good m) → Valid ({F}_{name}{"_with m" if pre else " false"})\n'
            f'{F}_{name}_with_valid m g = grind ({vtt})\n')


def checked_lemma(name, w):
    """The width of an item of one width in the known presets, over a `Preset` and as `Checked` has it."""
    a, b = known_width(name)
    return (f'abbrev pub {F}_{name}_width_with : Numbers → ℕ\n{F}_{name}_width_with m = {num_sp(w, "m")}\n\n'
            f'pub {F}_{name}_width : (m : Bool) → {F}_{name}_width_with (known m) ≡ cond m {a} {b}\nunfolding ptc_window proposer_lookahead subcommittee_size pending_payments\n'
            f'{F}_{name}_width false = refl\n{F}_{name}_width true = refl\n\n'
            f'pub {F}_{name}_width_good : (m : Numbers) (g : Good m) → (0 < {F}_{name}_width_with m) × ({F}_{name}_width_with m < 2 ^ 32)\n'
            f'{F}_{name}_width_good m g = (grind ({promised([("struct", name)])}), grind ({promised([("struct", name)])}))\n')


def checked_goal(name):
    return f'structs-{F}-impl-{"super-CheckedIn-P" if WITH else "Checked"}-for-{name}'


def checked_proof(name, w, L, MG, size, hints=None):
    """The proofs of `Checked`, given those of its `size`."""
    if not WITH:
        q = f'structs-{F}-impl-Checked-for-{name}'
        return (f'pub {q}-width-returns {{𝓁}} : needs.{q}-width-returns-goal {{𝓁}}\n{q}-width-returns known =\n'
                f'    let m = known.args.minimal in let f = {L}_fixed m in let e = known.pick.ensures.value in\n'
                '    (e, grind (e), grind (e), grind (f.0, e), f.1, f.2)\n\n'
                + size)
    q = f'structs-{F}-impl-super-CheckedIn-P-for-{name}'
    of = picks_in(num_rt(w, hints))
    e = f'known.{of[0]}.ensures.value' if of else 'refl'
    g = promised([('struct', name)])
    out = [f'pub {q}-width-returns {{𝓁}} : needs.{q}-width-returns-goal {{𝓁}}\n{q}-width-returns known =\n'
           f'    @M@ let f = {L}_fixed m g in let e = {e} in\n'
           f'    (e, grind (e, {g}), grind (e, {g}), grind (f.0, e), f.1, f.2)\n',
           size]
    q = f'structs-{F}-impl-Checked-for-{name}'
    pre = preset(('struct', name))
    eq = f'({F}_{name}_width known.args.minimal)'
    out.append(f'pub {q}-width-returns {{𝓁}} : needs.{q}-width-returns-goal {{𝓁}}\n{q}-width-returns known =\n'
               f'    let m = known.args.minimal in let g = known.good.ensures.value in\n'
               f'    let e = known.pick.ensures.value in let w = {F}_{name}_width m in let f = {L}_fixed (Presets.known m) g in\n'
               f'    let r : known.pick.result ≡ {F}_{name}_width_with (Presets.known m) = e ∙ sym w in\n'
               f'    let good = {F}_{name}_width_good (Presets.known m) g in\n'
               f'    subst (λ s. (known.pick.result ≡ cond m {known_width(name)[0]} {known_width(name)[1]}) × (0 < known.pick.result) × (known.pick.result < 2 ^ 32) × (fixed s ≡ some known.pick.result) × Valid s × (basic s ≡ false)) '
               + (f'({F}_{name}_is m)' if pre else 'refl') + ' (e, subst (λ n. 0 < n) (sym r) good.0, subst (λ n. n < 2 ^ 32) (sym r) good.1, f.0 ∙ ap (λ n. some n) (sym r), f.1, f.2)\n')
    out.append(f'pub {q}-size-returns {{𝓁}} : needs.{q}-size-returns-goal {{𝓁}}\n{q}-size-returns known =\n'
               f'    let at = subst (λ n. P.SizesTo n ({F}_{name}{"_with (Presets.known known.args.minimal)" if pre else " false"}) known.args.self.now known.size.result) {eq} known.size.ensures.value in\n'
               + (f'    subst (λ s. P.SizesTo (cond known.args.minimal {known_width(name)[0]} {known_width(name)[1]}) s known.args.self.now known.size.result) {same_schema(name, "known.args.minimal")} at\n' if pre else '    at\n'))
    return '\n'.join(out + passed_on(q, name, None))


def trait_impl(tr, name, param_, x, schema, facts, size, width_=None):
    size = size or f'        self.size_at({x})'
    p = param_.split(':')[0]
    return (f'impl{"<P: Sizes>" if "<P>" in tr else ""} {tr} for {name} {{\n    ghost schema = {{ {schema} }};\n    ghost value = {{ λ it. it }};\n' +
            (f'    ghost width = {{ {width_} }};\n' if width_ else '') +
            f'\n    #[total]\n{facts}\n'
            f'    #[total]\n    fn size(&self, {param_}) -> Result<usize, Error> {{\n{size}\n    }}\n\n'
            f'    #[total]\n    fn write(&self, {param_}, out: &mut Vec<u8>) {{\n        self.write_at({x}, out);\n    }}\n\n'
            f'    #[total]\n    fn read(bytes: &[u8], {param_}) -> Result<{name}, Error> {{\n        {name}::read_at(bytes, {x})\n    }}\n\n'
            f'    #[total]\n    fn root(&self, {param_}) -> Result<Root, Error> {{\n        self.root_at({x})\n    }}\n\n'
            f'    #[total]\n    fn plan(&self, {param_}, plan: &mut Plan) -> Ref {{\n        self.plan_at({x}, plan)\n    }}\n\n'
            f'    #[total]\n    fn native(&self) {{\n        self.native_at();\n    }}\n}}\n')


def checked_type(name, variable_item, fixed_item=False):
    fields = SCHEMAS[name][1]
    names = FIELDS[name]
    assert len(fields) == len(names), name
    n = len(fields)
    pre = any(preset(f) for f in fields)
    ws = [width(f) for f in fields]
    ptrs = [i for i in range(n) if ws[i] is None]
    if WITH:
        head = sum((Width(4) if w is None else w for w in ws), Width())
    else:
        head = (sum(4 if w is None else w[0] for w in ws), sum(4 if w is None else w[1] for w in ws))
    # Whether the fixed part is a number in the code, and the method names of the widths that aren't.
    steady = 'preset.' not in num_rt(head, f'{F}_{snake(name)}_head') and 'pick(' not in num_rt(head)
    hints = [f'{snake(s[1])}_width' if s[0] == 'struct' else f'{f}_width' for f, s in zip(names, fields)]
    # A progressive container's struct: the codec of the container inside it, which exotic_type wraps.
    direct = SCHEMAS[name][0] == 'pcontainer'
    S = schema_at(name + ('Fields' if direct else ''), pre)
    P, X, KP = param(), arg(), at_known()
    rt, sp, pf = [], [], []

    # ---- the type
    if CACHED:
        rt.append(f'/// A {F.capitalize()} state that keeps its hashes. A clone shares all that the state holds in trees.\npub struct {name} {{')
    else:
        rt.append(f'#[derive(Clone, Debug, PartialEq)]\npub struct {name} {{')
    for f, s in zip(names, fields):
        rt.append(f'    pub {f}: {rtype(s)},')
    rt.append('}\n')
    lam = ' '.join(an(f) for f in names)
    models = ', '.join(cmodel(s, an(f)) for f, s in zip(names, fields))
    rt.append(f'impl core::marker::Model for {name} {{\n    ghost Value = {{ specs.Value }};\n'
              f'    ghost {name} = {{ λ {lam}. specs.sequence (specs.values [ {models} ]) }};\n}}\n')
    if CACHED:
        rt.append(f'impl Clone for {name} {{\n    ghost is_clone = {{ λ old copy. copy ≡ old }};\n\n    #[total]\n    fn clone(&self) -> {name} {{\n        {name} {{')
        for f, s in zip(names, fields):
            copy = '' if kind(s) == 'fixed' else '.copy()' if kind(s) == 'bitvector' else '.clone()'
            rt.append(f'            {f}: self.{f}{copy},')
        rt.append('        }\n    }\n}\n')
    rt.append(f'impl {name} {{')

    # size
    zn = Names()
    zfacts = {}    # field index: what its size gives
    zorder = []    # the matches, in order
    rt.append(f'    #[total]\n    pub(crate) fn size_at{over()}(&self, {P}) -> Result<usize, Error>\n'
              f'        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{')
    if WITH:
        rt.append('        preset.good();')
    for i, (f, s) in enumerate(zip(names, fields)):
        c = size_call(s, f, None)
        if c is None:
            rt.append(f'        self.{f}.valid();')
            zfacts[i] = ('valid', zn.call('valid'))
            continue
        picks = [zn.call(x) for x in picks_in(c[0])]
        derefs = [zn.call('deref')] if c[2] else []
        cn = zn.call(c[1])
        okn, errn = zn.ok(c[1])
        zorder.append(('size', i, zn.matches))
        rt.append(f'        let n{i} = match {c[0]} {{ Ok(n) => n, Err(e) => return Err(e) }};')
        chk = None
        if ws[i] is not None:
            wr_ = num_rt(ws[i], hints[i])
            if picks_in(wr_):
                callee = picks_in(wr_)[0]
                pk = zn.call(callee)
                chk = (f'if-n{i}-{callee}', pk)
            else:
                chk = (f'if-n{i}-ne{wr_}', None)
            rt.append(f'        if n{i} != {wr_} {{ return Err(Error::Length); }}')
        zfacts[i] = ('size', cn, okn, picks + derefs, chk, errn)
    prev = num_rt(head)
    hpick = None
    adds = []
    for j, i in enumerate(ptrs):
        if j == 0 and picks_in(prev):
            hpick = zn.call(picks_in(prev)[0])
        an_ = zn.call('add')
        aok, aerr = zn.ok('add')
        adds.append((an_, aok))
        zorder.append(('add', j, zn.matches, an_, aerr, i))
        rt.append(f'        let t{j} = match crate::add({prev}, n{i}) {{ Ok(t) => t, Err(e) => return Err(e) }};')
        prev = f't{j}'
    if not ptrs and picks_in(prev):
        hpick = zn.call(picks_in(prev)[0])
    rt.append(f'        Ok({prev})\n    }}\n')

    # write: `write_at` into a buffer, and `stream_at` through one to a sink
    def write_code(stream):
        wn = Names()
        if stream:
            both = lambda t: f'S-Sink.seen sink.{t} ++ out.{t}'
            rt.append(f'    /// `write_at`, with the buffer handed to the sink whenever it is full.\n'
                      f'    #[total]\n    pub(crate) fn stream_at{over_with("S: Sink")}(&self, {P}, out: &mut Vec<u8>, sink: &mut S)\n'
                      f'        requires {{ (specs.write_value ({S}) self.now).0 }}\n'
                      f'        ensures {{ {both("new")} ≡ ({both("old")}) ++ (specs.write_value ({S}) self.now).1 }}\n    {{')
        else:
            rt.append(f'    #[total]\n    pub(crate) fn write_at{over()}(&self, {P}, out: &mut Vec<u8>)\n'
                      f'        requires {{ (specs.write_value ({S}) self.now).0 }}\n'
                      f'        ensures {{ out.new ≡ out.old ++ (specs.write_value ({S}) self.now).1 }}\n    {{')
        wfacts = []    # (kind, known name, field index)
        offs = []      # per pointer j: the known facts that give its offset
        run = []       # offsets that stand next to each other, to append at once
        held_ = ['known.args.out.old']   # what the buffer holds
        steps_ = []    # stream_at: each write of the header, the fields it writes, and what the buffer holds after it

        def flush():
            if run:
                rt.append(f'        crate::append_offsets(out, &[{", ".join(f"crate::encode_uint32({o})" for o in run)}]);')
                wfacts.append(('append', wn.call('append_offsets'), None))
                held_[0] = f'known.{wn.call("borrow-append_offsets")}.new'
                steps_.append((wfacts[-1][1], [], ptrs[len(offs) - len(run):len(offs)], held_[0]))
                run.clear()
        if WITH:
            rt.append('        preset.good();')
        for i, (f, s) in enumerate(zip(names, fields)):
            if ws[i] is None:
                j = ptrs.index(i)
                if j == 0:
                    if steady:
                        run.append(num_rt(head))
                        enc = wn.call('encode_uint32')
                        offs.append(('const', enc))
                    else:
                        pk = f'{picks_in(num_rt(head))[0]}-o0'
                        rt.append(f'        let o0 = {num_rt(head)};')
                        run.append('o0 as u32')
                        enc = wn.call('encode_uint32')
                        offs.append(('pick', enc, pk))
                else:
                    q = ptrs[j - 1]
                    c = size_call(fields[q], names[q], None)
                    spk = []
                    for x in picks_in(c[0]):
                        spk.append(wn.call(x))
                        wfacts.append(('pick', spk[-1], q))
                    sc = wn.call(c[1])
                    sd = wn.call('deref') if c[2] else None
                    okn, errn = wn.ok(c[1])
                    mn = wn.call('match-' + c[1])
                    rt.append(f'        let s{j} = match {c[0]} {{ Ok(n) => n, Err(_) => 0 }};')
                    prevo = 'o0' if j == 1 and not steady else (num_rt(head) if j == 1 else f'o{j - 1}')
                    ad = wn.call('add')
                    aokn, aerrn = wn.ok('add')
                    amn = wn.call('match-add')
                    rt.append(f'        let o{j} = match crate::add({prevo}, s{j}) {{ Ok(t) => t, Err(_) => 0 }};')
                    run.append(f'o{j} as u32')
                    enc = wn.call('encode_uint32')
                    offs.append(('add', enc, q, sc, okn, errn, mn, ad, aokn, aerrn, amn, j, sd, spk))
            else:
                flush()
                c = write_call(s, f)
                ex = []
                for x in picks_in(c[0]):
                    ex.append(wn.call(x))
                    wfacts.append(('pick', ex[-1], i))
                if c[2]:
                    ex.append(wn.call('deref'))
                    wfacts.append(('deref', ex[-1], i))
                wfacts.append(('fixed' if c[3] else 'write', wn.call(c[1]), i, ex))
                held_[0] = f'known.{wn.call("borrow-" + c[1])}.new'
                steps_.append((wfacts[-1][1], ex, [i], held_[0]))
                rt.append(f'        {c[0]};')
        flush()
        went = 'known.args.sink.old'
        tail_ = []     # stream_at: each variable part, and what the buffer and the sink hold before and after it
        for i in ptrs:
            c = (stream_call(fields[i], names[i]) if stream else None) or write_call(fields[i], names[i])
            ex = []
            for x in picks_in(c[0]):
                ex.append(wn.call(x))
                wfacts.append(('pick', ex[-1], i))
            if c[2]:
                ex.append(wn.call('deref'))
                wfacts.append(('deref', ex[-1], i))
            wfacts.append(('fixed' if c[3] else 'write', wn.call(c[1]), i, ex))
            rt.append(f'        {c[0]};')
            if stream:
                name_, before = wfacts[-1][1], (held_[0], went)
                call_ = 'borrow-' + c[1]
                if 'sink' in c[0]:
                    went, held_[0] = (f'known.{wn.call(call_)}.new' for _ in range(2))
                    tail_.append((i, name_, ex, before, None, None, (held_[0], went)))
                else:
                    rt.append('        spill(out, sink);')
                    mid = f'known.{wn.call(call_)}.new'
                    went, held_[0] = (f'known.{wn.call("borrow-spill")}.new' for _ in range(2))
                    tail_.append((i, name_, ex, before, mid, wn.call('spill'), (held_[0], went)))
        if stream:
            tail_[-1] = (*tail_[-1][:-1], ('known.args.out.new', 'known.args.sink.new'))
        rt.append('    }\n')
        return wfacts, offs, (steps_, tail_)
    wfacts, offs, _ = write_code(False)
    STREAMED = not CACHED and ptrs
    if STREAMED:
        sfacts_, soffs, tails_ = write_code(True)
        if not direct:
            rt.append(sink_method(S))

    # read
    dn = Names()
    rt.append(f'    #[total]\n    pub(crate) fn read_at{over()}(bytes: &[u8], {P}) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{')
    if WITH:
        rt.append('        preset.good();')
    rt.append('        if bytes.len() > u32::MAX as usize { return Err(Error::Overflow); }')
    # Each part of the header in turn, then the parts at its offsets.
    fronts = []   # per field: the preset numbers that its part of the header takes
    for i, w in enumerate(ws):
        src, nxt = 'bytes' if i == 0 else 'h', '_' if i == n - 1 else 'h'
        wpicks = [dn.call(x) for x in picks_in(num_rt(w))] if w is not None else []
        rt.append(f'        let (o{i}, {nxt}) = crate::front_offset({src});' if w is None else f'        let (x{i}, {nxt}) = crate::front({src}, {num_rt(w)});')
        dn.call('front_offset' if w is None else 'front')
        fronts.append(wpicks)
    hpicks = [dn.call(x) for x in picks_in(num_rt(head, f'{F}_{snake(name)}_head'))]
    rt.append(f'        let [{", ".join(f"x{i}" for i in ptrs)}] = match crate::cuts(bytes, {num_rt(head, f"{F}_{snake(name)}_head")}, [{", ".join(f"o{i}" for i in ptrs)}]) {{ Ok(p) => p, Err(e) => return Err(e) }};')
    dn.call('cuts')
    dn.ok('cuts')
    # Each field's preset number, named once, so that the claim below and the read's contract say the same.
    lims = {}
    for i, (f, s) in enumerate(zip(names, fields)):
        c = read_call(s, f"x{i}")
        m_ = re.search(r'pick\(minimal, (\d+), (\d+)\)|preset\.(\w+)\(\)', c[0])
        if m_:
            n_ = inside(s)[-1]
            lims[i] = (m_.group(0), num_sp(n_, NUMBERS if WITH else 'minimal'), m_[3] or 'pick')
            rt.append(f'        let lim{i} = {m_.group(0)};')
    def rs_(i):
        t = rspec(spec(fields[i], NUMBERS if WITH else 'minimal'))
        # The bound of the field itself is the last in its text.
        return f'lim{i}'.join(t.rsplit(lims[i][1], 1)) if i in lims else t
    rt.append(f'        prove! {{ (specs.read_value ({S}) bytes.now).0 → {" × ".join(f"(specs.read_value ({rs_(i)}) x{i}.now).0" for i in range(n))} }};')
    dfacts = {}
    for i, (f, s) in enumerate(zip(names, fields)):
        c = read_call(s, f"x{i}")
        if i in lims:
            c = (c[0].replace(lims[i][0], f'lim{i}'),) + tuple(c[1:])
        picks = [f'{lims[i][2]}-lim{i}'] if i in lims else []
        cn = dn.call(c[1])
        okn, errn = dn.ok(c[1])
        dfacts[i] = (cn, okn, picks, errn, dn.matches)
        rt.append(f'        let {f} = match {c[0]} {{ Ok(v) => v, Err(e) => return Err(e) }};')
    vmods = ', '.join(cmodel(s, an(f)) for f, s in zip(names, fields))
    rt.append(f'        prove! {{ let r = specs.read_value ({S}) bytes.now in r.0 × (specs.sequence (specs.values [ {vmods} ]) ≡ r.1) }};')
    rt.append(f'        Ok({name} {{ {", ".join(names)} }})\n    }}\n')

    # pull_at: `read_at`, with the bytes from a source, one part after another
    if STREAMED:
        ln = Names()
        wf = [i for i in range(n) if ws[i] is not None]
        PE = pull_promise(S)
        if not direct:
            rt.append(source_method(name, S))
        rt.append(f'''    #[total]
    pub(crate) fn pull_at{over_with("S: Source")}(source: &mut S, len: usize, {P}, buf: &mut Vec<u8>) -> Result<{name}, Error>
{PE}
        if len > HOLD {{ return {name}::pull_parts_{'fields' if direct else 'at'}(source, len, {X}, buf); }}
        match piece(source, len, buf) {{ Ok(_) => {{}} Err(e) => return Err(e) }}
        {name}::read_{'fields' if direct else 'at'}(buf, {X})
    }}

    // The fixed part, then each variable part in turn.
    #[total]
    fn pull_parts_at{over_with("S: Source")}(source: &mut S, len: usize, {P}, buf: &mut Vec<u8>) -> Result<{name}, Error>
{PE}''')
        if WITH:
            rt.append('        preset.good();')
        rt.append('        if len > u32::MAX as usize { return Err(Error::Overflow); }')
        ht = num_rt(head, f'{F}_{snake(name)}_head')
        lpick = None
        if picks_in(ht):
            lpick = f'{picks_in(ht)[0]}-head'
            rt.append(f'        let head = {ht};')
            ht = 'head'
        rt.append(f'        if len < {ht} {{ return Err(Error::Length); }}')
        rt.append(f'        match piece(source, {ht}, buf) {{ Ok(_) => {{}} Err(e) => return Err(e) }}')
        ln.ok('piece')
        lfronts = []
        for i, w in enumerate(ws):
            src, nxt = 'buf' if i == 0 else 'h', '_' if i == n - 1 else 'h'
            lfronts.append([ln.call(x) for x in picks_in(num_rt(w))] if w is not None else [])
            rt.append(f'        let (o{i}, {nxt}) = crate::front_offset({src});' if w is None else f'        let (x{i}, {nxt}) = crate::front({src}, {num_rt(w)});')
        rt.append(f'        let [{", ".join(f"g{i}" for i in ptrs)}] = match gaps(len, {ht}, [{", ".join(f"o{i}" for i in ptrs)}]) {{ Ok(p) => p, Err(e) => return Err(e) }};')
        ln.ok('gaps')
        ln.call('deref')
        ln.call('piece')
        ln.call('borrow-piece')
        ln.call('borrow-piece')
        lreads = {}   # field: what its read is called, and for a part taken whole what that is called
        rt.extend(f'        let lim{i} = {lims[i][0]};' for i in wf + ptrs if i in lims)
        # Where each part at an offset starts, in the source behind the header.
        behind = ['(S-Source.rest source.old)']
        for i in ptrs[:-1]:
            behind.append(f'(drop g{i} {behind[-1]})')
        part_of = {i: f'(take g{i} {behind[j]})' for j, i in enumerate(ptrs)}
        fits_claim = ' × '.join(f'(g{i} ≤ length {behind[j]})' for j, i in enumerate(ptrs))
        rt.append(f'        prove! {{ (drop g{ptrs[-1]} {behind[-1]} ≡ drop len (S-Source.rest args.source.old)) × (len ≤ length (S-Source.rest args.source.old) → (specs.read_value ({S}) (take len (S-Source.rest args.source.old))).0 → {fits_claim} × '
                  + ' × '.join(f"(specs.read_value ({rs_(i)}) {part_of.get(i, f'x{i}.now')}).0" for i in range(n)) + ') };')
        for i in wf + ptrs:
            f, s = names[i], fields[i]
            lim = f'lim{i}' if i in lims else ''
            picks = [f'{lims[i][2]}-lim{i}'] if i in lims else []
            c = pull_call(s, f'g{i}', lim or (num_rt(inside(s)[2]) if inside(s)[0] == 'list_of' else '')) if ws[i] is None else None
            whole = None
            if c is None:
                if ws[i] is None:
                    pn_ = ln.call('piece')
                    whole = (pn_, ln.call('borrow-piece'), ln.call('borrow-piece'), *ln.ok('piece'), ln.matches, ln.call('deref'))
                    rt.append(f'        match piece(source, g{i}, buf) {{ Ok(_) => {{}} Err(e) => return Err(e) }}')
                c = read_call(s, f'x{i}' if ws[i] is not None else 'buf')
                if i in lims:
                    c = (c[0].replace(lims[i][0], f'lim{i}'), *c[1:])
                bor = None
            else:
                bor = [f'known.{ln.call("borrow-" + c[1])}.new' for _ in range(2)]
            cn = ln.call(c[1])
            lreads[i] = (cn, *ln.ok(c[1]), picks, ln.matches, whole, bor)
            rt.append(f'        let {f} = match {c[0]} {{ Ok(v) => v, Err(e) => return Err(e) }};')
        rt.append(f'        prove! {{ (len ≤ length (S-Source.rest args.source.old)) × (let r = specs.read_value ({S}) (take len (S-Source.rest args.source.old)) in r.0 × (specs.sequence (specs.values [ {vmods} ]) ≡ r.1)) }};')
        rt.append(f'        Ok({name} {{ {", ".join(names)} }})\n    }}\n')

    # root: only what a list, a vector or a union holds needs one; the public root starts its own plan
    if (variable_item or fixed_item or SM not in ('specs.', 'Forks.')) and not direct and not CACHED:
        rt.append(f'    #[total]\n    pub(crate) fn root_at{over()}(&self, {P}) -> Result<Root, Error>\n'
                  f'        ensures {{ elim result [ Ok r ↦ r ≡ specs.root (specs.build_tree ({S}) self.now false []) | Err e ↦ ((specs.write_value ({S}) self.now).0 → ⊥) ] }}\n    {{\n'
                  f'        let n = match self.size_at({X}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
                  f'        let mut plan = start(n);\n        let r = self.plan_at({X}, &mut plan);\n'
                  '        Ok(finish(plan, r, crate::lanes::WIDE))\n    }\n')

    # plan: the fields' nodes in a plan of hashes, reduced to the container's node, or put along a progressive one's spine
    SP = schema_at(name, pre)
    for fn_, call_ in plans(name):
        on = fn_ == 'plan_on'
        about = '/// `plan_at`, with the longest lists hashed on the pool\'s threads.\n    #[partial]\n    #[never_panics]' if on else '/// The value as a node in a plan of hashes, when it writes.\n    #[total]'
        rt.append(f'    {about}\n    pub(crate) fn {fn_}{over()}(&self, {P}, {"pool: &Pool, " if on else ""}plan: &mut Plan) -> Ref\n'
                  f'        requires {{ specs.Sound plan.old × (specs.write_value ({SP}) self.now).0 }}\n'
                  f'        ensures {{ specs.Builds plan.old plan.new result (specs.root (specs.build_tree ({SP}) self.now false [])) }}\n    {{')
        pn = Names()
        pfacts = []
        if WITH:
            rt.append('        preset.good();')
        for i, (f, s_) in enumerate(zip(names, fields)):
            c = call_(s_, f)
            code_ = c[0]
            picks = [pn.call(x) for x in picks_in(code_)]
            derefs = [] if CACHED or code_.startswith('self.') else [pn.call('deref')]
            cn = pn.call(c[1] + f'-r{i}')
            pfacts.append((cn, picks, derefs, c[1]))
            rt.append(f'        let r{i} = {code_};')
        refs_ = ', '.join(f'r{i}' for i in range(n))
        if direct:
            word = [sum(1 << b for b in range(8) if 8 * i + b < n) for i in range(32)]
            rt.append(f'        let node = plan.spine(&[{refs_}], 0);\n        // The active fields: all of them.\n'
                      f'        let word = plan.leaf({word});\n        plan.join(node, word)\n    }}\n')
        else:
            rt.append(f'        plan.reduce(&[{refs_}], {n})\n    }}\n')

    if CACHED:
        rt.append(cached_public(name, names, fields, SP, direct))
    # nativeness: cached states drop it
    native_start = len(rt)
    # nativeness: the value reads back as itself
    rt.append(f'    /// Nothing at run time: the value reads back as itself.\n    #[total]\n    pub(crate) fn native_at(&self)\n'
              f'        ensures {{ specs.NativeValue self.now }}\n    {{')
    for f, s_ in zip(names, fields):
        k = kind(inside(s_))
        if k == 'fixed':
            rt.append(f'        self.{f}.valid();')
        elif k in ('list_basic', 'list_fixed', 'vector_basic', 'vector_fixed'):
            rt.append(f'        native_items(&self.{f});')
        elif k in ('list_var', 'txs', 'ptxs'):
            rt.append(f'        native_var_items(&self.{f});')
        elif k in ('list_checked', 'vector_checked'):
            rt.append(f'        native_checked_items(&self.{f});')
        elif k in ('bitlist', 'bitvector'):
            rt.append(f'        self.{f}.native();')
        elif k == 'checked':
            rt.append(f'        self.{f}.native_at();')
    rt.append('    }\n')
    if direct:
        rt.append('}\n')
        variable_item = fixed_item = False
    codec_end = len(rt)

    # the public codec
    root_ = lambda x: (f'        let n = match self.size_at({x}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
                       f'        let mut plan = start(n);\n'
                       f'        let r = self.plan_at({x}, &mut plan);\n'
                       f'        Ok(finish(plan, r, crate::lanes::WIDE))\n')
    r_, p_ = public_codec(name, root_, len(plans(name)) > 1)
    rt.append(r_ + '}\n')
    if direct:
        del rt[codec_end:]
    if variable_item:
        rt.append(variable_impl(name))

    if CACHED:
        del rt[native_start:]

    if fixed_item:
        rt.append(checked_impl(name, head, f"""        let _ = &self.{names[0]};
        match self.size_at({X}) {{
            Ok(n) => return Ok(n),
            Err(e) => return Err(e),
        }}""", hints=f'{F}_{snake(name)}_head'))

    # ---- specs
    def body(m):
        sch = [spec(s, m) for s in fields]
        W = [None if w is None else num_sp(w, m) for w in ws]
        H = num_sp(head, m)
        return sch, W, H

    sch, W, H = body('m')
    vs = '[ ' + ', '.join(f'v{i}' for i in range(n)) + ' ]'
    vars_ = ' '.join(f'v{i}' for i in range(n))
    wr = lambda i, sch=sch: f'(write_value ({sch[i]}) v{i})'
    total = plus([H] + [f'length {wr(i)}.1' for i in ptrs])
    hyps = []
    for i in range(n):
        hyps.append(f'{wr(i)}.0 →')
        if W[i] is not None:
            hyps.append(f'length {wr(i)}.1 ≡ {W[i]} →')
    items = []
    for i in range(n):
        if W[i] is None:
            j = ptrs.index(i)
            items.append(f'little_endian 4 ({plus([H] + [f"length {wr(q)}.1" for q in ptrs[:j]])})')
        else:
            items.append(f'{wr(i)}.1')
    items += [f'{wr(i)}.1' for i in ptrs]
    wire = right_concat(items)
    L = f'{F}_{name}{"Fields" if direct else ""}'
    if WITH:
        # The schema's text, the lemmas' names, and the parameters that stand for the preset and for its promise.
        T, L = (f'{L}_with m' if pre else f'{L} false'), f'{L}_with'
        g_ = promised([('container', fields)])
        M, MG = '(m : Numbers) (g : Good m)', 'm g'
    else:
        T, g_, M, MG = f'{L} m', 'tt', '(m : Bool)', 'm'
    clauses = [MG] if WITH else ['false', 'true'] if pre else ['m']

    def clause(lemma, args, text):
        out = []
        for c in clauses:
            t = text if c in ('m', 'm g') else re.sub(r'\bm\b', c, text)
            out.append(f'{lemma} {c} {args} =\n{t}')
        return '\n'.join(out)

    ss_txt = '[ ' + ', '.join(sch) + ' ]'
    # The validity of a union or a progressive type is no computation for `grind only`: its lemma says it.
    vtt = ', '.join([g_] + [f'{F}_{e}_with_valid m g' if WITH else f'{F}_{e}_valid m' for e in reachable_exotic(fields)])
    # What `grind` may use of a preset, where numbers alone don't settle a goal.
    gvs = f' (grind ({vtt}))' if WITH else ' grind'
    oks = [f'o{i}' for i in range(n)]
    # Over a preset, a nested container's width is the sum of its fields' only by arithmetic.
    summed = [WITH and ws[i] is not None and bool(ws[i].terms) and 'struct' in (fields[i][0], fields[i][1][0]) for i in range(n)]
    fits = [f'grind (small)' if W[i] is None else f'(grind only (l{i}))' if summed[i] else f'l{i}' for i in range(n)]
    lens = [f'l{i}' for i in range(n) if W[i] is not None]
    hargs = ' '.join(f'o{i}' + (f' l{i}' if W[i] is not None else '') for i in range(n))
    sp.append(f'-- {name}\n')
    sp.append(f'pub {L}_write : {M} ({vars_} : Value) →\n    {" ".join(hyps)}\n    {total} < 2 ^ 32 →\n'
              f'    let w = write_value ({T}) (sequence (values {vs})) in w.0 × (w.1 ≡ {wire}) × (length w.1 ≡ {total})\n' +
              clause(f'{L}_write', f'{vars_} {hargs} small',
                     f'    let ss = {ss_txt} in let vs = {vs} in\n'
                     f'    let wire = write_struct_wire ss vs in\n'
                     f'    let ok = write_struct_ok ss vs{gvs} refl{gvs} {nest(oks)} {nest(fits)}\n'
                     f'        (grind (small, {", ".join(lens + ["length-append", "encoded_length"])})) in\n'
                     f'    (ok, wire ∙ grind (append-nil, append_assoc), grind (wire, {", ".join(["length-append", "encoded_length"] + lens)}))') + '\n')
    concl = []
    for i in range(n):
        concl.append(f'{wr(i)}.0')
        if W[i] is not None:
            concl.append(f'(length {wr(i)}.1 ≡ {W[i]})')
    concl.append(f'({total} < 2 ^ 32)')
    projs = []
    for i in range(n):
        projs.append('p.0' + '.1' * i + '.0')
        if W[i] is not None:
            at = 'p.1' + '.1' * i + '.0'
            projs.append(f'grind only ({at})' if summed[i] else at)
    projs.append('grind (p.2, p.1, length-append, encoded_length)')
    sp.append(f'pub {L}_unwrite : {M} ({vars_} : Value) →\n    (write_value ({T}) (sequence (values {vs}))).0 →\n    {" × ".join(concl)}\n' +
              clause(f'{L}_unwrite', f'{vars_} ok',
                     f'    let ss = {ss_txt} in let vs = {vs} in\n    let p = write_struct_parts ss vs ok in\n    ({", ".join(projs)})') + '\n')
    wd = '[ ' + ', '.join('none' if w is None else f'some {w}' for w in W) + ' ]'
    xs = ' '.join(f'x{i}' for i in range(n))
    xl = '[ ' + ', '.join(f'x{i}' for i in range(n)) + ' ]'
    rd = lambda i: f'(read_value ({sch[i]}) x{i})'
    rhyps = ' '.join(f'{rd(i)}.0 → v{i} ≡ {rd(i)}.1 →' for i in range(n))
    sp.append(f'pub {L}_read : {M} (b {xs} : List ℕ) ({vars_} : Value) →\n'
              f'    parse_fields (widths {wd}) b ≡ {xl} → AcceptFields (widths {wd}) b → length b < 2 ^ 32 →\n'
              f'    {rhyps}\n    let r = read_value ({T}) b in r.0 × (sequence (values {vs}) ≡ r.1)\n' +
              clause(f'{L}_read', f'b {xs} {vars_} parts accept small {" ".join(f"o{i} y{i}" for i in range(n))}',
                     f'    let ss = {ss_txt} in\n    let at = read_struct_at ss b {xl} (grind only (parts)) in\n'
                     f'    let eq : {vs} ≡ [ {", ".join(f"{rd(i)}.1" for i in range(n))} ] = {cons_eq(n)} in\n'
                     f'    (at.0.1 (small, grind only ({vtt}), grind only (accept), (grind only ({f"accept, {g_}" if WITH else "accept"}), grind only ({vtt}), grind only (accept), {nest(oks)})),\n'
                     f'     sym (at.1 ∙ sym (ap (λ l. sequence (values l)) eq)))') + '\n')
    sp.append(f'pub {L}_reject : {M} (b : List ℕ) → (read_value ({T}) b).0 → AcceptFields (widths {wd}) b\n' +
              clause(f'{L}_reject', 'b ok', f'    let ss = {ss_txt} in grind ((read_struct_ok ss b).0 ok)') + '\n')
    fconcl = ' × '.join(f'{rd(i)}.0' for i in range(n))
    sp.append(f'pub {L}_fields : {M} (b {xs} : List ℕ) → parse_fields (widths {wd}) b ≡ {xl} → (read_value ({T}) b).0 →\n    {fconcl}\n' +
              clause(f'{L}_fields', f'b {xs} parts ok',
                     f'    let ss = {ss_txt} in\n    let at = read_struct_at ss b {xl} (grind (parts)) in\n'
                     f'    let f = (at.0.0 ok).3.3 in ({", ".join("f" + ".1" * i + ".0" for i in range(n))})') + '\n')
    inl = [i for i in range(n) if W[i] is not None]
    iconcl = ' × '.join(f'(length x{i} ≡ {W[i]})' for i in inl) or 'Unit {0}'
    sp.append(f'pub {L}_inline : {M} (b {xs} : List ℕ) → parse_fields (widths {wd}) b ≡ {xl} → AcceptFields (widths {wd}) b → Bytes b →\n    {iconcl}\n' +
              clause(f'{L}_inline', f'b {xs} parts accept bytes',
                     f'    let ws = widths {wd} in let a = accepted_fields ws b bytes accept in\n'
                     f'    let fits = subst (λ xs. Fits ws xs (head_size ws)) parts a.0 in ({", ".join("fits" + ".1" * i + ".0" for i in inl) or "tt"})') + '\n')
    sp.append(f'pub {L}_count : {M} (b : List ℕ) → AcceptFields (widths {wd}) b → Bytes b → length (parse_fields (widths {wd}) b) ≡ {n}\n' +
              clause(f'{L}_count', 'b accept bytes',
                     f'    let ws = widths {wd} in grind (fits_count ws (parse_fields ws b) (head_size ws) (accepted_fields ws b bytes accept).0)') + '\n')
    if variable_item and WITH:
        sp.append(variable_lemma(name, vtt))
    if fixed_item and WITH:
        sp.append(checked_lemma(name, head))
    if fixed_item:
        sp.append(f'pub {L}_fixed : {M} → (fixed ({T}) ≡ some {num_sp(head, "m") if WITH else f"(cond m {head[0]} {head[1]})"}) × Valid ({T}) × (basic ({T}) ≡ false)\n' +
                  clause(f'{L}_fixed', '', f'    (grind, grind ({vtt}), grind)' if WITH else '    (grind, grind, grind)').replace('  =', ' =') + '\n')
    if name in PACKED_ROOT and not direct:
        sp.append(f'pub {L}_native : {M} → NativeSchema ({T}) × Packable ({T})\n' +
                  clause(f'{L}_native', '', '    (grind, grind)').replace('  =', ' =') + '\n')
    # ---- proofs
    fm = lambda i: '(' + cmodel(fields[i], f's.{an(names[i])}').replace('specs.', '') + ')'
    mv = ' '.join(fm(i) for i in range(n))
    wp = lambda i: f'(write_value ({sch[i]}) {fm(i)})'
    p = f'{"cached" if CACHED else "structs"}-{F}-impl-{name}'
    nu = len(concl)
    upos, k = {}, 0
    for i in range(n):
        upos[i] = k
        k += 2 if W[i] is not None else 1
    def write_proofs(fn, wfacts, offs, tails=None):
        gen = ' generics' if fn == 'stream_at' else ''
        lines = [f'pub {p}-{fn}-returns {{𝓁}} : needs.{p}-{fn}-returns-goal {{𝓁}}\n{p}-{fn}-returns{gen} known =',
                 '    let s = known.fields_of-self in @M@',
                 f'    let u = {L}_unwrite {MG} {mv} (rw s.is at known.requires) in',
                 f'    let w = {L}_write {MG} {mv} {" ".join(f"u.{k}" for k in range(nu))} in']
        facts = ['w.1', 'append_assoc']
        hp = None
        for o in offs:
            if o[0] == 'const':
                facts.append(f'known.{o[1]}.ensures.value')
            elif o[0] == 'pick':
                hp = f'known.{o[2]}.ensures.value'
                lines.append(f'    let below0 : known.{o[2]}.result < 2 ^ 32 = grind ({hp}, u.{nu - 1}) in')
                lines.append(f'    let enc0 = rw (mod-eq_of_lt below0, {hp}) at known.{o[1]}.ensures.value in')
                facts.append('enc0')
            else:
                _, enc, q, sc, okn, errn, mn, ad, aokn, aerrn, amn, j, sd, spk = o
                sdf = ''.join(f', known.{x}.ensures.value' for x in ([sd] if sd else []) + spk)
                closed = plus([H] + [f'length {wp(r)}.1' for r in ptrs[:j]])
                prev = 'known.' + offs[j - 1][10] + f'.o{j - 1}' if j > 1 else (f'known.{offs[0][2]}.result' if offs[0][0] == 'pick' else H)
                prevfact = f'off{j - 1}' if j > 1 else (hp if hp else 'refl')
                lines.append(f'    let size{j} : known.{mn}.s{j} ≡ length {wp(q)}.1 = elim known.{mn}.branch [\n'
                             f'        inl way ↦ grind (way.s{j}-is, (rw way.{okn}.is at known.{sc}.ensures.value).1{sdf})\n'
                             f'      | inr way ↦ absurd ((rw way.{errn}.is at known.{sc}.ensures.value) (grind (u.{upos[q]}{sdf}))) ] in')
                lines.append(f'    let off{j} : known.{amn}.o{j} ≡ {closed} = elim known.{amn}.branch [\n'
                             f'        inl way ↦ grind (way.o{j}-is, (rw way.{aokn}.is at known.{ad}.ensures.value).0, size{j}, {prevfact})\n'
                             f'      | inr way ↦ absurd (grind ((rw way.{aerrn}.is at known.{ad}.ensures.value).1, size{j}, {prevfact}, u.{nu - 1})) ] in')
                lines.append(f'    let below{j} : known.{amn}.o{j} < 2 ^ 32 = grind (off{j}, u.{nu - 1}) in')
                lines.append(f'    let enc{j} = rw (mod-eq_of_lt below{j}, off{j}) at known.{enc}.ensures.value in')
                facts.append(f'enc{j}')
        for kd, nm, i, *_ in wfacts:
            if kd == 'fixed':
                facts.append(f'known.{nm}.ensures.value.1')
            else:
                facts.append(f'known.{nm}.ensures.value')
        if tails:
            # One write after another: the wire's pieces `a`, and `z`, what is still to come after each.
            K, T0 = 'generics.S-Sink.seen', '(generics.S-Sink.seen known.args.sink.old ++ known.args.out.old)'
            closed = lambda j: plus([H] + [f'length {wp(r_)}.1' for r_ in ptrs[:j]])
            pieces = [f'little_endian 4 ({closed(ptrs.index(i))})' if ws[i] is None else f'{wp(i)}.1' for i in range(n)] + [f'{wp(i)}.1' for i in ptrs]
            m_ = len(pieces)
            lines.append(f'    let wire = (write_value ({T}) (sequence (values [ {", ".join(fm(i) for i in range(n))} ]))).1 in')
            wire = 'wire'
            lines += [f'    let a{j} = {x} in' for j, x in enumerate(pieces)]
            lines += [f'    let z{j} = {f"a{j} ++ z{j + 1}" if j < m_ - 1 else f"a{j}"} in' for j in reversed(range(m_))]
            off_facts = {i: ('enc%d' % j if f'enc{j}' in facts else f'known.{offs[j][1]}.ensures.value') for j, i in enumerate(ptrs)}
            now, at_ = 'known.args.out.old', 0
            chain_ = f'ap (λ o. known.args.out.old ++ o) (sym w.1)'
            for k, (nm, ex, group, to) in enumerate(tails[0]):
                fx = ', '.join([f'known.{nm}.ensures.value' + ('' if ws[group[0]] is None or kind(fields[group[0]]) != 'fixed' else '.1')] + [f'known.{x}.ensures.value' for x in ex] + [off_facts[i] for i in group if ws[i] is None])
                some_ = [f'a{at_ + g}' for g in range(len(group))]
                block = ' ++ ('.join(some_) + ')' * (len(some_) - 1)
                lines.append(f'    let q{k} : {to} ≡ {now} ++ ({block}) = grind only ({fx}) in')
                def regroup(gs, o, z):
                    """`(o ++ (g0 ++ (g1 ++ …))) ++ z ≡ o ++ (g0 ++ (g1 ++ (… ++ z)))`"""
                    inside_ = ' ++ ('.join(gs) + ')' * (len(gs) - 1)
                    first = f'append_assoc {o} ({inside_}) {z}'
                    return f'({first})' if len(gs) == 1 else f'({first} ∙ ap (λ o. {o} ++ o) {regroup(gs[1:], gs[0], z)})'
                at_ += len(group)
                lines.append(f'    let h{k + 1} : {to} ++ z{at_} ≡ known.args.out.old ++ {wire} = ap (λ o. o ++ z{at_}) q{k} ∙ {regroup(some_, now, f"z{at_}")} ∙ {f"h{k}" if k else chain_} in')
                now = to
            both = lambda at: f'({K} {at[1]} ++ {at[0]})'
            first = tails[1][0][3]
            lines.append(f'    let j0 : {both(first)} ++ z{n} ≡ {T0} ++ {wire} = append_assoc ({K} known.args.sink.old) {first[0]} z{n} ∙ ap (λ o. {K} known.args.sink.old ++ o) h{len(tails[0])} ∙ sym (append_assoc ({K} known.args.sink.old) known.args.out.old {wire}) in')
            for k, (i, nm, ex, at, mid, sp_, to) in enumerate(tails[1]):
                fx, j = ', '.join(f'known.{x}.ensures.value' for x in [nm, *ex]), n + k
                if mid is None:
                    lines.append(f'    let t{k} : {both(to)} ≡ {both(at)} ++ a{j} = grind only ({fx}) in')
                else:
                    lines.append(f'    let p{k} : {mid} ≡ {at[0]} ++ a{j} = grind only ({fx}) in')
                    lines.append(f'    let t{k} : {both(to)} ≡ {both(at)} ++ a{j} = known.{sp_}.ensures.value ∙ ap (λ o. {K} {at[1]} ++ o) p{k} ∙ sym (append_assoc ({K} {at[1]}) {at[0]} a{j}) in')
                if j < m_ - 1:
                    lines.append(f'    let j{k + 1} : {both(to)} ++ z{j + 1} ≡ {T0} ++ {wire} = ap (λ t. t ++ z{j + 1}) t{k} ∙ append_assoc {both(at)} a{j} z{j + 1} ∙ j{k} in')
            lines.append(f'    rw (s.is) (t{len(ptrs) - 1} ∙ j{len(ptrs) - 1})')
        else:
            lines.append(f'    rw (s.is) (grind ({", ".join(facts)}))')
        pf.append('\n'.join(lines) + '\n')
        later = []
        # each field's write has what it requires
        for kd, nm, i, *rest in wfacts:
            if kd != 'write':
                continue
            ex = ''.join(f', known.{x}.ensures.value' for x in rest[0])
            later.append(f'pub {p}-{fn}-{nm}-requires {{𝓁}} : needs.{p}-{fn}-{nm}-requires-goal {{𝓁}}\n{p}-{fn}-{nm}-requires{gen} known =\n'
                      '    let s = known.fields_of-self in @M@\n'
                      f'    let u = {L}_unwrite {MG} {mv} (rw s.is at known.requires) in grind (u.{upos[i]}{ex})\n')
        return later
    needs_ = write_proofs('write_at', wfacts, offs)

    # size_at: the value writes, at the size the adds reach
    lines = [f'pub {p}-size_at-returns {{𝓁}} : needs.{p}-size_at-returns-goal {{𝓁}}\n{p}-size_at-returns known =',
             '    let s = known.fields_of-self in @M@']
    wargs = []
    sfacts = []
    for i in range(n):
        z = zfacts[i]
        if z[0] == 'valid':
            wargs += [f'known.{z[1]}.ensures.value.0', f'known.{z[1]}.ensures.value.1']
            continue
        _, cn, okn, extra, chk, _ = z
        ex = ''.join(f', known.{x}.ensures.value' for x in extra)
        lines.append(f'    let e{i} : {wp(i)}.0 × (known.{okn}.field-0 ≡ length {wp(i)}.1) = grind (rw known.{okn}.is at known.{cn}.ensures.value{ex}) in')
        wargs.append(f'e{i}.0')
        sfacts.append(f'e{i}.1')
        if W[i] is not None:
            cf = f'known.{chk[0]}.is' + (f', known.{chk[1]}.ensures.value' if chk[1] else '')
            lines.append(f'    let l{i} : length {wp(i)}.1 ≡ {W[i]} = grind (e{i}.1, {cf}) in')
            wargs.append(f'l{i}')
    hf = [f'known.{hpick}.ensures.value'] if hpick else []
    for an_, aok in adds:
        lines.append(f'    let a{an_.replace("-", "")} = rw known.{aok}.is at known.{an_}.ensures.value in')
        sfacts.append(f'a{an_.replace("-", "")}')
    afs = ', '.join(sfacts + hf)
    lines.append(f'    let small : {plus([H] + [f"length {wp(i)}.1" for i in ptrs])} < 2 ^ 32 = grind ({afs or "refl"}) in')
    lines.append(f'    let w = {L}_write {MG} {mv} {" ".join(wargs)} small in')
    lines.append(f'    rw (s.is) (w.0, grind (w.2{", " + afs if afs else ""}))')
    pf.append('\n'.join(lines) + '\n')

    # size_at: each way it refuses, the value does not write
    head_l = ['    let s = known.fields_of-self in @M@',
              f'    rw (s.is) (λ ok. let u = {L}_unwrite {MG} {mv} ok in']
    elets = {}
    for i in range(n):
        z = zfacts[i]
        if z[0] == 'size':
            _, cn, okn, extra, chk, errn = z
            ex = ''.join(f', known.{x}.ensures.value' for x in extra)
            elets[i] = (f'        let e{i} : {wp(i)}.0 × (known.{okn}.field-0 ≡ length {wp(i)}.1) = '
                        f'grind (rw known.{okn}.is at known.{cn}.ensures.value{ex}) in', ex)
    def ret(k):
        return 'returns-in-Err' if k == 1 else f'returns-in-Err-{k}'
    seen_e = []
    for z in zorder:
        if z[0] == 'size':
            _, i, k = z
            _, cn, okn, extra, chk, errn = zfacts[i]
            ex = elets[i][1]
            g = f'{p}-size_at-{ret(k)}'
            pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n' + '\n'.join(head_l) + '\n'
                      f'        (rw known.{errn}.is at known.{cn}.ensures.value) (grind (u.{upos[i]}{ex})))\n')
            if chk:
                g = f'{p}-size_at-returns-then-{chk[0][3:]}'
                cf = f', known.{chk[1]}.ensures.value' if chk[1] else ''
                pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n' + '\n'.join(head_l) + '\n'
                          + elets[i][0] + '\n'
                          f'        absurd (known.{chk[0]}.is (grind (e{i}.1, u.{upos[i] + 1}{cf}))))\n')
            seen_e.append(i)
        else:
            _, j, k, an_, aerr, i = z
            g = f'{p}-size_at-{ret(k)}'
            lets = '\n'.join(elets[q][0] for q in seen_e)
            prev = ''.join(f', (rw known.{adds[q][1]}.is at known.{adds[q][0]}.ensures.value).0' for q in range(j))
            hf_ = f', known.{hpick}.ensures.value' if hpick else ''
            pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n' + '\n'.join(head_l) + '\n' + lets + '\n'
                      f'        absurd (grind ((rw known.{aerr}.is at known.{an_}.ensures.value).1, u.{nu - 1}{prev}{hf_}'
                      f'{"".join(f", e{q}.1" for q in seen_e)})))\n')

    pf.extend(needs_)
    if STREAMED:
        pf.extend(write_proofs('stream_at', sfacts_, soffs, tails_))
        if not direct:
            pf.append(sink_proof(p, T))

    # read_at: the header's parts one after another, and what they make of the bytes
    hd = [f'known.front-x{i}' if W[i] is not None else f'known.front_offset-o{i}' for i in range(n)]
    several = lambda xs: f'[ {", ".join(xs)} ]' if xs else '[]'
    os_k = several([f'{hd[i]}.result.0' for i in ptrs])
    X = [f'{hd[i]}.result.0.now' if W[i] is not None else f'known.element-value{"" if i == ptrs[0] else f"-{ptrs.index(i) + 1}"}.value.now' for i in range(n)]
    after_ = lambda i: 'b' if i == 0 else f'{hd[i - 1]}.result.1.now'

    def nested(fixed, pointer, t):
        """One step for each field, from the last back to the first."""
        for i in reversed(range(n)):
            ex = ''.join(f', known.{x}.ensures.value' for x in fronts[i])
            t = (fixed if W[i] is not None else pointer)(i, ex, t)
        return t
    starts_ = nested(lambda i, ex, t: f'(at_fixed ({W[i]}) _ {after_(i)} {after_(i + 1)} _ (grind only ({hd[i]}.ensures.value{ex})) {t})',
                     lambda i, ex, t: f'(at_offset _ _ {after_(i)} {after_(i + 1)} _ ({hd[i]}.ensures.value.0) ({hd[i]}.ensures.value.1) {t})', '(at_end _)')
    hw = ''.join(f', known.{x}.ensures.value' for x in hpicks)
    head_k = f'known.{hpicks[0]}.result' if hpicks else num_rt(head)
    before_ = ['    let b = known.args.bytes.now in @M@',
               f'    let ws = {wd} in',
               f'    let hs : Heads ws b {os_k} = {starts_} in',
               f'    let size : {head_k} ≡ head_size (widths ws) = grind{f" ({hw[2:]})" if hw else ""} in']
    pf.append(f'pub {p}-read_at-returns-in-Err {{𝓁}} : needs.{p}-read_at-returns-in-Err-goal {{𝓁}}\n{p}-read_at-returns-in-Err known =\n' + '\n'.join(before_) + '\n'
              '    let bad = rw known.in-Err.is at known.cuts.ensures.value in\n'
              f'    λ ok. absurd (bad (header_table ws b {head_k} _ size hs ({L}_reject {MG} b ok)))\n')
    parts_ = nested(lambda i, ex, t: f'(part_fixed ({W[i]}) _ {after_(i)} {after_(i + 1)} _ _ _ (grind only ({hd[i]}.ensures.value{ex})) (grind only ({hd[i]}.ensures.value{ex})) {t})',
                    lambda i, ex, t: f'(part_offset _ {after_(i)} {after_(i + 1)} _ _ _ ({hd[i]}.ensures.value.1) {t})', '(part_end _ _)')
    elements_ = f'(elements_end known.in-Ok.field-0 {len(ptrs)} (grind only (pf.1, length-map known.in-Ok.field-0 (λ it. it.now))))'
    for k, i in reversed(list(enumerate(ptrs))):
        elements_ = f'(elements_step known.in-Ok.field-0 {k} _ _ {X[i][:-10]}.is {elements_})'
    xl_k = '[ ' + ', '.join(X) + ' ]'
    after = before_ + [
        '    let pf = rw known.in-Ok.is at known.cuts.ensures.value in',
        f'    let accept : AcceptFields (widths ws) b = header_accepts ws b {head_k} _ size hs pf.0 in',
        f'    let cut_ : known.in-Ok.field-0 ≡ {several([X[i][:-4] for i in ptrs])} = {elements_} in',
        f'    let cut : {several([X[i] for i in ptrs])} ≡ split {head_k} (drop 1 ({os_k} ++ [ length b ])) (drop {head_k} b) = subst (λ v. map (λ it. it.now) v ≡ split {head_k} (drop 1 ({os_k} ++ [ length b ])) (drop {head_k} b)) cut_ pf.1 in',
        f'    let laid : Parts ws b {several([X[i] for i in ptrs])} {xl_k} = {parts_} in',
        f'    let all : parse_fields (widths ws) b ≡ {xl_k} = header_parts ws b {head_k} _ _ _ size hs laid cut in',
        '    let bytes = bytes_of_items b known.ranges.bytes-items in']
    inl_i = [i for i in range(n) if W[i] is not None]
    for i in range(n):
        if kind(fields[i]) != 'fixed':
            continue
        cn = dfacts[i][0]
        k = inl_i.index(i)
        proj = 'inl' if len(inl_i) == 1 else 'inl.' + str(k)
        pf.append(f'pub {p}-read_at-{cn}-requires {{𝓁}} : needs.{p}-read_at-{cn}-requires-goal {{𝓁}}\n{p}-read_at-{cn}-requires known =\n'
                  + '\n'.join(after) + '\n'
                  f'    let inl = {L}_inline {MG} b {" ".join(X)} all accept bytes in grind ({proj})\n')
    rl = list(after) + [f'    let x{i} = {X[i]} in' for i in range(n)]
    rargs = []
    for i in range(n):
        cn, okn, picks = dfacts[i][:3]
        ex = ''.join(f', known.{x}.ensures.value' for x in picks)
        mvi = cmodel(fields[i], f'known.{okn}.field-0').replace('specs.', '')
        rl.append(f'    let e{i} : {rd(i)}.0 × ({mvi} ≡ {rd(i)}.1) = grind only (rw known.{okn}.is at known.{cn}.ensures.value{ex}) in')
        rargs.append(f'e{i}.0 e{i}.1')
    rl.append('    let small : length b < 2 ^ 32 = grind (known.if-len-truncating_cast.is, known.len.ensures.value) in')
    vm = ' '.join('(' + cmodel(fields[i], f'known.{dfacts[i][1]}.field-0').replace('specs.', '') + ')' for i in range(n))
    rl.append(f'    {L}_read {MG} b {" ".join(X)} {vm} all accept small {" ".join(rargs)}')
    pf.append(f'pub {p}-read_at-prove-2 {{𝓁}} : needs.{p}-read_at-prove-2-goal {{𝓁}}\n{p}-read_at-prove-2 known =\n' + '\n'.join(rl) + '\n')
    pf.append(f'pub {p}-read_at-prove {{𝓁}} : needs.{p}-read_at-prove-goal {{𝓁}}\n{p}-read_at-prove known =\n' + '\n'.join(after) + '\n'
              + (f'    rw ({", ".join(f"known.{lims[i][2]}-lim{i}.ensures.value" for i in sorted(lims))}) (λ ok. {L}_fields {MG} b {" ".join(X)} all ok)\n'
                 if lims else f'    λ ok. {L}_fields {MG} b {" ".join(X)} all ok\n'))

    # pull_parts_at: the header's parts from the buffer, and those at its offsets from the source, one after another
    if STREAMED:
        g_ = f'{p}-pull_parts_at'
        rest = lambda x: f'generics.S-Source.rest {x}'
        bodies = []
        goal_ = lambda q, lines_: bodies.append(f'pub {g_}-{q} {{𝓁}} : needs.{g_}-{q}-goal {{𝓁}}\n{g_}-{q} generics known =\n' + '\n'.join(lines_) + '\n')
        hv = f'known.{lpick}.result' if lpick else num_rt(head)
        hf_ = f' (known.{lpick}.ensures.value)' if lpick else ''
        after_h = lambda i: 'h' if i == 0 else f'{hd[i - 1]}.result.1.now'

        def along(fixed, pointer, t):
            for i in reversed(range(n)):
                ex = ''.join(f', known.{x}.ensures.value' for x in lfronts[i])
                t = (fixed if W[i] is not None else pointer)(i, ex, t)
            return t
        heads_ = along(lambda i, ex, t: f'(at_fixed ({W[i]}) _ {after_h(i)} {after_h(i + 1)} _ (grind only ({hd[i]}.ensures.value{ex})) {t})',
                       lambda i, ex, t: f'(at_offset _ _ {after_h(i)} {after_h(i + 1)} _ ({hd[i]}.ensures.value.0) ({hd[i]}.ensures.value.1) {t})', '(at_end _)')
        parts_h = along(lambda i, ex, t: f'(part_fixed ({W[i]}) _ {after_h(i)} {after_h(i + 1)} _ _ _ (grind only ({hd[i]}.ensures.value{ex})) (grind only ({hd[i]}.ensures.value{ex})) {t})',
                        lambda i, ex, t: f'(part_offset _ {after_h(i)} {after_h(i + 1)} _ _ _ ({hd[i]}.ensures.value.1) {t})', '(part_end _ _)')
        G = [f'known.element-value{"" if k == 0 else f"-{k + 1}"}.value' for k in range(len(ptrs))]
        XP = [f'{hd[i]}.result.0.now' if W[i] is not None else f'(take {G[ptrs.index(i)]} d{ptrs.index(i)})' for i in range(n)]
        xl_p = '[ ' + ', '.join(XP) + ' ]'
        sizes_ = ['    @M@ let r = ' + rest('known.args.source.old') + ' in let len = known.args.len in', f'    let ws = {wd} in',
                  f'    let size : {hv} ≡ head_size (widths ws) = grind{hf_} in']
        first_ = sizes_ + ['    let h = known.deref.result.now in', '    let got = rw known.in-Ok.is at known.piece.ensures.value in',
                           f'    let front : h ≡ take {hv} r = grind only (known.deref.ensures.value, got.1) in',
                           f'    let hs : Heads ws h {os_k} = {heads_} in']
        elems = f'(elements_end known.in-Ok-gaps.field-0 {len(ptrs)} (grind only (known.ranges-p.p-length)))'
        for k in reversed(range(len(ptrs))):
            elems = f'(elements_step known.in-Ok-gaps.field-0 {k} _ _ {G[k][:-6]}.is {elems})'
        mid_ = first_ + [f'    let cut_ : known.in-Ok-gaps.field-0 ≡ {several(G)} = {elems} in',
                         '    let gp = rw (known.in-Ok-gaps.is, cut_) at known.gaps.ensures.value in',
                         f'    let d0 = drop {hv} r in', *[f'    let d{k + 1} = drop {G[k]} d{k} in' for k in range(len(ptrs))],
                         f'    let laid : Parts ws h (F.cut {several(G)} d0) {xl_p} = {parts_h} in',
                         f'    let all = λ (long : len ≤ length r). F.layout ws r h {hv} len {os_k} {several(G)} {xl_p} size front hs laid gp.0 gp.1 long in']
        lt_ = 'if-len-head' if lpick else f'if-len-lt{num_rt(head)}'
        goal_(f'returns-then-{lt_[3:]}', sizes_ + [f'    λ long ok. F.too_short ws r {hv} len size (known.{lt_}.is) long ({L}_reject {MG} (take len r) ok)'])
        goal_('returns-in-Err-2', first_ + [f'    let bad = rw known.in-Err-gaps.is at known.gaps.ensures.value in',
                                            f'    λ long ok. F.no_layout ws r h {hv} len _ size front (known.{lt_}.is) hs bad long ({L}_reject {MG} (take len r) ok)'])
        inl_ = lambda i: ('inl' + '.1' * wf.index(i) + '.0')
        for i in wf:
            cn, okn, errn, picks, k, whole, bor = lreads[i]
            if kind(fields[i]) == 'fixed':
                goal_(f'{cn}-requires', mid_ + [f'    let inl = F.inline ws h _ _ laid (grind only (front, got.0, size, length-take_of_le {hv} r)) in {inl_(i)}'])
        sfx = 'fields' if direct else 'at'
        pf.append(f'pub {p}-pull_at-returns {{𝓁}} : needs.{p}-pull_at-returns-goal {{𝓁}}\n{p}-pull_at-returns generics known =\n'
                  f'    let m = {at_known()} in let r = {rest("known.args.source.old")} in let got = rw known.in-Ok.is at known.piece.ensures.value in\n'
                  f'    P.pulls_whole ({T}) known.args.len r ({rest("known.args.source.new")}) known.deref.result.now known.read_{sfx}.result\n'
                  '        got.0 (grind only (known.deref.ensures.value, got.1)) got.2 known.' + f'read_{sfx}.ensures.value\n')
        # A nested container's schema is too long for `grind` to look into: its refusal refuses the whole by the claim.
        r_ = rest('known.borrow-piece-2.new')
        steps = []
        for j, i in enumerate(ptrs):
            cn, okn, errn, picks, k, whole, bor = lreads[i]
            at = 'let r0 = ' + r_ + ' in' if j == 0 else ''
            if cn.startswith('pull_at') and (F, name) not in LONG:
                goal_(f'returns-in-Err-{k}', [f'    let q = known.prove.1 in {" ".join(steps)}',
                                              f'    let bad = rw (known.{errn}.is{", s" + str(j) if j else ""}) at known.{cn}.ensures.value in λ long ok. bad ((q long ok).{j}) ((q long ok).{len(ptrs) + i})'])
            if whole:
                pn_, _, _, pok, _, _, _ = whole
                steps.append(f'let s{j + 1} = (rw (known.{pok}.is{", s" + str(j) if j else ""}) at known.{pn_}.ensures.value).2 in')
            else:
                steps.append(f'let s{j + 1} = (rw (known.{okn}.is{", s" + str(j) if j else ""}) at known.{cn}.ensures.value).1 in')
        if LONG.get((F, name)):
            # The refusals one by one, along the joins inside one another.
            before_, joins = LONG[(F, name)]
            refused = iter([j for j in range(before_, len(ptrs)) for _ in range(2 if lreads[ptrs[j]][5] else 1)])   # each one's part

            at0 = lreads[ptrs[before_]]
            start_ = f'known.{at0[5][0] if at0[5] else at0[0]}.ensures.value'   # the call that the first join follows

            def ways(level, seen):
                count, w = joins[level], f'w{level + 2}'
                last = level == len(joins) - 1
                arm = lambda j: 'inr (' * j + (f'inl {w}' if j < count - (1 if last else 0) else w) + ')' * j
                pad = '    ' * (level + 1)
                def close():
                    j, at = next(refused), [*seen, w]
                    return (f'rw ({", ".join(f"{x}.value-is" for x in at)}) (λ long ok. let q = known.prove.1 long ok in '
                            f'grind only (q.{j}, q.{len(ptrs) + ptrs[j]}, {", ".join([*(f"s{k + 1}" for k in range(before_)), start_, *at])}))')
                arms = [f'{arm(j)} ↦ ' + (close() if last or j < count else ways(level + 1, [*seen, w])) for j in range(count + (0 if last else 1))]
                return f'elim {(seen or ["known"])[-1]}.after-if-len-truncating_cast-{level + 2}.branch [\n{pad}  ' + f'\n{pad}| '.join(arms) + ' ]'
            bodies.append(f'pub {g_}-returns {{𝓁}} : needs.{g_}-returns-goal {{𝓁}}\n{g_}-returns generics known =\n    {" ".join(steps[:before_])}\n    {ways(0, [])}\n')
        lims_ = ', '.join(f'known.{lims[i][2]}-lim{i}.ensures.value' for i in sorted(lims))
        reads_all = f'{L}_fields {MG} (take len r) {" ".join(XP)} (all long).2 ok'
        goal_('prove', mid_ + [f'    rw ({lims_ + ", " if lims_ else ""}got.2) (F.after {hv} len {several(G)} r gp.0, λ long ok. {"let fs = " + reads_all + " in let ft = (all long).3 in"} '
                               f'({", ".join([f"ft{".1" * j}.0" for j in range(len(ptrs))] + ([f"fs.{i}" for i in range(n)] if n > 1 else ["fs"]))}))'])
        # Where the source stands before each part: `s` at `d`.
        srcs = ['    let s0 = got.2 in']
        reads_ = {}
        for i in wf + ptrs:
            cn, okn, errn, picks, k, whole, bor = lreads[i]
            ex = ''.join(f', known.{x}.ensures.value' for x in picks)
            mvi = cmodel(fields[i], f'known.{okn}.field-0').replace('specs.', '')
            if ws[i] is not None:
                reads_[i] = f'    let e{i} : {rd(i)[:-len(f"x{i})")]}{XP[i]}).0 × ({mvi} ≡ {rd(i)[:-len(f"x{i})")]}{XP[i]}).1) = grind only (rw known.{okn}.is at known.{cn}.ensures.value{ex}) in'
                continue
            j = ptrs.index(i)
            sch_ = sch[i]
            if whole:
                pn_, _, _, pok, _, _, dn_ = whole
                srcs += [f'    let p{j} = rw (known.{pok}.is, s{j}) at known.{pn_}.ensures.value in',
                         f'    let b{j} : known.{dn_}.result.now ≡ take {G[j]} d{j} = grind only (known.{dn_}.ensures.value, p{j}.1) in',
                         f'    let e{i} : (read_value ({sch_}) {XP[i]}).0 × ({mvi} ≡ (read_value ({sch_}) {XP[i]}).1) = grind only (rw (known.{okn}.is, b{j}) at known.{cn}.ensures.value{ex}) in',
                         f'    let f{j} = p{j}.0 in', *([f'    let s{j + 1} = p{j}.2 in'] if j < len(ptrs) - 1 else [])]
            else:
                lim_ = f'rw ({", ".join(f"known.{x}.ensures.value" for x in picks)}) at ' if picks else ''
                srcs += [f'    let p{j} = rw (known.{okn}.is, s{j}) at ({lim_}known.{cn}.ensures.value) in', f'    let f{j} = p{j}.0 in', *([f'    let s{j + 1} = p{j}.1 in'] if j < len(ptrs) - 1 else []), f'    let e{i} = p{j}.2 in']
        fit_all = nest([f'f{j}' for j in range(len(ptrs))])
        rargs_ = ' '.join(f'e{i}.0 e{i}.1' for i in range(n))
        vm_ = ' '.join('(' + cmodel(fields[i], f'known.{lreads[i][1]}.field-0').replace('specs.', '') + ')' for i in range(n))
        goal_('prove-2', mid_ + [reads_[i] for i in wf] + srcs + [
            f'    let long : len ≤ length r = F.long_enough {hv} len {several(G)} r gp.0 got.0 {fit_all} in',
            '    let al = all long in',
            f'    let small : length (take len r) < 2 ^ 32 = grind only (al.0, known.if-len-truncating_cast.is) in',
            f'    let v = {L}_read {MG} (take len r) {" ".join(XP)} {vm_} al.2 al.1 small {rargs_} in',
            '    (long, v)'])
        pf.append('\n'.join(bodies))

    # read_at: a nested container that refuses its part refuses the whole; prove! states that every field reads.
    for i in range(n):
        cn, okn, picks, errn, k = dfacts[i]
        if kind(fields[i]) != 'checked' or k > 9:
            continue
        g = f'{p}-read_at-returns-in-Err-{k}'
        pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n'
                  f'    let bad = rw known.{errn}.is at known.{cn}.ensures.value in λ ok. bad (known.prove ok){"" if n == 1 else "." + str(i)}\n')
    if fixed_item:
        q = f'{checked_goal(name)}-size-returns-in-Ok'
        pf.append(checked_proof(name, head, L, MG, f"""pub {q} {{𝓁}} : needs.{q}-goal {{𝓁}}\n{q} known =
    let s = known.fields_of-self in @M@
    let e = rw (s.is) at (rw known.in-Ok.is at known.size_at.ensures.value) in
    let u = {L}_unwrite {MG} {mv} e.0 in let w = {L}_write {MG} {mv} {' '.join(f'u.{k}' for k in range(nu))} in
    rw (s.is) (e.0, e.1, e.1 ∙ w.2)
""", hints=f'{F}_{snake(name)}_head'))
    if variable_item:
        pf.append(variable_proof(name))

    # plan_at: the fields' nodes grow the plan; each field writes, as the container does
    for fn_, call_ in plans(name):
        bn_ = Names()
        pcalls = []   # (result fact, borrow, deref facts, pick facts, callee)
        for i, (f, s_) in enumerate(zip(names, fields)):
            c = call_(s_, f)
            picks = [bn_.call(x) for x in picks_in(c[0])]
            derefs = [] if CACHED or c[0].startswith('self.') else [bn_.call('deref')]
            bor_ = bn_.call('borrow-' + c[1])
            pcalls.append((f'{c[1]}-r{i}', bor_, derefs, picks, c[1]))
        ts_ = [f'build_tree ({sch[i]}) {fm(i)} false []' for i in range(n)]
        before = lambda i: 'known.args.plan.old' if i == 0 else f'known.{pcalls[i - 1][1]}.new'
        ok_ = '(rw s.is at known.requires.1)'
        if direct:
            ok_ = f'((progressive_write ({T}) [ {", ".join(["true"] * n)} ] (sequence (values [ {", ".join(fm(i) for i in range(n))} ]))).1 (rw s.is at known.requires.1))'
        head_ = ['    let s = known.fields_of-self in @M@',
                 f'    let u = {L}_unwrite {MG} {mv} {ok_} in',
                 '    let g0 = grown_start known.args.plan.old known.requires.0 in']
        def chain(k):
            out = []
            for i in range(k):
                res, bor_, derefs, picks, callee = pcalls[i]
                ids_ = ('[ ' + ', '.join(f'known.{pcalls[j][0]}.result' for j in range(i)) + ' ]') if i else '[]'
                tss_ = ('[ ' + ', '.join(f'({ts_[j]})' for j in range(i)) + ' ]') if i else '[]'
                b = f'known.{res}.ensures.value'
                if derefs or picks:
                    b = f'(rw ({", ".join(f"known.{x}.ensures.value" for x in derefs + picks)}) at {b})'
                out.append(f'    let g{i + 1} = grown_step known.args.plan.old {before(i)} known.{bor_}.new {ids_} {tss_} known.{res}.result ({ts_[i]}) g{i} {b} in')
            return out
        for i in range(n):
            res, bor_, derefs, picks, callee = pcalls[i]
            prog, field = fields[i][0] == 'prog', inside(fields[i])
            k = kind(field)
            on = fn_ == 'plan_on' and names[i] in POOLED
            if k in ('fixed', 'bitvector') or k == 'bytes' and not CACHED and not on:
                continue
            ex = ''.join(f', known.{x}.ensures.value' for x in derefs + picks)
            ok = f'u.{upos[i]}'
            sf = held(field, f's.{an(names[i])}')
            if prog and k in ('list_basic', 'list_fixed'):
                ok = f'((progressive_write ({spec(field, "m")}) [] {fm(i)}).1 {ok})'
            if k in ('list_basic', 'list_fixed', 'vector_basic', 'vector_fixed'):
                item = field[1]
                lam = '(λ x. ' + model_antt(item, 'x') + ')'
                isch = spec(item, 'm')
                ilim = num_sp(field[2], 'm')
                facts_ = f'length-map {sf} {lam}{ex}'
                if k.startswith('list'):
                    cnt = f'write_list_count ({isch}) {ilim} (map {lam} {sf}) {ok}'
                    bound = f'grind only ({cnt}, {facts_})'
                else:
                    cnt = f'(write_vector_count ({isch}) {ilim} (map {lam} {sf}) {ok}).0'
                    bound = f'grind only ({cnt}, {facts_})'
                flags = 'refl, grind, ' if k.endswith('basic') else 'refl, '
                if 'list_u8' in callee or CACHED or on:
                    flags = ''
                tail = f'(g{i}.0, {flags}{bound})'
            else:
                tail = f'(g{i}.0, grind only ({ok}{ex}))'
            g = f'{p}-{fn_}-{res}-requires' + ('-clause-fits' if on and callee != 'plan_bytes' else '')
            pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n' + '\n'.join(head_ + chain(i)) + f'\n    {tail}\n')
        ss_ = '[ ' + ', '.join(sch) + ' ]'
        vs_ = '[ ' + ', '.join(fm(i) for i in range(n)) + ' ]'
        full = '\n'.join(head_ + chain(n))
        ids_all = '[ ' + ', '.join(f'known.{pcalls[j][0]}.result' for j in range(n)) + ' ]'
        if direct:
            mask = '[ ' + ', '.join(['true'] * n) + ' ]'
            wd_ = '[ ' + ', '.join(map(str, word)) + ' ]'
            ts_n = f'(field_trees (values {vs_}) {ss_})'
            node = (f'\n    let ts = {ts_n} in\n    let b = known.spine-node.ensures.value ts g{n}.0 g{n}.2 omega omega in')
            leaf = '\n    let l = known.leaf-word.ensures.value b.0 in'
            sub = lambda g, body, un='': pf.append(f'pub {p}-{fn_}-{g} {{𝓁}} : needs.{p}-{fn_}-{g}-goal {{𝓁}}\n{un}{p}-{fn_}-{g} known =\n' + full + body + '\n')
            sub('spine-node-allowed', f'\n    λ bad. absurd (bad {ts_n} g{n}.0 g{n}.2 omega omega)')
            sub('leaf-word-allowed', node + '\n    λ bad. absurd (bad b.0)')
            sub('join-allowed', node + leaf + '\n    λ bad. absurd (bad l.0 (l.1 known.spine-node.result _ b.2).0 l.3.0)')
            sub('returns', node + leaf +
                '\n    let j = known.join.ensures.value l.0 (l.1 known.spine-node.result _ b.2).0 l.3.0 in'
                f'\n    rw (s.is) (grown_progressive {ss_} {vs_} {mask} {wd_} known.args.plan.old {before(n)} known.borrow-spine.new known.borrow-leaf.new'
                f' known.args.plan.new {ids_all} known.spine-node.result known.leaf-word.result known.join.result refl refl refl g{n} b l j)', 'unfolding Rattle.ssz.specs.pack_bits native.List.replicate\n')
        else:
            pf.append(f'pub {p}-{fn_}-reduce-allowed {{𝓁}} : needs.{p}-{fn_}-reduce-allowed-goal {{𝓁}}\n{p}-{fn_}-reduce-allowed known =\n'
                      + full + f'\n    λ bad. absurd (bad (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2)\n')
            pf.append(f'pub {p}-{fn_}-returns {{𝓁}} : needs.{p}-{fn_}-returns-goal {{𝓁}}\n{p}-{fn_}-returns known =\n'
                      + full + f'\n    rw (s.is) (grown_struct {ss_} {vs_} known.args.plan.old {before(n)} known.args.plan.new {ids_all} known.reduce.result g{n}'
                      f' (known.reduce.ensures.value (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2))\n')

    if direct:
        at_ = re.escape(p)
        own = lambda ls: [re.sub(rf'({at_}-(?:size|write|read|stream|pull|pull_parts))_at-', r'\1_fields-', l) for l in ls]
        rt = [re.sub(r'fn (size|write|read|stream|pull|pull_parts)_at\b', r'fn \1_fields', l) for l in rt]
        return '\n'.join(rt), '\n'.join(sp), known_preset('\n'.join(own(pf)))
    return '\n'.join(rt), '\n'.join(sp), known_preset('\n'.join(pf + ([] if CACHED else [p_])))


# ---- states whose lists keep their hashes, for src/cached/

def cached_public(name, names, fields, S, direct):
    """The operations of a cached state. A progressive container's codec is that of the container inside it."""
    wrap = f"""    #[total]
    fn size_@at(&self, minimal: bool) -> Result<usize, Error>
        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}
    {{
        self.size_fields(minimal)
    }}

    #[total]
    fn write_@at(&self, minimal: bool, out: &mut Vec<u8>)
        requires {{ (specs.write_value ({S}) self.now).0 }}
        ensures {{ out.new ≡ out.old ++ (specs.write_value ({S}) self.now).1 }}
    {{
        self.write_fields(minimal, out);
    }}

    #[total]
    fn read_@at(bytes: &[u8], minimal: bool) -> Result<{name}, Error>
        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}
    {{
        {name}::read_fields(bytes, minimal)
    }}

""" if direct else ''
    keep = {'checked': 'settle(minimal)', 'vector_checked': 'settle(minimal)'}
    settles = '\n'.join(f'        self.{f}.{keep.get(kind(s), "settle()")};' for f, s in zip(names, fields) if kind(s) not in ('fixed', 'bitvector'))
    writes = f'(specs.write_value ({S}) self.NOW).0'
    root = f'(specs.root (specs.build_tree ({S}) self.NOW false []))'
    return wrap + f"""    /// The SSZ bytes of the state, if it has them.
    #[total]
    pub fn ssz_encode(&self, minimal: bool) -> Result<Vec<u8>, Error>
        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok b ↦ w.0 × (b ≡ w.1) | Err e ↦ (w.0 → ⊥) ] }}
    {{
        let n = match self.size_at(minimal) {{ Ok(n) => n, Err(e) => return Err(e) }};
        let mut out = Vec::with_capacity(n);
        self.write_at(minimal, &mut out);
        Ok(out)
    }}

    /// The same bytes, added to the end of `out`. An error leaves `out` as it was.
    #[total]
    pub fn ssz_append(&self, minimal: bool, out: &mut Vec<u8>) -> Result<(), Error>
        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok _ ↦ w.0 × (out.new ≡ out.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (out.new ≡ out.old) ] }}
    {{
        match self.size_at(minimal) {{ Ok(n) => out.reserve(n), Err(e) => return Err(e) }}
        self.write_at(minimal, out);
        Ok(())
    }}

    /// The state whose SSZ bytes these are, if they are one.
    #[total]
    pub fn ssz_decode(bytes: &[u8], minimal: bool) -> Result<{name}, Error>
        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}
    {{
        {name}::read_at(bytes, minimal)
    }}

    /// `ssz_decode` with only its promise about the limits, for src/contract_tests.rt: a tactic loses sight of it beside
    /// the schema.
    #[total]
    pub(crate) fn decoded(bytes: &[u8], minimal: bool) -> Option<{name}>
        ensures {{ LIMITS }}
    {{
        match {name}::ssz_decode(bytes, minimal) {{ Ok(state) => return Some(state), Err(_) => return None }}
    }}

    /// Finds and keeps every hash of the lists and of what seldom changes.
    #[total]
    fn settle(&mut self, minimal: bool)
        ensures {{ self.new ≡ self.old }}
    {{
{settles}
    }}

    /// The hash tree root of the state, if it has one. The state keeps its hashes, so the next root costs only what
    /// changed.
    #[total]
    pub fn hash_tree_root(&mut self, minimal: bool) -> Result<Root, Error>
        ensures {{ (elim result [ Ok r ↦ {writes.replace("NOW", "old")} × (r ≡ {root.replace("NOW", "old")}) | Err e ↦ ({writes.replace("NOW", "old")} → ⊥) ]) × (self.new ≡ self.old) }}
    {{
        self.settle(minimal);
        self.root(minimal)
    }}

    /// The same root through a shared reference. It uses the hashes that the state keeps but can't keep more, so prefer
    /// `hash_tree_root` before cloning or sharing.
    #[total]
    pub fn root(&self, minimal: bool) -> Result<Root, Error>
        ensures {{ elim result [ Ok r ↦ {writes.replace("NOW", "now")} × (r ≡ {root.replace("NOW", "now")}) | Err e ↦ ({writes.replace("NOW", "now")} → ⊥) ] }}
    {{
        match self.size_at(minimal) {{ Ok(_) => {{}}, Err(e) => return Err(e) }};
        let mut plan = start(4096);
        let r = self.plan_at(minimal, &mut plan);
        Ok(finish(plan, r, crate::lanes::WIDE))
    }}
}}
"""


CACHED_HEAD = '''#![dialect(Rust)]

//! Generated by tools/structs.py from the {Fork} schemas of specs/{schema_file}. Do not edit.

ghost {{ from std.List use map }};
ghost {{ from std.Bool use cond }};
{forks_use}ghost {{ use Rattle.ssz.specs.Cached }};
ghost {{ use Rattle.ssz.specs.StructsList }};

use crate::{{Error, Root, Schema}};
use crate::packed::hash::{{Plan, Ref, start, finish}};
use crate::structs::widths::Known;
use crate::structs::{{Fixed, Rowed, Bitvector, pick}};
use crate::structs::{fork}::{{{types}}};
use super::{{Kept, List, Vector}};
use super::{{list_size, write_list, read_list, plan_list, vector_size, write_vector, read_vector, plan_vector}};
use super::{{bytes_size, write_bytes, read_bytes, plan_bytes}};
'''


def cached_item(name):
    """A record as an item of a cached list."""
    ty = ('struct', name)
    parts_ = '\n    #[total]\n    fn parts() -> Option<Vec<Schema>> { Some(<Self as Rowed>::parts()) }\n' if rowed(ty) else ''
    methods = """    #[total]
    fn width() -> usize { <Self as Fixed>::width() }

    #[total]
    fn basic() -> bool { false }

    #[total]
    fn read(bytes: &[u8]) -> Result<Self, Error> { <Self as Fixed>::read(bytes) }

    #[total]
    fn put(&self, out: &mut [u8]) { <Self as Fixed>::put(self, out) }

    #[total]
    fn root(&self) -> Root { <Self as Fixed>::root(self) }
""" + parts_ + """
    #[total]
    fn copies(items: &[Self]) -> Vec<Self> { items.to_vec() }

    #[total]
    fn same(&self, other: &Self) -> bool {
        SAME
    }

    #[total]
    fn valid(&self) { <Self as Fixed>::valid(self) }
}
"""
    tests = []

    def compare(t, at):
        for f, x in zip(FIELDS[t[1]], SCHEMAS[t[1]][1]):
            if x[0] == 'struct':
                compare(x, f'{at}.{f}')
            elif x[0] == 'byte_vector':
                tests.append(f'super::equal_bytes(&self{at}.{f}, &other{at}.{f})')
            else:
                assert x[0] in ('uint', 'bool'), x
                tests.append(f'self{at}.{f} == other{at}.{f}')
    compare(ty, '')
    # The numbers first: they are what changes.
    tests.sort(key=lambda t: t.startswith('super'))
    methods = methods.replace('SAME', '\n            && '.join(tests))
    return (f'impl super::Item for {name} {{\n    ghost schema = {{ {SM}{F}_{name} false }};\n    ghost value = {{ λ it. it }};\n'
            f'    ghost width = {{ {fixed_size(ty)} }};\n\n' + methods)


def cached_keep(name):
    """A container as the value of a `Kept`."""
    pre = any(preset(f) for f in SCHEMAS[name][1])
    m = ', minimal' if pre else ''
    unused = '' if pre else '_'
    return f"""impl super::Keep for {name} {{
    ghost schema = {{ λ m. {SM}{F}_{name} m }};
    ghost value = {{ λ it. it }};

    #[total]
    fn size(&self, minimal: bool) -> Result<usize, Error> {{ self.size_at(Known(minimal)) }}

    #[total]
    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{ self.write_at(Known(minimal), out); }}

    #[total]
    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{ {name}::read_at(bytes, Known(minimal)) }}

    #[total]
    fn root(&self, {unused}minimal: bool) -> Result<Root, Error> {{ self.hash_tree_root({m[2:]}) }}
}}
"""


def cached_keep_vector(s):
    """A vector of containers of one width as the value of a `Kept`."""
    n = num_rt(s[2])
    return f"""impl super::Keep for Vec<{s[1][1]}> {{
    ghost schema = {{ λ m. {rspec(spec(s, 'm'))} }};
    ghost value = {{ λ it. specs.sequence (specs.values (map (λ x. x) it)) }};

    #[total]
    fn size(&self, minimal: bool) -> Result<usize, Error> {{ checked_vector_size(self, {n}, minimal) }}

    #[total]
    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{ write_checked_vector(self, {n}, minimal, out); }}

    #[total]
    fn read(bytes: &[u8], minimal: bool) -> Result<Vec<{s[1][1]}>, Error> {{ read_checked_vector(bytes, {n}, minimal) }}

    #[total]
    fn root(&self, minimal: bool) -> Result<Root, Error> {{
        let (items, count) = (self.as_slice(), {n});
        let n = match checked_vector_size(items, count, minimal) {{ Ok(n) => n, Err(e) => return Err(e) }};
        let mut plan = start(n);
        let r = plan_checked_vector(items, count, minimal, &mut plan);
        Ok(finish(plan, r, crate::lanes::WIDE))
    }}
}}
"""


def with_bounds(rt, lists):
    """A cached state's model is its value and its lists' limits: a clone and a root then promise to keep the limits,
    and a decoded state has those of its preset."""
    rt = rt.replace('ghost Value = { specs.Value };', 'ghost Value = { Cached.State };', 1)
    of = ', '.join(f'Cached.limit {an(f)}' for f, _ in lists)
    rt = re.sub(r'(    ghost BeaconState = \{ λ [^.]*\. )(.*)( \};)', lambda m: f'{m[1]}Cached.state ({m[2]}) [ {of} ]{m[3]}', rt, count=1)
    limits = ', '.join(num_sp(s[-1], 'minimal') for _, s in lists)
    out = []
    for line in rt.split('\n'):
        if re.match(r'\s*(ensures|requires) ', line):
            whole = '(self.new ≡ self.old)'
            line = line.replace(whole, '@@').replace('self.new ≡ self.old', '@')
            line = re.sub(r'self\.(now|old)\b', r'(Cached.plain self.\1)', line)
            line = line.replace('@@', whole).replace('@', 'self.new ≡ self.old')
            bounds = f'(Cached.bounds v ≡ [ {limits} ])'
            if 'pub fn ssz_decode' in out[-1]:
                out.append(line.replace('ensures {', 'ensures value {').replace('(v ≡ r.1)', '(Cached.plain v ≡ r.1)'))
                line = f'        ensures limits {{ elim result [ Ok v ↦ {bounds[1:-1]} | Err e ↦ ⊤ ] }}'
            line = line.replace('(v ≡ r.1)', f'(Cached.plain v ≡ r.1) × {bounds}')
            line = line.replace('LIMITS', f'elim result [ Some v ↦ {bounds[1:-1]} | None ↦ ⊤ ]')
        out.append(line)
    return '\n'.join(out)


def cached_state(fork):
    """src/cached/FORK.rt and proofs/Cached{Fork}.antt: the fork's state, with lists that keep their hashes. Its schema
    lemmas are the plain state's."""
    global CACHED
    fields = SCHEMAS['BeaconState'][1]
    CACHED = True
    rt, _, pf = checked_type('BeaconState', False)
    lists = [(f, inside(s)) for f, s in zip(FIELDS['BeaconState'], fields) if re.match('(Progressive)?List<', rtype(s))]
    CACHED = False
    rt = with_bounds(rt, lists)
    items, kept = [], []
    for s in map(inside, fields):
        if s[0] in ('list_of', 'vector_of') and s[1][0] == 'struct' and s[1][1] not in items:
            items.append(s[1][1])
        if kind(s) == 'checked' and s[1] not in kept:
            kept.append(s[1])
    vectors = [s for s in fields if kind(s) == 'vector_checked']
    items = [t for t in items if t not in [s[1][1] for s in vectors]]
    types = [t for t in SCHEMAS if ('struct', t) in fields or t in items or t in [s[1][1] for s in vectors]]
    direct = SCHEMAS['BeaconState'][0] == 'pcontainer'
    T = 'BeaconStateFields' if direct else 'BeaconState'
    Fork = fork.capitalize()
    schema_file = 'Lib.antt' if fork == 'deneb' else 'Forks.antt'
    head = CACHED_HEAD.format(Fork=Fork, schema_file=schema_file, fork=fork, types=', '.join(types),
                              forks_use='' if fork == 'deneb' else 'ghost { use Rattle.ssz.specs.Forks };\n')
    if direct:
        head += ('use super::ProgressiveList;\nuse super::{progressive_list_size, progressive_write_list, progressive_read_list, progressive_plan_list};\n'
                 'use crate::structs::{checked_vector_size, write_checked_vector, read_checked_vector, plan_checked_vector};\n')
    (ROOT / 'src/cached').mkdir(exist_ok=True)
    (ROOT / f'src/cached/{fork}.rt').write_text(head + '\n' + '\n'.join([cached_item(t) for t in items] + [cached_keep(t) for t in kept] + [cached_keep_vector(s) for s in vectors] + [rt.replace('_@at', '_at')]))
    lemmas = ', '.join(f'{F}_{T}_{k}' for k in ('write', 'unwrite', 'read', 'reject', 'fields', 'inline', 'count') if f'{F}_{T}_{k}' in pf)
    names = ', '.join(f'{F}_{t}' for t in types + ['BeaconState'] + ([T] if direct else []))
    proof = PROOF_HEAD.format(Fork=Fork, spec_module='specs' if fork == 'deneb' else 'specs.Forks', imports=names, lemmas=lemmas)
    proof = proof.replace(f'mod Structs{Fork} ', f'mod Cached{Fork} ') + 'use Rattle.ssz.specs.Cached as Cached\n'
    g = f'cached-{F}-impl-BeaconState-decoded-returns-in-Ok'
    pf += f'\npub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known = rw (known.in-Ok.is) at known.ssz_decode.ensures.limits\n'
    for k in kept:
        if with_preset(k):
            pf += '\n' + '\n'.join(passed_on(f'cached-{F}-impl-super-Keep-for-{k}', k, 'size_at', ('size', 'write', 'read')))
            proof += f'from Rattle.ssz.specs.Presets use {F}_{k}_with, {F}_{k}_is\n'
            if 'crate.proofs.Contracts' not in proof:
                proof += 'use Rattle.ssz.crate.proofs.Contracts as P\nfrom std.Path use subst\n'
    for v in vectors:
        g = f'cached-{F}-impl-super-Keep-for-Vec-{v[1][1]}-root-returns'
        same = 'known.as_slice.ensures.value' + (', known.pick.ensures.value' if 'pick(' in num_rt(v[2]) else '')
        pf += (f'\npub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n'
               f'    let w = rw ({same}) at (rw (known.in-Ok.is) at known.checked_vector_size.ensures.value).0 in\n'
               f'    let b = known.plan_checked_vector-r.ensures.value in let top = rw ({same}) at b.2.1 in\n'
               '    (w, known.finish.ensures.value b.0 b.2.0 ∙ top)\n')
    if direct:
        proof += ('from Rattle.ssz.specs use progressive_of\nfrom std.Bool use true\nfrom Rattle.ssz.specs.Structs use grown_progressive\n'
                  'from Rattle.ssz.specs.StructsExotic use progressive_write\n')
    (ROOT / f'proofs/Cached{Fork}.antt').write_text(proof + '\n' + pf)
    return pf


# ---- unions and progressive types, from a description

def rt_schema(s):
    """A schema's runtime `Schema`, in a function with `minimal` in scope."""
    k = s[0]
    if k == 'none':
        return 'Schema::None'
    if k == 'uint':
        return {1: 'Schema::Uint8', 2: 'Schema::Uint16', 4: 'Schema::Uint32', 8: 'Schema::Uint64', 16: 'Schema::Uint128',
                32: 'Schema::Uint256'}[s[1]]
    if k == 'bool':
        return 'Schema::Bool'
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        c = {'byte_vector': 'ByteVector', 'byte_list': 'ByteList', 'bit_vector': 'BitVector', 'bit_list': 'BitList'}[k]
        return f'Schema::{c}({num_rt(s[1])})'
    if k in ('list_of', 'vector_of'):
        c = 'List' if k == 'list_of' else 'Vector'
        return f'Schema::{c}(Box::new({rt_schema(s[1])}), {num_rt(s[2])})'
    return f'schema_{s[1]}(minimal)'


def schema_fn(name):
    """The runtime schema of a described type, with its model as the contract."""
    t = SCHEMAS[name]
    if t[0] == 'container':
        body = f'Schema::Container(vec![{", ".join(rt_schema(f) for f in t[1])}])'
    elif t[0] == 'union':
        c = 'CompatibleUnion' if t[2] else 'Union'
        body = f'Schema::{c}(vec![{", ".join(f"({o[0]}, {rt_schema(o[2])})" for o in t[1])}])'
    else:
        body = f'Schema::Progressive(Box::new({rt_schema(t[1])}), vec![{", ".join("true" if b else "false" for b in t[2])}])'
    return (f'/// The runtime schema of `{name}`.\n#[total]\npub(crate) fn schema_{name}(minimal: bool) -> Schema\n'
            f'    ensures {{ result ≡ {SM}{F}_{name} minimal }}\n{{\n    {body}\n}}\n')


def reachable_exotic(fields):
    """The unions and progressive types inside these fields, at any depth."""
    out, todo = [], list(fields)
    while todo:
        f = todo.pop()
        if f[0] in ('list_of', 'vector_of', 'prog'):
            todo.append(f[1])
        elif f[0] == 'struct':
            if SCHEMAS[f[1]][0] != 'container' and f[1] not in out:
                out.append(f[1])
            todo.extend(parts(f[1]))
    return sorted(out)


def plain_at(name):
    """For a described family, a plain type's codec with the checked containers' contracts, so that a union or a
    progressive type calls every type it holds the same way."""
    S = f'{SM}{F}_{name} minimal'
    W = f'specs.write_value ({S}) self.now'
    w = fixed_size(('struct', name))
    return (f'impl {name} {{\n'
            f'    #[total]\n    pub(crate) fn size_at(&self, minimal: bool) -> Result<usize, Error>\n'
            f'        ensures {{ let w = {W} in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}\n'
            f'    {{\n        self.valid();\n        Ok({w})\n    }}\n\n'
            f'    #[total]\n    pub(crate) fn write_at(&self, minimal: bool, out: &mut Vec<u8>)\n'
            f'        requires {{ ({W}).0 }}\n        ensures {{ out.new ≡ out.old ++ ({W}).1 }}\n'
            f'    {{\n        self.write(out);\n    }}\n\n'
            f'    #[total]\n    pub(crate) fn read_at(bytes: &[u8], minimal: bool) -> Result<{name}, Error>\n'
            f'        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n'
            f'    {{\n        {name}::ssz_decode(bytes)\n    }}\n\n'
            f'    #[total]\n    pub(crate) fn root_at(&self, minimal: bool) -> Result<Root, Error>\n'
            f'        ensures {{ elim result [ Ok r ↦ r ≡ specs.root (specs.build_tree ({S}) self.now false []) | Err e ↦ (({W}).0 → ⊥) ] }}\n'
            f'    {{\n        Ok(self.hash_tree_root())\n    }}\n\n'
            f'    #[total]\n    pub(crate) fn plan_at(&self, minimal: bool, plan: &mut Plan) -> Ref\n'
            f'        requires {{ specs.Sound plan.old × ({W}).0 }}\n'
            f'        ensures {{ specs.Builds plan.old plan.new result (specs.root (specs.build_tree ({S}) self.now false [])) }}\n'
            f'    {{\n        self.plan(plan)\n    }}\n\n'
            f'    #[total]\n    pub(crate) fn native_at(&self)\n        ensures {{ specs.NativeValue self.now }}\n'
            f'    {{\n        self.valid();\n    }}\n}}\n')


def opt_plain(ty):
    """A union option of a basic type or a byte array: its codec goes through the opt_* adapters of `Fixed`."""
    return ty[0] != 'struct' and ty != ('none',)


def opt_model(ty, x):
    """An option's model, as a `Value`."""
    return model(ty, x) if opt_plain(ty) else x


def opt_call(ty, op):
    """The call that does `op` for a union option `x` of type `ty` (`rest` for a read)."""
    if opt_plain(ty):
        return {'size': 'opt_size(x)', 'write': 'opt_write(x, out)', 'read': f'opt_read::<{rust_type(ty)}>(rest)',
                'root': 'opt_root(x)', 'plan': 'opt_plan(x, plan)', 'native': 'opt_native(x)'}[op]
    return {'size': 'x.size_at(minimal)', 'write': 'x.write_at(minimal, out)', 'read': f'{rust_type(ty)}::read_at(rest, minimal)',
            'root': 'x.root_at(minimal)', 'plan': 'x.plan_at(minimal, plan)', 'native': 'x.native_at()'}[op]


def variant(name):
    return ''.join(w.capitalize() for w in name.split('_'))


def schema_call(name):
    """The function that builds a type's runtime schema."""
    if SM == 'Forks.':
        return f'crate::forks::{F}' + re.sub('([A-Z])', r'_\1', name).lower()
    return f'schema_{name}'


def exotic_type(name, variable_item, fixed_item=False):
    """A union, as an enum of its options, or a progressive type, as a newtype over the type inside it: the methods
    of a checked container, so that a container holding one treats it as any other."""
    t = SCHEMAS[name]
    direct = t[0] == 'pcontainer'
    pre = preset(('struct', name))
    S = schema_at(name, pre)
    P, X = param(), arg()
    rt = []
    W = lambda sch: f'specs.write_value ({sch}) self.now'
    if t[0] == 'union':
        sel = 'specs.compat_selected' if t[2] else 'specs.selected'
        vsel = 'CompatibleSelected' if t[2] else 'Selected'
        rt.append(f'#[derive(Clone, Debug, PartialEq)]\npub enum {name} {{')
        for tag, o, ty in t[1]:
            rt.append(f'    {variant(o)}({rust_type(ty)}),')
        rt.append('}\n')
        ghosts = ''.join(f'    ghost {variant(o)} = {{ λ x. {sel} {tag} {f"({opt_model(ty, 'x')})" if opt_plain(ty) else "x"} }};\n' for tag, o, ty in t[1])
        rt.append(f'impl core::marker::Model for {name} {{\n    ghost Value = {{ specs.Value }};\n{ghosts}}}\n')
    elif not direct:
        rt.append(f'#[derive(Clone, Debug, PartialEq)]\npub struct {name}(pub {rtype(t[1])});\n')
        rt.append(f'impl core::marker::Model for {name} {{\n    ghost Value = {{ specs.Value }};\n'
                  f'    ghost {name} = {{ λ x. {cmodel(t[1], "x")} }};\n}}\n')
    rt.append(f'impl {name} {{')
    # size_at
    rt.append(f'    /// The size of the value\'s SSZ bytes, if it writes.\n    #[total]\n    pub(crate) fn size_at{over()}(&self, {P}) -> Result<usize, Error>\n'
              f'        ensures {{ let w = {W(S)} in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{')
    if t[0] == 'union':
        rt.append('        let n = match self {')
        for tag, o, ty in t[1]:
            rt.append(f'            {name}::{variant(o)}(x) => match {opt_call(ty, "size")} {{ Ok(n) => n, Err(e) => return Err(e) }},')
        rt.append('        };\n        if n >= 4294967295 {\n            return Err(Error::Length);\n        }\n        Ok(n + 1)\n    }\n')
    else:
        c = (f'self.size_fields({X})',) if direct else (f'self.0.size_at({X})',) if t[1][0] == 'struct' else size_call(t[1], '0', None)
        rt.append(f'        {c[0]}\n    }}\n')
    # write_at
    rt.append(f'    /// Appends the value\'s SSZ bytes.\n    #[total]\n    pub(crate) fn write_at{over()}(&self, {P}, out: &mut Vec<u8>)\n'
              f'        requires {{ ({W(S)}).0 }}\n        ensures {{ out.new ≡ out.old ++ ({W(S)}).1 }}\n    {{')
    if t[0] == 'union':
        rt.append('        match self {')
        for tag, o, ty in t[1]:
            call = opt_call(ty, 'write')
            rt.append(f'            {name}::{variant(o)}(x) => {{\n                crate::append_bytes(out, &[{tag}]);\n                {call};\n            }}')
        rt.append('        }\n    }\n')
    else:
        c = f'self.write_fields({X}, out)' if direct else f'self.0.write_at({X}, out)' if t[1][0] == 'struct' else write_call(t[1], '0')[0]
        rt.append(f'        {c};\n    }}\n')
    # read_at
    rt.append(f'    /// The value whose SSZ bytes these are, if they are one.\n    #[total]\n    pub(crate) fn read_at{over()}(bytes: &[u8], {P}) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{')
    if t[0] == 'union':
        rt.append('        if bytes.len() > 4294967295 {\n            return Err(Error::Length);\n        }')
        rt.append('        let (tag, rest) = match bytes.split_first() { Some(p) => p, None => return Err(Error::Type) };')
        rt.append('        match *tag {')
        for tag, o, ty in t[1]:
            rt.append(f'            {tag} => match {opt_call(ty, "read")} {{ Ok(v) => Ok({name}::{variant(o)}(v)), Err(e) => Err(e) }},')
        rt.append('            _ => Err(Error::Type),\n        }\n    }\n')
    else:
        if direct:
            rt.append(f'        {name}::read_fields(bytes, {X})\n    }}\n')
        elif t[1][0] == 'struct':
            rt.append(f'        match {t[1][1]}::read_at(bytes, {X}) {{ Ok(v) => Ok({name}(v)), Err(e) => Err(e) }}\n    }}\n')
        else:
            rt.append(f'        match {read_call(t[1], "bytes")[0]} {{ Ok(v) => Ok({name}(v)), Err(e) => Err(e) }}\n    }}\n')
    # stream_at and pull_at
    if direct and streams(name):
        rt.append(f'''    /// `write_at`, with the buffer handed to the sink whenever it is full.
    #[total]
    pub(crate) fn stream_at{over_with("S: Sink")}(&self, {P}, out: &mut Vec<u8>, sink: &mut S)
        requires {{ ({W(S)}).0 }}
        ensures {{ S-Sink.seen sink.new ++ out.new ≡ (S-Sink.seen sink.old ++ out.old) ++ ({W(S)}).1 }}
    {{
        self.stream_fields({X}, out, sink);
    }}

{sink_method(S)}
{source_method(name, S)}
    #[total]
    pub(crate) fn pull_at{over_with("S: Source")}(source: &mut S, len: usize, {P}, buf: &mut Vec<u8>) -> Result<{name}, Error>
{pull_promise(S)}
{"        preset.good();" + chr(10) if WITH else ""}        {name}::pull_fields(source, len, {X}, buf)
    }}
''')
    # root_at and plan_at
    rt.append(f'    /// The hash tree root of the value, if it writes.\n    #[total]\n    pub(crate) fn root_at{over()}(&self, {P}) -> Result<Root, Error>\n'
              f'        ensures {{ elim result [ Ok r ↦ r ≡ specs.root (specs.build_tree ({S}) self.now false []) | Err e ↦ (({W(S)}).0 → ⊥) ] }}\n    {{')
    if t[0] == 'union':
        rt.append('        match self {')
        for tag, o, ty in t[1]:
            call = opt_call(ty, 'root')
            rt.append(f'            {name}::{variant(o)}(x) => match {call} {{ Ok(r) => Ok(pair(r, uint64_root({tag}))), Err(e) => Err(e) }},')
        rt.append('        }\n    }\n')
    elif direct:
        rt.append(f'        let n = match self.size_at({X}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
                  f'        let mut plan = start(n);\n        let r = self.plan_at({X}, &mut plan);\n'
                  '        Ok(finish(plan, r, crate::lanes::WIDE))\n    }\n')
    elif t[0] == 'alias':
        rt.append(f'        {root_call(t[1], "0")[0]}\n    }}\n')
    else:
        # The progressive tree, from the value's bytes: the packed hasher has it.
        rt.append(f'        self.native_at();\n'
                  f'        let n = match self.size_at(minimal) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
                  f'        let mut bytes = Vec::with_capacity(n);\n        self.write_at(minimal, &mut bytes);\n'
                  f'        let schema = {schema_call(name)}(minimal);\n'
                  f'        let packed = match schema.unpack(&bytes) {{ Ok(p) => p, Err(e) => return Err(e) }};\n'
                  f'        Ok(packed.hash_tree_root())\n    }}\n')
    if not direct:
        rt.append(f'    /// The value as a node in a plan of hashes, when it writes.\n    #[total]\n    pub(crate) fn plan_at{over()}(&self, {P}, plan: &mut Plan) -> Ref\n'
                  f'        requires {{ specs.Sound plan.old × ({W(S)}).0 }}\n'
                  f'        ensures {{ specs.Builds plan.old plan.new result (specs.root (specs.build_tree ({S}) self.now false [])) }}\n    {{')
        if t[0] == 'union':
            rt.append('        match self {')
            for tag, o, ty in t[1]:
                call = opt_call(ty, 'plan')
                rt.append(f'            {name}::{variant(o)}(x) => {{\n                let r = {call};\n                plan.mix(r, {tag})\n            }}')
            rt.append('        }\n    }\n')
        elif t[0] == 'alias':
            rt.append(f'        {plan_call(t[1], "0")[0]}\n    }}\n')
        else:
            rt.append('        match self.root_at(minimal) {\n            Ok(r) => plan.leaf(r),\n            Err(_) => plan.leaf([0; 32]),\n        }\n    }\n')
    # native_at
    if not direct:
        rt.append('    /// Nothing at run time: the value reads back as itself.\n    #[total]\n    pub(crate) fn native_at(&self)\n'
                  '        ensures { specs.NativeValue self.now }\n    {')
        if t[0] == 'union':
            rt.append('        match self {')
            for tag, o, ty in t[1]:
                rt.append(f'            {name}::{variant(o)}(x) => {opt_call(ty, "native")},')
            rt.append('        }\n    }\n')
        else:
            k = 'checked' if t[1][0] == 'struct' else kind(t[1])
            rt.append('        ' + {'fixed': 'self.0.valid();', 'list_basic': 'native_items(&self.0);', 'list_fixed': 'native_items(&self.0);',
                                    'vector_basic': 'native_items(&self.0);', 'vector_fixed': 'native_items(&self.0);',
                                    'list_var': 'native_var_items(&self.0);', 'txs': 'native_var_items(&self.0);',
                                    'list_checked': 'native_checked_items(&self.0);', 'bitlist': 'self.0.native();',
                                    'bitvector': 'self.0.native();', 'checked': 'self.0.native_at();', 'bytes': 'let _ = &self.0;'}[k] + '\n    }\n')
    # the public codec
    root_ = lambda x: (f'        let n = match self.size_at({x}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n        let mut plan = start(n);\n'
                       f'        let r = self.plan_at({x}, &mut plan);\n        Ok(finish(plan, r, crate::lanes::WIDE))\n' if direct else
                       f'        if let Err(e) = self.size_at({x}) {{ return Err(e); }}\n        self.root_at({x})\n')
    r_, p_ = public_codec(name, root_, len(plans(name)) > 1)
    rt.append(r_ + '}\n')
    if variable_item:
        rt.append(variable_impl(name))
    T = f'{F}_{name}'
    if WITH:
        L, T_, MG = f'{T}_with', f'{T}_with m' if pre else f'{T} false', 'm g'
        sp = (f'-- {name}\n\npub {L}_valid : (m : Numbers) (g : Good m) → Valid ({T_})\nunfolding replicate\n'
              f'{L}_valid m g = grind ({promised([("struct", name)])})\n')
    else:
        L, T_, MG = T, f'{T} m', 'm'
        sp = f'-- {name}\n\npub {T}_valid : (m : Bool) → Valid ({T} m)\nunfolding replicate\n{T}_valid false = grind\n{T}_valid true = grind\n'
    p = f'structs-{F}-impl-{name}'
    pf = []
    goal = lambda g, body: pf.append(f'pub {p}-{g} {{𝓁}} : needs.{p}-{g}-goal {{𝓁}}\n{p}-{g} known =\n{body}\n')
    if t[0] == 'union':
        opts = t[1]
        k = len(opts)
        arm = lambda j, n: 'inr (' * j + ('inl way' if j < n - 1 else 'way') + ')' * j
        nth = lambda base, j: base if j <= 1 else f'{base}-{j}'
        ss = 'choices [ ' + ', '.join(f'({tag}, {spec(ty, "m")})' for tag, o, ty in opts) + ' ]'
        wl, rl = ('compat_write', 'compat_read') if t[2] else ('union_write', 'union_read')
        # size_at: the option's size and the selector. One option is no branch: its value is the field of `self`.
        def by_option(body):
            if k == 1:
                tag, o, ty = opts[0]
                return '    let m = known.args.minimal in let way = known in\n' + body(0, tag, o, ty, 'fields_of-self', None)
            arms = [f'      {arm(j, k)} ↦\n' + body(j, tag, o, ty, f'in-{variant(o)}', 'way.n-is') for j, (tag, o, ty) in enumerate(opts)]
            return '    let m = known.args.minimal in\n    elim known.match-self.branch [\n' + '\n    |'.join(arms).replace('      ', '    ', 1) + ' ]'

        # The names Rattle gives each arm's calls: a callee's first call is bare, later ones take the arm's pattern; the
        # function's first `Ok` is bare, later ones name their callee.
        def arm_names(base, pattern):
            seen, oks, out = set(), Names(), []
            for j, (tag, o, ty) in enumerate(opts):
                b = base(ty)
                call = b if b not in seen else f'{b}-{pattern(tag, o)}'
                seen.add(b)
                out.append((call, b) + oks.ok(b))
            return out
        xm = lambda ty, f: f'({model_antt(ty, f)})' if opt_plain(ty) else f
        sizes = arm_names(lambda ty: 'opt_size' if opt_plain(ty) else 'size_at', lambda tag, o: f'in-{variant(o)}')

        def size_body(j, tag, o, ty, fn, nis):
            os_ = spec(ty, 'm')
            call, _, okn, _ = sizes[j]
            n = 'known.match-self.n' if nis else f'known.{okn}.field-0'
            return (f'        let x = {xm(ty, f"way.{fn}.field-0")} in let u = {wl} ({ss}) {tag} ({os_}) x (grind) in\n'
                    f'        let e = rw way.{okn}.is at way.{call}.ensures.value in\n'
                    f'        let len : {n} ≡ length (write_value ({os_}) x).1 = grind ({nis + ", " if nis else ""}e.1) in\n'
                    f'        rw (way.{fn}.is) (u.2 ({T}_valid m) e.0 (grind (len, known.if-n-ge4294967295.is)), grind (u.0, len))')
        goal('size_at-returns', by_option(size_body))

        # write_at: the selector, then the option
        writes = arm_names(lambda ty: 'opt_write' if opt_plain(ty) else 'write_at', lambda tag, o: f'in-{variant(o)}')

        def write_body(j, tag, o, ty, fn, nis):
            V, os_ = variant(o), spec(ty, 'm')
            app = 'append_bytes' if j == 0 else f'append_bytes-in-{V}'
            wr = writes[j][0]
            return (f'        let x = {xm(ty, f"way.{fn}.field-0")} in let u = {wl} ({ss}) {tag} ({os_}) x (grind) in\n'
                    f'        rw (way.{fn}.is, u.0) (way.{wr}.ensures.value ∙ ap (λ b. b ++ (write_value ({os_}) x).1) way.{app}.ensures.value ∙\n'
                    f'            append_assoc known.args.out.old [ {tag} ] (write_value ({os_}) x).1)')
        goal('write_at-returns', by_option(write_body))
        # read_at: the selector picks the option that reads the rest
        reads = arm_names(lambda ty: 'opt_read' if opt_plain(ty) else 'read_at', lambda tag, o: f'in_{tag}')
        arms = []
        for j, (tag, o, ty) in enumerate(opts):
            os_ = spec(ty, 'm')
            call, _, okn, errn = reads[j]
            arms.append(f'      {arm(j, k + 1)} ↦\n'
                        f'        let u = {rl} ({ss}) tag ({os_}) rest (grind (way.in_{tag}.is)) in\n'
                        f'        rw (way.value-is) (elim way.match-{call}.branch [\n'
                        f'          inl w2 ↦ let e = rw w2.{okn}.is at way.{call}.ensures.value in\n'
                        f'            rw (w2.value-is) (u.2 ({T}_valid m) small e.0, grind (u.0, e.1, way.in_{tag}.is))\n'
                        f'        | inr w2 ↦ let bad = rw w2.{errn}.is at way.{call}.ensures.value in rw (w2.value-is) (λ ok. bad (u.1 ok)) ])')
        arms.append(f'      {arm(k, k + 1)} ↦\n'
                    f'        rw (way.value-is) (union_read_none ({ss}) tag rest (grind (way.in_default.is))).{1 if t[2] else 0}')
        goal('read_at-returns', '    let m = known.args.minimal in\n'
             '    let tag = known.in-Some.field-0.0.now in let rest = known.in-Some.field-0.1.now in\n'
             '    let cons : known.args.bytes.now ≡ tag ∷ rest = grind (known.split_first.ensures.value, known.in-Some.is) in\n'
             '    let small : length (tag ∷ rest) < 2 ^ 32 = grind (cons, known.len.ensures.value, known.if-len-gt4294967295.is) in\n'
             '    rw (cons) (elim known.match-tag.branch [\n' + '\n    |'.join(arms).replace('      ', '    ', 1) + ' ])')
    elif t[0] == 'alias':
        # Its items number what the preset asks for, since it writes.
        item, count = t[1][1], num_sp(t[1][2], 'm')
        lam = f'(λ x. {model_antt(item, "x")})'
        of = picks_in(num_rt(t[1][2]))[0]
        goal('plan_at-plan_basic_vector-requires', '    let s = known.fields_of-self in ' + f'let m = {at_known()} in\n'
             f'    let c = write_vector_count ({spec(item)}) {count} (map {lam} s.field-0) (rw (s.is) at known.requires.1) in\n'
             f'    (known.requires.0, refl, grind, grind only (c.0, length-map s.field-0 {lam}, known.deref.ensures.value, known.{of}.ensures.value))')
    elif not direct:
        sp += (f'\npub {T}_native : (m : Bool) → NativeSchema ({T} m) × Packable ({T} m)\n'
               f'{T}_native false = (grind, grind)\n{T}_native true = (grind, grind)\n')
        head = ('    let m = known.args.minimal in let v = known.args.self.now in let ns = ' + f'{T}_native m in\n'
                '    let e = rw known.in-Ok.is at known.size_at.ensures.value in\n'
                f'    let rt = typed_round_trip ({T} m) ns.0 v known.native_at.ensures.value e.0 in\n'
                f'    let b_eq : known.deref.result.now ≡ (write_value ({T} m) v).1 =\n'
                '        grind (known.deref.ensures.value, known.write_at.ensures.value, known.with_capacity-bytes.ensures.value) in\n'
                f'    let sc = known.{schema_call(name).split("::")[-1]}-schema.ensures.value in\n')
        if width(('struct', name)) is None or not plain(t[1]):
            goal('root_at-returns-in-Err-2', head +
                 '    let bad = rw known.in-Err-unpack.is at known.unpack.ensures.value in\n'
                 '    let bad0 = rw (sc, b_eq) at bad.0 in\n    λ ok. bad0 ns.1 rt.0')
        goal('root_at-returns', head +
             '    let u = rw known.in-Ok-unpack.is at known.unpack.ensures.value in\n'
             '    let h = known.hash_tree_root.ensures.value in\n'
             f'    let kind : known.in-Ok-unpack.field-0.kind ≡ {T} m = grind (u.1, sc) in\n'
             f'    let wire : known.in-Ok-unpack.field-0.wire ≡ (write_value ({T} m) v).1 = grind (u.2, b_eq) in\n'
             f'    let h2 : known.hash_tree_root.result ≡ root (build_tree ({T} m) (read_value ({T} m) (write_value ({T} m) v).1).1 false []) = rw (kind, wire) at h.3 in\n'
             f'    h2 ∙ ap (λ x. root (build_tree ({T} m) x false [])) rt.1')
    if direct and streams(name):
        pf.append(sink_proof(p, T_))
        inner_s = (f'{T}Fields_with m' if pre else f'{T}Fields false') if WITH else f'{T}Fields m'
        pf.append(f'pub {p}-pull_at-returns {{𝓁}} : needs.{p}-pull_at-returns-goal {{𝓁}}\n{p}-pull_at-returns generics known =\n'
                  f'    let m = {at_known()} in{" let g = known.good.ensures.value in" if WITH else ""}\n'
                  f'    P.pulls_progressive ({inner_s}) [ {", ".join(["true"] * len(t[1]))} ] ({L}_valid {MG}) known.args.len '
                  '(generics.S-Source.rest known.args.source.old) (generics.S-Source.rest known.args.source.new) known.pull_fields.result known.pull_fields.ensures.value\n')
    if p_:
        pf.append(p_)
    if variable_item and WITH:
        pf.append(variable_proof(name))
    elif variable_item:
        q = f'structs-{F}-impl-Variable-for-{name}-facts-returns'
        pf.append(f'pub {q} {{𝓁}} : needs.{q}-goal {{𝓁}}\n{q} known =\n    (grind, {T}_valid known.args.minimal, grind, grind)\n')
    if fixed_item:
        # A progressive container of one width, as an item of lists and vectors: its width and size are its container's.
        inner = None if direct else t[1]
        wd = width(('struct', name))
        hint = f'{F}_{snake(name)}_width'
        mask = '[]' if t[0] == 'alias' or not t[2] else '[ ' + ', '.join('true' if b else 'false' for b in t[2]) + ' ]'
        if direct:
            size_body = (f'        let _ = &self.{FIELDS[name][0]};\n        match self.size_fields({X}) {{\n'
                         '            Ok(n) => return Ok(n),\n            Err(e) => return Err(e),\n        }')
        elif t[0] == 'alias':
            size_body = f'        check_items(&self.0);\n        match {size_call(t[1], "0", None)[0]} {{\n            Ok(n) => return Ok(n),\n            Err(e) => return Err(e),\n        }}'
        elif plain(inner):
            size_body = f'        let _ = &self.0;\n        self.0.valid();\n        Ok({num_rt(wd)})'
        else:
            size_body = '        let _ = &self.0;\n        match self.0.size(minimal) {\n            Ok(n) => Ok(n),\n            Err(e) => Err(e),\n        }'
        rt.append(checked_impl(name, wd, size_body, hint))
        if WITH:
            sp += ('\n' + checked_lemma(name, wd) + f'\npub {L}_fixed : (m : Numbers) (g : Good m) → (fixed ({T_}) ≡ some {num_sp(wd, "m")}) × Valid ({T_}) × (basic ({T_}) ≡ false)\n'
                   f'{L}_fixed m g = (grind, {L}_valid m g, grind)\n')
        else:
            sp += (f'\npub {T}_fixed : (m : Bool) → (fixed ({T} m) ≡ some (cond m {wd[0]} {wd[1]})) × Valid ({T} m) × (basic ({T} m) ≡ false)\n'
                   f'{T}_fixed false = (grind, {T}_valid false, grind)\n{T}_fixed true = (grind, {T}_valid true, grind)\n')
        q, sizes = checked_goal(name), []
        if direct:
            # The container inside gives the size: its fields write at their widths.
            mv = ' '.join('(' + cmodel(f, f's.{an(x)}').replace('specs.', '') + ')' for f, x in zip(t[1], FIELDS[name]))
            L_ = f'{T}Fields_with' if WITH else f'{T}Fields'
            inner_ = L_ + ' m' if pre or not WITH else f'{T}Fields false'
            pos, args = 0, []
            for f in t[1]:
                args += [f'u.{pos}', f'u.{pos + 1}']
                pos += 2
            for arm, body in (('Ok', f'    let u = {L_}_unwrite {MG} {mv} e.0 in let w = {L_}_write {MG} {mv} {" ".join(args)} u.{pos} in\n'
                                     f'    rw (s.is) (pw.2 ({L}_valid {MG}) e.0, grind (pw.0, e.1), e.1 ∙ w.2)\n'),
                              ('Err', '    rw (s.is) (λ ok. e (pw.1 ok))\n')):
                sizes.append(f'pub {q}-size-returns-in-{arm} {{𝓁}} : needs.{q}-size-returns-in-{arm}-goal {{𝓁}}\n{q}-size-returns-in-{arm} known =\n'
                          '    let s = known.fields_of-self in @M@\n'
                          f'    let e = rw (s.is) at (rw known.in-{arm}.is at known.size_fields.ensures.value) in\n'
                          f'    let pw = progressive_write ({inner_}) {mask} (sequence (values [ {", ".join(cmodel(f, f"s.{an(x)}").replace("specs.", "") for f, x in zip(t[1], FIELDS[name]))} ])) in\n' + body)
        elif t[0] == 'alias':
            item, count, of = t[1][1], num_sp(t[1][2], 'm'), picks_in(num_rt(t[1][2]))[0]
            vs = f'(map (λ x. {model_antt(item, "x")}) s.field-0)'
            sizes.append(f'pub {q}-size-returns-in-Ok {{𝓁}} : needs.{q}-size-returns-in-Ok-goal {{𝓁}}\n{q}-size-returns-in-Ok known =\n'
                      '    let s = known.fields_of-self in @M@\n'
                      f'    let e = rw (known.deref-2.ensures.value, known.{of}.ensures.value) at (rw known.in-Ok.is at known.vector_size.ensures.value) in\n'
                      '    let c = rw (known.deref.ensures.value) at known.check_items.ensures.value in\n'
                      f'    let wide = vector_wide ({spec(item)}) {count} {fixed_size(item)} {vs} refl c.1 e.0 in\n'
                      '    rw (s.is) (e.0, e.1, e.1 ∙ grind (wide))\n')
        elif plain(inner):
            pw = f'progressive_write ({spec(inner, "m")}) {mask} x'
            sizes.append(f'pub {q}-size-returns {{𝓁}} : needs.{q}-size-returns-goal {{𝓁}}\n{q}-size-returns known =\n'
                      '    @M@ let s = known.fields_of-self in let x = s.field-0 in\n'
                      f'    let v = known.valid.ensures.value in let pw = {pw} in\n'
                      f'    rw (s.is) (pw.2 ({L}_valid {MG}) v.0, grind (pw.0, v.1), grind)\n')
        else:
            pw = f'progressive_write ({spec(inner, "m")}) {mask} x'
            sizes.append(f'pub {q}-size-returns {{𝓁}} : needs.{q}-size-returns-goal {{𝓁}}\n{q}-size-returns known =\n'
                      '    @M@ let s = known.fields_of-self in let x = s.field-0 in let pw = ' + pw + ' in\n'
                      '    elim known.match-size.branch [\n'
                      '      inl way ↦ let e = rw way.in-Ok.is at known.size.ensures.value in\n'
                      f'        rw (s.is, way.value-is) (pw.2 ({L}_valid {MG}) e.0, grind (pw.0, e.1), e.2)\n'
                      '    | inr way ↦ let bad = rw way.in-Err.is at known.size.ensures.value in\n'
                      '        rw (s.is, way.value-is) (λ ok. bad (pw.1 ok)) ]\n')
        pf.append(checked_proof(name, wd, L, MG, '\n'.join(sizes), hint))
    return '\n'.join(rt), sp, known_preset('\n'.join(pf))


RT_HEAD = '''#![dialect(Rust)]

//! Generated by tools/structs.py from the {Fork} schemas of specs/{schema_file}. Do not edit.

ghost {{ from std.List use map }};
ghost {{ from std.Bool use cond }};
{forks_use}
use crate::{{Error, Root, Schema, Value}};
use crate::packed::hash::{{Plan, Ref, start, finish}};
use super::{{Rowed, plan_rows, plan_list, plan_vector, plan_basic_list, plan_basic_vector, plan_bytelist, plan_var_list, plan_checked_list}};
use super::{{Fixed, Variable, Checked, Bitlist, Bitvector, Transaction, DepositProof, U256, bytes_value, merkle, pick}};
use super::{{write_list_bytes, write_vector_bytes, write_list_u8, read_list_bytes, read_vector_bytes}};
use super::{{list_size, write_list, read_list, list_root, basic_list_root, vector_size, write_vector, read_vector, vector_root, basic_vector_root}};
use super::{{var_list_size, write_var_list, read_var_list, var_list_root, bytelist_size, write_bytelist, read_bytelist, bytelist_root}};
use super::{{checked_list_size, write_checked_list, read_checked_list, checked_list_root, native_checked_items}};
use super::{{native_items, native_var_items}};
use super::flow::{{HOLD, Sink, Source, spill, flush, piece, gaps, stream_list, stream_var_list, pull_list, pull_var_list}};
ghost {{ use Rattle.ssz.specs.Flow }};
'''

PROGRESSIVE_HEAD = '''use super::{progressive_list_size, progressive_write_list, progressive_read_list, progressive_write_list_bytes, progressive_read_list_bytes};
use super::{progressive_write_list_u8, progressive_read_list_u8, progressive_var_list_size, progressive_write_var_list, progressive_read_var_list};
use super::{progressive_checked_list_size, progressive_write_checked_list, progressive_read_checked_list, ProgressiveBytes};
use super::{progressive_plan_list, progressive_plan_rows, progressive_plan_basic_list, progressive_plan_bytelist, progressive_plan_var_list};
use super::{progressive_plan_checked_list, progressive_plan_list_u8};
use super::{progressive_bytelist_size, progressive_write_bytelist, progressive_read_bytelist, check_items};
use super::{checked_vector_size, write_checked_vector, read_checked_vector, checked_vector_root, plan_checked_vector};
use super::flow::{progressive_stream_list, progressive_stream_var_list, progressive_pull_list, progressive_pull_var_list};
'''

SPEC_HEAD = '''-- Generated by tools/structs.py from the {Fork} schemas in {schema_file}. Do not edit.

from Prim.Native.Nat use ℕ, zero, suc, ◌<◌, ◌+◌, ◌^◌
from std.List use List, [], ◌∷◌, ◌++◌, append_assoc, append-nil
from std.Bool use Bool, false, true, cond
from std.Path use ◌≡◌, refl, ap, sym, ◌∙◌
from std.Logic use ◌↔◌
from native.List use length, length-append, replicate, drop_of_length-le
from package.Rattle.ssz.specs use Schema, Value, write_value, read_value, build_tree, root, sequence, values
from package.Rattle.ssz.specs use unsigned, byte_vector, byte_list, bit_vector, bit_list, boolean, list_of, vector_of
from package.Rattle.ssz.specs.Structs use write_struct_ok, write_struct_wire, read_struct_at, struct_parts_of, struct_tree, tree_roots, merkle_roots, field_reads
from package.Rattle.ssz.specs.Structs use read_struct_ok, write_struct_parts
from package.Rattle.ssz.specs use little_endian, encoded_length, parse_fields, widths, AcceptFields, Bytes, Fits, head_size, accepted_fields, fits_count
from package.Rattle.ssz.specs use NativeSchema, Packable, fixed, Valid, basic
from std.Option use some, none
from std.Path use subst, ap₂
from package.Rattle.ssz.{spec_module} use {imports}
'''

PROOF_HEAD = '''-- Generated by tools/structs.py. Do not edit.

from RattleGenerated.Prelude use ThisTarget
mod Structs{Fork} ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
from Prim.Native.Nat use ℕ
from std.List use append_assoc, ◌++◌, [], ◌∷◌
from std.Path use ◌≡◌, ap, ◌∙◌
from std.Bool use false, cond
from std.List use map
from native.Nat use mod-eq_of_lt
from std.Logic use inl, inr
from std.Path use refl, sym
from native.List use length-map, length-eq-zero_iff
from Rattle.ssz.specs use AcceptFields, parse_fields, widths, head_size, split
from native.List use drop
from std.Path use subst
from Rattle.ssz.specs.Header use at_fixed, at_offset, part_fixed, part_offset, header_table, header_accepts, header_parts, elements_step, elements_end, Heads, Parts, at_end, part_end
from std.Option use some, none
from Rattle.ssz.specs.StructsBits use bytes_of_items
from Rattle.ssz.specs use typed_round_trip, root, build_tree
from Prim.Native.Nat use ◌^◌, ◌<◌, ◌+◌
from native.List use length
use Rattle.ssz.crate.needs as needs
from Rattle.ssz.specs use read_value, write_value, number, octets, truth, unsigned, byte_vector, boolean, bits_value
from Rattle.ssz.specs use sequence, values, little_endian, byte_list, bit_list, bit_vector, list_of, vector_of
from Rattle.ssz.{spec_module} use {imports}
from Rattle.ssz.specs.Structs use split_cat, split_len, grown_start, grown_step, grown_struct, field_trees
from Rattle.ssz.specs.StructsList use write_list_count, write_vector_count
from Rattle.ssz.specs.Structs{Fork} use {lemmas}
use Rattle.ssz.specs.Flow as F
use Rattle.ssz.crate.proofs.Contracts as P
from std.List use append-nil
from native.List use take, length-take_of_le
from Prim.Native.Nat use ◌≤◌
'''


def configure(fork):
    """Point the generator at one fork's schemas, or at the types of a description in tools/structs/."""
    global F, SM, SCHEMAS
    F = fork
    FIELDS.clear()
    SHARED.clear()
    if (ROOT / f'tools/structs/{fork}.ssz').exists():
        SM = f'{fork.capitalize()}Types.'
        SCHEMAS, names = read_description(ROOT / f'tools/structs/{fork}.ssz')
        FIELDS.update(names)
        return
    SM = 'specs.' if fork == 'deneb' else 'Forks.'
    SCHEMAS, names = parse_schemas()
    if fork in OLD:
        shared, shared_names = share(fork)
        F, SM = fork, 'Forks.'
        SCHEMAS, names = parse_schemas()
        SHARED.update(shared)
        SCHEMAS = shared | SCHEMAS
        FIELDS.clear()
        names |= shared_names
    FIELDS.update(names)


# ---- descriptions: any containers, unions and progressive types
#
# A description lists named types, each a header line and then one indented line per field or option:
#
#     container Point                 # a container: `name: type` per field
#         x: uint64
#     union Shape                     # a union (`compatible_union` for EIP-7495's): `tag name: Type` per option
#         1 point: Point
#     progressive Path: list(Point, 1024)        # a progressive list, a newtype over its items
#     progressive Record: RecordBody [1, 0, 1]   # a progressive container: a container type and its active fields
#
# Types: uint8, uint16, uint32, uint64, uint128, uint256, bool, bytesN, bytelist(N), bitvector(N), bitlist(N), list(T, N), vector(T, N), or a
# declared name. A number N may be `a|b`: a in the minimal preset, b in mainnet.

def read_description(path):
    schemas, names, current = {}, {}, None
    for raw in path.read_text().splitlines():
        line = raw.split('#')[0].rstrip()
        if not line.strip():
            continue
        if not line[0].isspace():
            word, rest = line.split(None, 1)
            if word == 'progressive':
                name, inner = [x.strip() for x in rest.split(':', 1)]
                mask = re.search(r'\[([^\]]*)\]\s*$', inner)
                if mask:
                    inner = inner[:mask.start()].strip()
                    bits = [b.strip() == '1' for b in mask.group(1).split(',')]
                else:
                    bits = []
                schemas[name] = ('progressive', description_type(inner), bits)
                current = None
                continue
            assert word in ('container', 'union', 'compatible_union'), line
            current = rest.strip()
            schemas[current] = ('container', []) if word == 'container' else ('union', [], word == 'compatible_union')
            names[current] = []
            continue
        kind_, fields = schemas[current][0], schemas[current][1]
        if kind_ == 'container':
            name, t = [x.strip() for x in line.split(':', 1)]
            fields.append(description_type(t))
            names[current].append(name)
        else:
            head, t = [x.strip() for x in line.split(':', 1)]
            tag, name = head.split()
            fields.append((int(tag), name, description_type(t)))
            names[current].append(name)
    for name, t in schemas.items():
        if t[0] == 'union':
            check_union(name, t[1], t[2], schemas)
    return schemas, names


def check_union(name, options, compatible, schemas):
    """Refuse the unions the model refuses (`Valid` in specs/Lib.antt), saying why. EthLib models only EIP-7495
    compatible unions, and refuses the same ones: no options, a selector outside 1..127, or one used twice."""
    kind_ = 'compatible_union' if compatible else 'union'
    assert options, f'{name}: a {kind_} needs an option'
    tags = [o[0] for o in options]
    assert len(set(tags)) == len(tags), f'{name}: selector {[x for x in tags if tags.count(x) > 1][0]} is used twice'
    for i, (tag, o, ty) in enumerate(options):
        if ty == ('none',):
            assert not compatible, (f'{name}: an EIP-7495 compatible union has no None option (EthLib refuses it, '
                                    'and so does the model: selectors are 1..127)')
            assert tag == 0 and i == 0, f'{name}: None must be the first option, at selector 0'
            assert len(options) > 1, f'{name}: a union of only None is not valid SSZ'
        else:
            if compatible:
                assert 0 < tag < 128, f'{name}: option {o} has selector {tag}; a compatible union takes 1..127 (EIP-7495, EthLib)'
            else:
                assert tag < 128, f'{name}: option {o} has selector {tag}; selectors go up to 127'
                assert tag != 0 or i == 0, f'{name}: selector 0 is the first option\'s (the selector is the option\'s index)'
            assert ty[0] != 'struct' or ty[1] in schemas, f'{name}: option {o} is not a declared type'
            assert ty[0] in ('struct', 'uint', 'bool') or (ty[0] == 'byte_vector' and ty[1][0] == ty[1][1]), \
                f'{name}: option {o} must be a declared type, a basic type, a byte array or none'


def description_type(t):
    t = t.strip()
    num = lambda x: tuple(int(v) for v in x.split('|')) if '|' in x else (int(x), int(x))
    m = re.fullmatch(r'(\w+)\((.*)\)', t)
    if m:
        f, args = m.group(1), m.group(2)
        if f in ('list', 'vector'):
            item, n = args.rsplit(',', 1)
            return (f + '_of', description_type(item), num(n.strip()))
        return ({'bytelist': 'byte_list', 'bitvector': 'bit_vector', 'bitlist': 'bit_list'}[f], num(args.strip()))
    if t in ('uint8', 'uint16', 'uint32', 'uint64', 'uint128', 'uint256'):
        return ('uint', int(t[4:]) // 8)
    if t == 'bool':
        return ('bool',)
    if t == 'none':
        return ('none',)
    if re.fullmatch(r'bytes\d+', t):
        assert 0 < int(t[5:]) < 2 ** 32, t
        return ('byte_vector', num(t[5:]))
    return ('struct', t)


def schema_text(name):
    """A described type's schema, as AnTT."""
    t = SCHEMAS[name]
    if t[0] == 'container':
        return f'container (members [ {", ".join(spec(f, "minimal") for f in t[1])} ])'
    if t[0] == 'union':
        options = ', '.join(f'({o[0]}, {spec(o[2], "minimal")})' for o in t[1])
        return f'{"compatible_union" if t[2] else "union_of"} (choices [ {options} ])'
    mask = '[ ' + ', '.join('true' if b else 'false' for b in t[2]) + ' ]' if t[2] else '[]'
    return f'progressive_of ({spec(t[1], "minimal")}) {mask}'


TYPES_HEAD = '''-- Generated by tools/structs.py from tools/structs/{family}.ssz. Do not edit.
from package.Rattle.ssz.specs use Schema, boolean, unsigned, byte_vector, byte_list,
    bit_vector, bit_list, vector_of, list_of, container, members, union_of, compatible_union, choices, progressive_of,
    none_option
from std.Bool use Bool, cond, true, false
from std.List use [], ◌∷◌
'''


def packed_root(name):
    """The function that builds the runtime schema of a type whose root goes through the packed hasher."""
    if F == 'deneb':
        return {'SignedBeaconBlock': 'crate::deneb::block', 'BeaconBlock': 'crate::deneb::message', 'BeaconState': 'crate::deneb::state'}[name]
    return f'crate::forks::{F}_' + {'SignedBeaconBlock': 'signed_beacon_block', 'BeaconBlock': 'beacon_block', 'BeaconState': 'beacon_state'}[name]


PASSING = '''from std.Path use subst
from Rattle.ssz.specs.Presets use Good
from Rattle.ssz.specs use fixed, Valid, basic
'''
PRESET_RT_HEAD = '''use crate::preset::Preset;
use super::widths::{Known, Sizes};
ghost { use Rattle.ssz.specs.Presets };
'''


def generate(fork):
    """Write a fork's or a description's modules. A fork's types are over a `Preset`."""
    global WITH
    configure(fork)
    WITH = SM in ('specs.', 'Forks.')
    order = [t for t in SCHEMAS if t not in SHARED]
    plain_types = [t for t in order if plain(('struct', t))]
    checked = [t for t in order if t not in plain_types and SCHEMAS[t][0] in ('container', 'pcontainer')]
    items = set()
    fixed_items = set()
    for t in order:
        for f in map(inside, parts(t)):
            if f[0] in ('list_of', 'vector_of') and f[1][0] == 'struct' and not plain(f[1]):
                (fixed_items if width(f[1]) is not None else items).add(f[1][1])
    for t in list(fixed_items):
        if SCHEMAS[t][0] == 'progressive':
            inner = SCHEMAS[t][1]
            assert inner[0] == 'struct' and SCHEMAS[inner[1]][0] == 'container', \
                f'{t}: a list item of fixed width must be a progressive container'
            if not plain(inner):
                fixed_items.add(inner[1])
    PACKED_ROOT.clear()
    PACKED_ROOT.update({t: packed_root(t) for t in ('SignedBeaconBlock', 'BeaconBlock', 'BeaconState') if t in SCHEMAS})
    rts, sps, pfs = [], [], []
    for name in plain_types:
        r, s, p = plain_type(name)
        rts.append(r)
        sps.append(s)
        pfs.append(p)
    for name in checked:
        r, s, p = checked_type(name, name in items, name in fixed_items)
        rts.append(r)
        sps.append(s)
        pfs.append(p)
    exotic = [t for t in order if SCHEMAS[t][0] != 'container']
    fields_of = [f'{t}Fields' for t in order if SCHEMAS[t][0] == 'pcontainer']
    for name in exotic:
        r, s, p = exotic_type(name, name in items, name in fixed_items)
        if name in checked:
            # A progressive container's struct has one impl block.
            at = len(plain_types) + checked.index(name)
            r = rts[at].rstrip()[:-1] + r.removeprefix(f'impl {name} {{\n')
            rts[at] = r
        else:
            rts.append(r)
        sps.insert(len(plain_types), s)
        pfs.append(p)
    if SM not in ('specs.', 'Forks.'):
        rts.extend(plain_at(t) for t in plain_types)
        rts.extend(schema_fn(t) for t in order)
    Fork = fork.capitalize()
    schema_file = 'Lib.antt' if fork == 'deneb' else 'Forks.antt'
    spec_module = 'specs' if fork == 'deneb' else 'specs.Forks'
    forks_use = '' if fork == 'deneb' else 'ghost { use Rattle.ssz.specs.Forks };\n'
    if SM != 'specs.' and SM != 'Forks.':
        schema_file = f'{Fork}Types.antt'
        spec_module = f'specs.{Fork}Types'
        forks_use = f'ghost {{ use Rattle.ssz.specs.{Fork}Types }};\n'
        (ROOT / f'specs/{schema_file}').write_text(TYPES_HEAD.format(family=fork) + ''.join(
            f'\nabbrev pub {F}_{t} : Bool → Schema\n{F}_{t} minimal = {schema_text(t)}\n' for t in SCHEMAS))
    head = RT_HEAD.format(Fork=Fork, schema_file=schema_file, forks_use=forks_use)
    if SM not in ('specs.', 'Forks.'):
        head = head.replace(f'the {Fork} schemas of specs/{schema_file}', f'tools/structs/{fork}.ssz') + 'use crate::sha256::pair;\nuse super::{uint64_root, NoneValue};\nuse super::{checked_vector_size, write_checked_vector, read_checked_vector, checked_vector_root, plan_checked_vector};\nuse super::{opt_size, opt_write, opt_read, opt_root, opt_plan, opt_native};\n'
    if fields_of:
        head += PROGRESSIVE_HEAD
    if SHARED:
        head += f'pub use super::deneb::{{{", ".join(SHARED)}}};\n'
    if WITH:
        head += PRESET_RT_HEAD
    if fork in STATES:
        head += 'use crate::cached::threads::{self, Pool};\nuse crate::packed::hash::part;\n'
    (ROOT / f'src/structs/{fork}.rt').write_text(head + '\n' + '\n'.join(rts))
    imports = ', '.join(f'{F}_{t}' for t in plain_types + checked + [t for t in exotic if t not in checked] + fields_of)
    kept = ''
    if fork in STATES:
        # The states of src/cached/ take `minimal`, so their proofs use the state's lemmas in that form.
        WITH = False
        sps.append(checked_type('BeaconState', False)[1])
        sps[:0] = [exotic_type(t, t in items, t in fixed_items)[1] for t in exotic]
        kept = cached_state(fork)
        WITH = True
    sps = needed('\n'.join(sps), '\n'.join(rts + pfs) + kept)
    spec_head = SPEC_HEAD
    if WITH:
        with_ = {t for t in SCHEMAS if t not in SHARED and preset(('struct', t))}
        with_ |= {f'{t}Fields' for t in with_ if SCHEMAS[t][0] == 'pcontainer'}
        at = sorted([f'{F}_{t}_with' for t in with_] + [f'{owner(t)}_{t}_with' for t in SHARED if preset(('struct', t))])
        spec_head += f'from package.Rattle.ssz.specs.Presets use Numbers, Good, known, {", ".join([*FORMULAS, *at])}\nfrom Prim.Native.Nat use ◌*◌, ◌/◌, ◌-◌\n'
        laws = [f'{F}_{t}_is' for t in sorted(with_) if f'{F}_{t}_is' in '\n'.join(pfs)]
        preset_uses = (PASSING + f'use Rattle.ssz.specs.Presets as Presets\nfrom Rattle.ssz.specs.Presets use {", ".join([*FORMULAS, *at, *laws])}\n'
                       'from Prim.Native.Nat use ◌*◌, ◌/◌, ◌-◌\n')
    (ROOT / f'specs/Structs{Fork}.antt').write_text(spec_head.format(Fork=Fork, schema_file=schema_file, spec_module=spec_module, imports=imports) + shared_use('package.') +
        ('from package.Rattle.ssz.specs use progressive_of\n' if fields_of else '') + '\n' + sps)
    proofs = set(re.findall(r'[\w-]+', '\n'.join(pfs)))
    w_ = '_with' if WITH else ''
    lemmas = ', '.join(l for l in [f'{F}_{t}_{k}' for t in plain_types for k in ('write', 'wire', 'read', 'reject', 'root')] +
                       ([f'{F}_{t}_with_fixed' for t in checked if t in fixed_items] + [f'{F}_{t}_width{x}' for t in order if t in fixed_items for x in ('', '_with', '_good')] +
                        [f'{F}_{t}_with_valid' for t in checked if SCHEMAS[t][0] == 'container'] if WITH else []) +
                       [f'{F}_{t}{w_}_{k}' for t in checked + fields_of for k in ('write', 'unwrite', 'read', 'reject', 'fields', 'inline', 'count')] +
                       [f'{F}_{t}_native' for t in checked if t in PACKED_ROOT and SCHEMAS[t][0] == 'container'] +
                       [f'{F}_{t}_fixed' for t in checked if t in fixed_items] if l in proofs)
    proof_head = PROOF_HEAD.format(Fork=Fork, spec_module=spec_module, imports=imports, lemmas=lemmas) + shared_use('') + (preset_uses if WITH else '')
    if fields_of:
        proof_head += 'from Rattle.ssz.specs use progressive_of\nfrom Rattle.ssz.specs.Structs use grown_progressive\nfrom Rattle.ssz.specs.StructsList use vector_wide\n'
    if exotic:
        proof_head += (f'from Rattle.ssz.specs.Structs{Fork} use ' + ', '.join(f'{F}_{t}{w_}_valid' for t in exotic if t not in checked or f'{F}_{t}{w_}_valid' in proofs) +
                       ''.join(f', {F}_{t}{w_}_fixed' for t in exotic if t in fixed_items) +
                       ''.join(f', {F}_{t}_native' for t in exotic if SCHEMAS[t][0] == 'progressive') + '\n'
                       'from Rattle.ssz.specs.StructsExotic use union_write, compat_write, union_read, compat_read, union_read_none, progressive_write\n'
                       'from Rattle.ssz.specs use choices, none_option\nfrom std.Bool use true\n')
    (ROOT / f'proofs/Structs{Fork}.antt').write_text(proof_head + '\n' + '\n'.join(pfs))


# The bounds of specs/Presets.antt that are more than one name.
FORMULAS = re.findall(r'^unfoldable pub (\w+) :', (ROOT / 'specs/Presets.antt').read_text(), re.M)


def shared_use(package):
    """The import of the Deneb schemas that a fork shares."""
    return f'from {package}Rattle.ssz.specs use {", ".join("deneb_" + t for t in SHARED)}\n' if SHARED else ''


def needed(lemmas, users):
    """The lemmas, one to a paragraph, without those that neither `users` nor another lemma names."""
    paragraphs = lemmas.split('\n\n')
    while True:
        words = [set(re.findall(r'[\w-]+', p)) for p in paragraphs]
        count = Counter(w for ws in words for w in ws)
        count.update(set(re.findall(r'[\w-]+', users)))
        kept = [p for p in paragraphs if not (m := re.search(rf'^(?:abbrev )?(?:pub )?({F}_\w+) :', p, re.M)) or count[m[1]] > 1]
        if len(kept) == len(paragraphs):
            return lemmas
        paragraphs, lemmas = kept, '\n\n'.join(kept)


PACKED_ROOT = {}

# Types whose `pull_parts_at` drops so many values on a refusal that the compiler joins the refusals into one goal: how many
# there are at each join, the next of which lies in the last way of the one before, or None where `grind` answers it.
# Before those stands how many parts at offsets are read ahead of the first join.
LONG = {(f, 'BeaconState'): None for f in ('phase0', 'altair', 'bellatrix', 'capella', 'deneb', 'electra', 'fulu', 'gloas')} | {('examples', 'Scene'): (1, [2, 1, 1, 1, 1, 3, 11])}



def byte_widths():
    """Give every byte array width the consensus types or a description use a `Fixed` impl: the arguments of
    byte_vectors! in src/structs.rt. [u8; 32] has its own impl."""
    widths = {4, 20, 48, 96, 256, 2048, 131072}
    for f in (ROOT / 'tools/structs').glob('*.ssz'):
        schemas, _ = read_description(f)
        todo = [x for t in schemas.values() for x in (t[1] if t[0] == 'container' else
                                                     [o[2] for o in t[1]] if t[0] == 'union' else [t[1]])]
        while todo:
            x = todo.pop()
            if x[0] == 'byte_vector' and x[1][0] == x[1][1]:
                widths.add(x[1][0])
            elif x[0] in ('list_of', 'vector_of'):
                todo.append(x[1])
    widths.discard(32)
    path = ROOT / 'src/structs.rt'
    text = path.read_text()
    path.write_text(re.sub(r'^byte_vectors!\([0-9 ]*\);$', f'byte_vectors!({" ".join(map(str, sorted(widths)))});', text, flags=re.M))


# The forks whose states also come with lists that keep their hashes.
STATES = ('deneb', 'electra', 'fulu', 'gloas')
# The forks before Deneb: blocks and states, with every type that is Deneb's taken from there.
OLD = ('phase0', 'altair', 'bellatrix', 'capella')


def write_widths():
    """src/structs/widths.rt and proofs/Widths.antt: every number and width of a preset, for `Preset` and for `Known`."""
    specs = (ROOT / 'specs/Presets.antt').read_text()
    given = {k: dict(re.findall(r'(\w+) = (\d+)', re.search(rf'^{k}_numbers = record \{{(.*)\}}$', specs, re.M)[1])) for k in ('minimal', 'mainnet')}
    formula = dict(re.findall(r'^unfoldable pub \w+ : Numbers → ℕ\n(\w+) p = (.*)$', specs, re.M))

    def value(text, numbers):
        code = re.sub(r'\((\w+) m\)', lambda f: '(' + re.sub(r'\bp\.', 'm.', formula[f[1]]) + ')', text)
        return eval(re.sub(r'\bm\.(\w+)', lambda n: numbers[n[1]], code).replace('/', '//'))
    # Each method: its value at the preset `m`, and its code for a `Preset`.
    methods = {f: (f'm.{f}', f'Preset::{f}(self)') for f in given['mainnet']} | {f: (f'({f} m)', f'Preset::{f}(self)') for f in formula}
    for text, name in WIDTHS.items():
        code = re.sub(r'\((\w+) m\)', r'Preset::\1(self)', re.sub(r'\bm\.(\w+)', r'Preset::\1(self)', text))
        methods[name] = (text, code[1:-1] if code.startswith('(') and code.endswith(')') else code)
    says = lambda text, at: re.sub(r'\bm\b', at, re.sub(r'\((\w+) m\)', r'(Presets.\1 m)', text))
    out, of_preset, of_known, pf = [WIDTHS_HEAD], [], [], [WIDTHS_PROOFS]
    for name, (text, code) in methods.items():
        a, b = (value(text, given[k]) for k in ('minimal', 'mainnet'))
        out.append(f'    fn {name}(&self) -> usize\n        ensures {{ result ≡ {says(text, "(numbers self.now)")} }}\n    ;\n')
        good = 'Preset::good(self); ' if name in WIDTHS.values() else ''
        of_preset.append(f'    #[inline]\n    #[total]\n    fn {name}(&self) -> usize {{ {good}{code} }}\n')
        of_known.append(f'    #[inline]\n    #[total]\n    fn {name}(&self) -> usize {{ {a if a == b else f"super::pick(self.0, {a}, {b})"} }}\n')
        g = f'structs-widths-impl-Sizes-for-Known-{name}-returns'
        pf.append(f'{name}_known : (m : Bool) → cond m {a} {b} ≡ {says(text, "(Presets.known m)")}\nunfolding {" ".join(formula)}\n{name}_known false = refl\n{name}_known true = refl\n\n'
                  f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known = ' +
                  (f'cond_same known.args.self.now {a} ∙ {name}_known known.args.self.now\n' if a == b else f'rw (known.fields_of-self.is) (known.pick.ensures.value ∙ {name}_known known.fields_of-self.field-0)\n'))
    (ROOT / 'src/structs/widths.rt').write_text('\n'.join(out).rstrip() + '\n}\n\n' + OF_PRESET + '\n'.join(of_preset) + '}\n\n' + OF_KNOWN + '\n'.join(of_known) + '}\n')
    (ROOT / 'proofs/Widths.antt').write_text('\n'.join(pf))


WIDTHS_HEAD = '''#![dialect(Rust)]

//! The numbers of a preset, and the widths and fixed parts that follow from them, for the code of the native structs.
//! Generated by tools/structs.py. Do not edit.

ghost { use Rattle.ssz.specs.Presets };
ghost { from std.Bool use Bool };

use crate::preset::Preset;

/// What has the numbers of a preset. The structs' code is over any: with `Known` the compiler sees constants, and with a
/// `&Preset` it reads the numbers at run time. Passed by value, as `minimal` was.
pub trait Sizes: Copy {
    ghost numbers: { Self → Presets.Numbers };

    /// Nothing at run time: what every preset promises.
    fn good(&self)
        ensures { Presets.Good (numbers self.now) }
    ;
'''

OF_PRESET = '''impl<'a> Sizes for &'a Preset {
    ghost numbers = { λ p. p.now };

    #[inline]
    #[total]
    fn good(&self) { Preset::good(self) }

'''

OF_KNOWN = '''/// The minimal preset, or mainnet.
#[derive(Clone, Copy)]
pub struct Known(pub bool);

impl core::marker::Model for Known {
    ghost Value = { Bool };
    ghost Known = { λ minimal. minimal };
}

impl Sizes for Known {
    ghost numbers = { λ minimal. Presets.known minimal };

    #[inline]
    #[total]
    fn good(&self) { let _minimal = self.0; }

'''

WIDTHS_PROOFS = '''-- The numbers of the known presets, and what follows from them. Generated by tools/structs.py. Do not edit.
from RattleGenerated.Prelude use ThisTarget
mod Widths ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.ssz.crate.needs as needs
use Rattle.ssz.specs.Presets as Presets
from Prim.Native.Nat use ℕ, ◌+◌, ◌*◌, ◌/◌, ◌-◌
from std.Bool use Bool, false, true, cond
from std.Path use ◌≡◌, ◌∙◌, refl
from Rattle.ssz.specs.Presets use FORMULAS

cond_same : (m : Bool) (n : ℕ) → n ≡ cond m n n
cond_same false n = refl
cond_same true n = refl

good_known : (m : Bool) → Presets.Good (Presets.known m)
unfolding NAMES
good_known false = grind
good_known true = grind

pub structs-widths-impl-Sizes-for-Known-good-returns {𝓁} : needs.structs-widths-impl-Sizes-for-Known-good-returns-goal {𝓁}
structs-widths-impl-Sizes-for-Known-good-returns known = good_known known.args.self.now
'''.replace('FORMULAS', ', '.join(FORMULAS)).replace('NAMES', ' '.join(FORMULAS))


def main():
    byte_widths()
    described = sorted(f.stem for f in (ROOT / 'tools/structs').glob('*.ssz'))
    wanted = sys.argv[1:] or [*OLD, *STATES] + described
    if any(f not in described for f in wanted):
        # The forks share the methods of src/structs/widths.rt, so one is never written alone.
        wanted = [*OLD, *STATES] + [f for f in wanted if f in described]
    for fork in wanted:
        generate(fork)
    if wanted[0] in OLD:
        write_widths()


if __name__ == '__main__':
    main()
