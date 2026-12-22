"""Emit the Electra, Fulu and Gloas schemas and constructors from consensus-specs.

Usage:
    python3 tools/forks.py /path/to/consensus-specs --spec > specs/Forks.antt
    python3 tools/forks.py /path/to/consensus-specs --rust > src/forks.rt
    python3 tools/forks.py /path/to/consensus-specs --deneb   # the Deneb schemas, to compare with specs/Lib.antt

The checkout is consensus-specs v1.7.0, whose beacon-chain.md files give every type as a class: a container and its
fields, or a list, vector or bitfield and its LIMIT or LENGTH. A progressive list without a limit takes the largest
one a `usize` holds: specs/Progressive.antt proves that such a limit admits what no limit does.
"""

import ast
import re
import sys
from pathlib import Path

FORKS = ('phase0', 'altair', 'bellatrix', 'capella', 'deneb', 'electra', 'fulu', 'gloas')
# The containers whose reachable types a fork's schemas cover.
ROOTS = ('BeaconBlock', 'SignedBeaconBlock', 'BeaconState')
GLOAS_ROOTS = ROOTS + ('ExecutionPayloadEnvelope', 'SignedExecutionPayloadEnvelope')

UNLIMITED = 2 ** 64 - 1
CONSTANTS = {'DEPOSIT_CONTRACT_TREE_DEPTH': 32, 'JUSTIFICATION_BITS_LENGTH': 4}
BASIC = {'Uint8': ('uint', 1), 'Byte': ('uint', 1), 'Uint64': ('uint', 8), 'Uint256': ('uint', 32), 'Boolean': ('bool',)}


def load(source, upto):
    """The classes and preset bounds in force at a fork: a later fork replaces a class of the same name."""
    classes = {}
    presets = {'minimal': {}, 'mainnet': {}}
    for fork in FORKS[:FORKS.index(upto) + 1]:
        text = ''.join(p.read_text() for p in (source / 'specs' / fork).glob('*.md')
                       if p.name in ('beacon-chain.md', 'deposit-contract.md'))
        for block in re.findall(r'```python\n(.*?)```', text, re.S):
            for cls in ast.parse(block).body:
                if isinstance(cls, ast.ClassDef) and cls.bases:
                    classes[cls.name] = cls
        for preset, bounds in presets.items():
            yaml = (source / 'presets' / preset / f'{fork}.yaml').read_text()
            bounds.update({k: int(v) for k, v in re.findall(r'^(\w+): (\d+)$', yaml, re.M)})
    return classes, presets


def value(node, preset):
    """A bound: a number, or an expression over constants and preset values."""
    if isinstance(node, ast.Constant):
        return UNLIMITED if node.value is None else node.value
    if isinstance(node, ast.Name):
        return CONSTANTS[node.id] if node.id in CONSTANTS else preset[node.id]
    if isinstance(node, ast.Call) and node.func.id == 'Uint64':
        return value(node.args[0], preset)
    if isinstance(node, ast.BinOp):
        a, b = value(node.left, preset), value(node.right, preset)
        if isinstance(node.op, ast.Add):
            return a + b
        if isinstance(node.op, ast.Mult):
            return a * b
        if isinstance(node.op, ast.Pow):
            return a ** b
    raise ValueError(ast.unparse(node))


class Fork:
    """A fork's types as schemas: tuples such as ('uint', 8), ('list_of', item, (minimal, mainnet)) and
    ('struct', name), as tools/structs.py reads them."""

    def __init__(self, source, name):
        self.name = name
        self.classes, self.presets = load(source, name)
        self.order, self.types, self.fields = [], {}, {}

    def attribute(self, cls, name):
        for node in cls.body:
            if isinstance(node, ast.Assign) and node.targets[0].id == name:
                return node.value
        raise ValueError(f'{cls.name} has no {name}')

    def bound(self, cls, name):
        return tuple(value(self.attribute(cls, name), p) for p in self.presets.values())

    def need(self, name, build):
        """Declare a named type once, after the types it holds."""
        if name not in self.types:
            self.types[name] = None
            self.types[name] = build()
            self.order.append(name)
        return ('struct', name)

    def resolve(self, name):
        if name in BASIC:
            return BASIC[name]
        if re.fullmatch(r'Bytes\d+', name):
            return ('byte_vector', (int(name[5:]),) * 2)
        cls = self.classes[name]
        base = cls.bases[0]
        if isinstance(base, ast.Name):
            if base.id in ('Container', 'ProgressiveContainer'):
                return self.need(name, lambda: self.container(name, cls, base.id))
            if base.id == 'BitVector':
                return ('bit_vector', self.bound(cls, 'LENGTH'))
            if base.id == 'ByteVector':
                return ('byte_vector', self.bound(cls, 'LENGTH'))
            if base.id == 'BitList':
                return ('bit_list', self.bound(cls, 'LIMIT'))
            if base.id == 'ByteList':
                return ('byte_list', self.bound(cls, 'LIMIT'))
            if base.id == 'ProgressiveBitList':
                return ('progressive', ('bit_list', self.bound(cls, 'LIMIT')), [])
            return self.resolve(base.id)
        kind, item = base.value.id, base.slice.id
        if kind == 'Vector':
            inner = self.resolve(item)
            if inner[0] == 'vector_of':
                # The generated structs need a type of its own for an item that is a vector.
                inner = self.need(item, lambda: inner)
            return ('vector_of', inner, self.bound(cls, 'LENGTH'))
        limit = self.bound(cls, 'LIMIT')
        if kind == 'List':
            # Epoch participation: a list of uint8 is a byte list on the wire and in the tree.
            return ('byte_list', limit) if self.resolve(item) == ('uint', 1) else ('list_of', self.resolve(item), limit)
        assert kind == 'ProgressiveList', ast.unparse(base)
        # ProgressiveList[Byte] is EIP-7916's ProgressiveByteList, which JSON writes as hex; a list of another
        # uint8 type, such as participation flags, is not.
        return ('progressive', ('byte_list', limit) if item == 'Byte' else ('list_of', self.resolve(item), limit), [])

    def container(self, name, cls, base):
        fields = [n for n in cls.body if isinstance(n, ast.AnnAssign)]
        body = ('container', [self.resolve(n.annotation.id) for n in fields])
        self.fields[name] = [n.target.id for n in fields]
        if base == 'Container':
            return body
        active = self.attribute(cls, 'ACTIVE_FIELDS')
        assert active.func.id == 'active_fields' and [k.arg for k in active.keywords] == ['width'], ast.unparse(active)
        width = active.keywords[0].value.value
        assert width == len(fields), name
        return ('progressive', body, [True] * width)


def snake(name):
    return re.sub(r'(?<!^)(?=[A-Z])', '_', name).lower()


def pick(n, spec):
    a, b = n
    if spec:
        return str(a) if a == b else f'(cond minimal {a} {b})'
    return f'{a}usize' if a == b else f'(if minimal {{ {a}usize }} else {{ {b}usize }})'


def spec_text(s, fork):
    k = s[0]
    if k == 'uint':
        return f'unsigned {s[1]}'
    if k == 'bool':
        return 'boolean'
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return f'{k} {pick(s[1], True)}'
    if k in ('list_of', 'vector_of'):
        return f'{k} ({spec_text(s[1], fork)}) {pick(s[2], True)}'
    if k == 'progressive':
        mask = '[ ' + ', '.join('true' for _ in s[2]) + ' ]' if s[2] else '[]'
        return f'progressive_of ({spec_text(s[1], fork)}) {mask}'
    if k == 'container':
        return f'container (members [ {", ".join(spec_text(f, fork) for f in s[1])} ])'
    return f'{fork}_{s[1]} minimal'


def rust_text(s, fork):
    k = s[0]
    if k == 'uint':
        return f'Uint{8 * s[1]}'
    if k == 'bool':
        return 'Bool'
    if k == 'byte_vector' and s[1][0] == s[1][1]:
        return {32: 'root()', 96: 'signature()', 256: 'ByteVector(256usize)'}.get(s[1][0], f'ByteVector({s[1][0]})')
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        name = {'byte_vector': 'ByteVector', 'byte_list': 'ByteList', 'bit_vector': 'BitVector', 'bit_list': 'BitList'}[k]
        return f'{name}({pick(s[1], False)})'
    if k in ('list_of', 'vector_of'):
        return f'{k[:-3]}({rust_text(s[1], fork)}, {pick(s[2], False)})'
    if k == 'progressive':
        return f'progressive({rust_text(s[1], fork)}, vec![{", ".join("true" for _ in s[2])}])'
    if k == 'container':
        return f'Container(vec![{", ".join(rust_text(f, fork) for f in s[1])}])'
    return f'{fork}_{snake(s[1])}(minimal)'


def definitions(fork):
    """A fork's named types in order, as (name, schema, field names). A progressive container gives two: the container
    of its fields, and the type itself over it."""
    for name in fork.order:
        s = fork.types[name]
        if s[0] == 'progressive':
            yield name + 'Fields', s[1], fork.fields[name]
            s = ('progressive', ('struct', name + 'Fields'), s[2])
        yield name, s, fork.fields.get(name, [])


def emit_fork(source, name, roots=ROOTS):
    fork = Fork(source, name)
    for root in roots:
        fork.resolve(root)
    spec, rust = [], []
    for ty, s, fields in definitions(fork):
        names = f'\n-- {", ".join(fields)}' if fields and s[0] == 'container' else ''
        spec.append(f'{names}\nabbrev pub {name}_{ty} : Bool → Schema\n{name}_{ty} minimal = {spec_text(s, name)}')
        rust.append(f'\n#[total]\npub fn {name}_{snake(ty)}(minimal: bool) -> Schema\n'
                    f'    ensures {{ result ≡ Forks.{name}_{ty} minimal }}\n'
                    f'{{\n    {rust_text(s, name)}\n}}')
    return spec, rust


SPEC_HEAD = '''-- Electra, Fulu and Gloas: generated by tools/forks.py from ethereum/consensus-specs v1.7.0 (@COMMIT@).
-- The comment over a container names its fields, in order; tools/structs.py reads them.
from package.Rattle.ssz.specs use Schema, boolean, unsigned, byte_vector, byte_list,
    bit_vector, bit_list, vector_of, list_of, container, members, progressive_of
from std.Bool use Bool, cond, true
from std.List use [], ◌∷◌'''

RUST_HEAD = '''#![dialect(Rust)]

ghost { use Rattle.ssz.specs.Forks };

use crate::Schema::{self, *};

#[total]
fn list(item: Schema, limit: usize) -> Schema
    ensures { result ≡ specs.list_of item limit }
{
    List(Box::new(item), limit)
}

#[total]
fn vector(item: Schema, count: usize) -> Schema
    ensures { result ≡ specs.vector_of item count }
{
    Vector(Box::new(item), count)
}

#[total]
fn root() -> Schema
    ensures { result ≡ specs.byte_vector 32 }
{
    ByteVector(32)
}

#[total]
fn signature() -> Schema
    ensures { result ≡ specs.byte_vector 96 }
{
    ByteVector(96)
}

#[total]
fn progressive(inner: Schema, active: Vec<bool>) -> Schema
    ensures { result ≡ specs.progressive_of inner active }
{
    Progressive(Box::new(inner), active)
}'''


def main():
    mode = sys.argv[2] if len(sys.argv) > 2 else ''
    if mode not in ('--spec', '--rust', '--deneb'):
        sys.exit('usage: tools/forks.py CONSENSUS_SPECS --spec|--rust|--deneb')
    source = Path(sys.argv[1])
    if mode == '--deneb':
        print('\n'.join(emit_fork(source, 'deneb')[0]))
        return
    parts = [emit_fork(source, 'electra'), emit_fork(source, 'fulu'), emit_fork(source, 'gloas', GLOAS_ROOTS)]
    print(SPEC_HEAD.replace('@COMMIT@', COMMIT) if mode == '--spec' else RUST_HEAD)
    for spec, rust in parts:
        print('\n'.join(spec if mode == '--spec' else rust))


COMMIT = '2c9db45'

if __name__ == '__main__':
    main()
