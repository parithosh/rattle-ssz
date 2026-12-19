"""Emit the Electra, Fulu and Gloas schemas and constructors from consensus-specs.

Usage:
    python3 tools/forks.py /path/to/consensus-specs --spec > specs/Forks.antt
    python3 tools/forks.py /path/to/consensus-specs --rust > src/forks.rt
"""

import ast
import re
import sys
from pathlib import Path

FORKS = ('phase0', 'altair', 'bellatrix', 'capella', 'deneb', 'electra', 'fulu', 'gloas')
TARGETS = ('electra', 'fulu', 'gloas')

source = Path(sys.argv[1])
mode = sys.argv[2] if len(sys.argv) > 2 else ''
if mode not in ('--spec', '--rust'):
    sys.exit('usage: tools/forks.py CONSENSUS_SPECS --spec|--rust')

widths = {
    'Root': 32, 'Hash32': 32, 'Bytes32': 32, 'Version': 4, 'BLSPubkey': 48,
    'BLSSignature': 96, 'ExecutionAddress': 20, 'KZGCommitment': 48, 'KZGProof': 48,
    'Bytes1': 1, 'Bytes4': 4, 'Bytes8': 8, 'Bytes20': 20, 'Bytes48': 48, 'Bytes96': 96,
    'Bytes256': 256,
}

constants = {'DEPOSIT_CONTRACT_TREE_DEPTH': 32, 'JUSTIFICATION_BITS_LENGTH': 4}


def load(upto):
    containers = {}
    presets = {'minimal': {}, 'mainnet': {}}
    for fork in FORKS[:FORKS.index(upto) + 1]:
        text = (source / 'specs' / fork / 'beacon-chain.md').read_text()
        for block in re.findall(r'```python\n(class \w+\(Container\):.*?)```', text, re.S):
            for cls in ast.parse(block).body:
                if not isinstance(cls, ast.ClassDef):
                    raise ValueError(block)
                fields = cls.body[1:] if ast.get_docstring(cls) else cls.body
                containers[cls.name] = [field.annotation for field in fields]
        for preset, bounds in presets.items():
            yaml = (source / 'presets' / preset / f'{fork}.yaml').read_text()
            bounds.update({k: int(v) for k, v in re.findall(r'^(\w+): (\d+)$', yaml, re.M)})
    return containers, presets


def bound(node, preset):
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, ast.Name):
        return constants[node.id] if node.id in constants else preset[node.id]
    if isinstance(node.op, ast.Add):
        return bound(node.left, preset) + bound(node.right, preset)
    if isinstance(node.op, ast.Mult):
        return bound(node.left, preset) * bound(node.right, preset)
    if isinstance(node.op, ast.LShift):
        return bound(node.left, preset) << bound(node.right, preset)
    raise ValueError(ast.unparse(node))


def bounds(node, presets):
    return tuple(bound(node, p) for p in presets.values())


def spec_limit(node, presets):
    a, b = bounds(node, presets)
    return str(a) if a == b else f'(cond minimal {a} {b})'


def rust_limit(node, presets):
    a, b = bounds(node, presets)
    return f'{a}usize' if a == b else f'(if minimal {{ {a}usize }} else {{ {b}usize }})'


def snake(name):
    return re.sub(r'(?<!^)(?=[A-Z])', '_', name).lower()


def type_kind(node, presets, prefix, schema, ensure, containers):
    if isinstance(node, ast.Subscript):
        name = node.value.id
        if name in ('List', 'Vector'):
            item, count = node.slice.elts
            if name == 'List' and ast.unparse(item) == 'ParticipationFlags':
                if mode == '--spec':
                    return f'byte_list {spec_limit(count, presets)}'
                return f'ByteList({rust_limit(count, presets)})'
            inner = schema(item)
            lim = spec_limit(count, presets) if mode == '--spec' else rust_limit(count, presets)
            fn = 'list_of' if name == 'List' else 'vector_of'
            if mode == '--spec':
                return f'{fn} ({inner}) {lim}'
            return f'{"list" if name == "List" else "vector"}({inner}, {lim})'
        kind = {
            'ByteVector': ('byte_vector', 'ByteVector'),
            'ByteList': ('byte_list', 'ByteList'),
            'Bitvector': ('bit_vector', 'BitVector'),
            'Bitlist': ('bit_list', 'BitList'),
        }[name]
        lim = spec_limit(node.slice, presets) if mode == '--spec' else rust_limit(node.slice, presets)
        return f'{kind[0]} {lim}' if mode == '--spec' else f'{kind[1]}({lim})'
    name = node.id
    if name in ('uint64', 'Slot', 'Epoch', 'Gwei', 'ValidatorIndex', 'CommitteeIndex', 'WithdrawalIndex'):
        return 'unsigned 8' if mode == '--spec' else 'Uint64'
    if name == 'uint256':
        return 'unsigned 32' if mode == '--spec' else 'Uint256'
    if name == 'boolean':
        return 'boolean' if mode == '--spec' else 'Bool'
    if name == 'Transaction':
        return schema(ast.parse('ByteList[MAX_BYTES_PER_TRANSACTION]', mode='eval').body)
    if name in widths:
        if mode == '--spec':
            return f'byte_vector {widths[name]}'
        if name in ('Root', 'Hash32', 'Bytes32'):
            return 'root()'
        if name == 'BLSSignature':
            return 'signature()'
        return f'ByteVector({widths[name]})'
    if name not in containers:
        raise ValueError(f'unknown type {name}')
    ensure(name)
    if mode == '--spec':
        return f'{prefix}_{name} minimal'
    return f'{prefix}_{snake(name)}(minimal)'


def emit_fork(fork):
    containers, presets = load(fork)
    emitted = set()
    spec_defs = []
    rust_defs = []

    def ensure(name):
        if name in emitted:
            return
        emitted.add(name)
        fields_spec = [schema(node) for node in containers[name]]
        fields_rust = [schema(node) for node in containers[name]]
        spec_defs.append(
            f'\nabbrev pub {fork}_{name} : Bool → Schema\n'
            f'{fork}_{name} minimal = container (members [ {", ".join(fields_spec)} ])'
        )
        rust_defs.append(
            f'\n#[total]\npub fn {fork}_{snake(name)}(minimal: bool) -> Schema\n'
            f'    ensures {{ result ≡ specs.{fork}_{name} minimal }}\n'
            f'{{\n    Container(vec![{", ".join(fields_rust)}])\n}}'
        )

    def schema(node):
        return type_kind(node, presets, fork, schema, ensure, containers)

    for root_name in ('BeaconBlock', 'SignedBeaconBlock', 'BeaconState'):
        ensure(root_name)
    return spec_defs, rust_defs


spec_sections = []
rust_sections = []
for fork in TARGETS:
    s, r = emit_fork(fork)
    spec_sections.extend(s)
    rust_sections.extend(r)

if mode == '--spec':
    print('-- Electra, Fulu and Gloas: generated by tools/forks.py from ethereum/consensus-specs v1.6.0-beta.0 (34ed95a).')
    print('from package.Rattle.ssz.specs use Schema, boolean, unsigned, byte_vector, byte_list,')
    print('    bit_vector, bit_list, vector_of, list_of, container, members')
    print('from std.Bool use Bool, cond')
    print('from std.List use [], ◌∷◌')
    for section in spec_sections:
        print(section)
else:
    print('#![dialect(Rust)]')
    print()
    print('use crate::Schema::{self, *};')
    print('''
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
}''')
    for section in rust_sections:
        print(section)
