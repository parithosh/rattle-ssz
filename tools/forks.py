"""Emit every fork's schemas but Deneb's (tools/deneb.py), and every fork's constructors, from consensus-specs.

Usage:
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --spec > specs/Forks.antt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --rust > src/forks.rt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --refine > refine/Messages.antt

The checkout is consensus-specs v1.7.0, whose beacon-chain.md files give every type as a class: a container and its
fields, or a list, vector or bitfield and its LIMIT or LENGTH. A progressive list without a limit takes the largest
one a `usize` holds: specs/Progressive.antt proves that such a limit admits what no limit does. The builder API's
containers, blinded blocks among them, come from the same classes in builder-specs (441cb56).
"""

import ast
import re
import sys
from pathlib import Path

FORKS = ('phase0', 'altair', 'bellatrix', 'capella', 'deneb', 'electra', 'fulu', 'gloas')
# The forks before Deneb. A type that is Deneb's, field for field, stays Deneb's there.
OLD = ('phase0', 'altair', 'bellatrix', 'capella')
# The containers whose reachable types a fork's schemas cover: blocks and states, then what validators sign and the
# network, the light client and the execution engine carry.
ROOTS = ('BeaconBlock', 'SignedBeaconBlock', 'BeaconState')
GLOAS_ROOTS = ROOTS + ('ExecutionPayloadEnvelope', 'SignedExecutionPayloadEnvelope')
MESSAGES = ('ForkData', 'SigningData', 'DepositMessage', 'Eth1Block', 'PowBlock', 'SignedAggregateAndProof', 'SyncCommitteeMessage',
            'SignedContributionAndProof', 'SyncAggregatorSelectionData', 'NewPayloadRequest', 'LightClientBootstrap',
            'LightClientUpdate', 'LightClientFinalityUpdate', 'LightClientOptimisticUpdate')
BLOBS = ('BlobIdentifier', 'BlobSidecar')
COLUMNS = ('MatrixEntry', 'DataColumnSidecar', 'DataColumnsByRootIdentifier', 'PartialDataColumnSidecar',
           'PartialDataColumnPartsMetadata', 'PartialDataColumnGroupID')
PHASE0 = ('ForkData', 'SigningData', 'DepositMessage', 'Eth1Block', 'SignedAggregateAndProof')
ALTAIR = PHASE0 + ('SyncCommitteeMessage', 'SignedContributionAndProof', 'SyncAggregatorSelectionData', 'LightClientBootstrap',
                   'LightClientUpdate', 'LightClientFinalityUpdate', 'LightClientOptimisticUpdate')
MORE = {
    'phase0': PHASE0 + ('HistoricalBatch',),
    'altair': ALTAIR + ('HistoricalBatch',),
    'bellatrix': ALTAIR + ('HistoricalBatch', 'PowBlock', 'NewPayloadRequest'),
    'capella': ALTAIR + ('PowBlock', 'NewPayloadRequest'),
    'deneb': MESSAGES + BLOBS,
    'electra': MESSAGES + ('SingleAttestation',) + BLOBS,
    'fulu': MESSAGES + ('SingleAttestation',) + COLUMNS,
    'gloas': MESSAGES + ('SingleAttestation',) + COLUMNS + ('PayloadAttestationMessage', 'IndexedPayloadAttestation',
                                                            'SignedProposerPreferences'),
}
# What a proposer and a builder exchange, from builder-specs. Gloas has no blinded blocks: a block holds a bid.
BLINDED = ('SignedBlindedBeaconBlock', 'SignedBuilderBid', 'SignedValidatorRegistrationV1', 'ExecutionPayloadAndBlobsBundle')
BUILDER = {'deneb': BLINDED, 'electra': BLINDED, 'fulu': BLINDED, 'gloas': ('BuilderPreferencesRequest',)}
# The files that define them.
FILES = ('beacon-chain.md', 'deposit-contract.md', 'validator.md', 'fork-choice.md', 'das-core.md', 'p2p-interface.md',
         'partial-columns/p2p-interface.md', 'light-client/sync-protocol.md')

UNLIMITED = 2 ** 64 - 1
CONSTANTS = {'DEPOSIT_CONTRACT_TREE_DEPTH': 32, 'JUSTIFICATION_BITS_LENGTH': 4, 'BYTES_PER_FIELD_ELEMENT': 32,
             'SYNC_COMMITTEE_SUBNET_COUNT': 4, 'MAX_BUILDER_AUTH_DATA_SIZE': 4096}
BASIC = {'Uint8': ('uint', 1), 'Byte': ('uint', 1), 'Uint64': ('uint', 8), 'Uint256': ('uint', 32), 'Boolean': ('bool',),
         'uint64': ('uint', 8), 'uint256': ('uint', 32)}


def load(source, upto, builder):
    """The classes and preset bounds in force at a fork: a later fork replaces a class of the same name."""
    classes = {}
    presets = {'minimal': {}, 'mainnet': {}}
    for fork in FORKS[:FORKS.index(upto) + 1]:
        text = ''.join(p.read_text() for f in FILES if (p := source / 'specs' / fork / f).exists())
        text += ''.join(p.read_text() for f in ('builder.md', 'validator.md') if builder and (p := builder / 'specs' / fork / f).exists())
        for block in re.findall(r'```python\n(.*?)```', text, re.S):
            for cls in ast.parse(block).body:
                if isinstance(cls, ast.ClassDef) and cls.bases:
                    classes[cls.name] = cls
        for preset, bounds in presets.items():
            yaml = (source / 'presets' / preset / f'{fork}.yaml').read_text()
            bounds.update({k: int(v) for k, v in re.findall(r'^(\w+): (\d+)$', yaml, re.M)})
            # The light client's generalized indices, whose values the text states.
            bounds.update({k: int(v.replace(',', '')) for k, v in re.findall(
                r'^\| `(\w+_GINDEX\w*)` +\| `get_generalized_index\(.*\)` \(= ([\d,]+)\)', text, re.M)})
    return classes, presets


def value(node, preset):
    """A bound: a number, or an expression over constants and preset values."""
    if isinstance(node, ast.Constant):
        return UNLIMITED if node.value is None else node.value
    if isinstance(node, ast.Name):
        return CONSTANTS[node.id] if node.id in CONSTANTS else preset[node.id]
    if isinstance(node, ast.Call) and node.func.id == 'Uint64':
        return value(node.args[0], preset)
    if isinstance(node, ast.Call) and node.func.id == 'floorlog2':
        return value(node.args[0], preset).bit_length() - 1
    if isinstance(node, ast.BinOp):
        a, b = value(node.left, preset), value(node.right, preset)
        if isinstance(node.op, ast.Add):
            return a + b
        if isinstance(node.op, ast.Mult):
            return a * b
        if isinstance(node.op, ast.Pow):
            return a ** b
        if isinstance(node.op, ast.FloorDiv):
            return a // b
    raise ValueError(ast.unparse(node))


class Fork:
    """A fork's types as schemas: tuples such as ('uint', 8), ('list_of', item, (minimal, mainnet)) and
    ('struct', name), as tools/structs.py reads them."""

    def __init__(self, source, name, builder=None):
        self.name = name
        self.classes, self.presets = load(source, name, builder)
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

    def annotation(self, node):
        """A field's type: a name, or builder-specs' `List[T, N]` and `ByteList[N]`."""
        if isinstance(node, ast.Name):
            return self.resolve(node.id)
        bound = lambda n: tuple(value(n, p) for p in self.presets.values())
        if node.value.id == 'ByteList':
            return ('byte_list', bound(node.slice))
        assert node.value.id == 'List', ast.unparse(node)
        item, limit = node.slice.elts
        return ('list_of', self.resolve(item.id), bound(limit))

    def container(self, name, cls, base):
        fields = [n for n in cls.body if isinstance(n, ast.AnnAssign)]
        body = ('container', [self.annotation(n.annotation) for n in fields])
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
    return f'{"deneb" if k == "deneb" else fork}_{s[1]} minimal'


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
    return f'{"deneb" if k == "deneb" else fork}_{snake(s[1])}(minimal)'


def definitions(fork):
    """A fork's named types in order, as (name, schema, field names). A progressive container gives two: the container
    of its fields, and the type itself over it."""
    for name in fork.order:
        s = fork.types[name]
        if s[0] == 'progressive':
            yield name + 'Fields', s[1], fork.fields[name]
            s = ('progressive', ('struct', name + 'Fields'), s[2])
        yield name, s, fork.fields.get(name, [])


def resolved(source, name, builder):
    """A fork with every type we generate."""
    fork = Fork(source, name, builder)
    for root in (GLOAS_ROOTS if name == 'gloas' else ROOTS) + MORE.get(name, ()) + BUILDER.get(name, ()):
        fork.resolve(root)
    if name in OLD:
        share(fork, resolved(source, 'deneb', builder))
    return fork


def share(fork, deneb):
    """Drop the types that are Deneb's, and refer to them as ('deneb', name)."""
    shared = set()

    def rename(s):
        if s[0] == 'struct' and s[1] in shared:
            return ('deneb', s[1])
        return tuple(rename(x) if isinstance(x, tuple) and x and isinstance(x[0], str) else
                     [rename(f) for f in x] if isinstance(x, list) else x for x in s)
    # A type follows those it holds, so theirs are settled first.
    for name in fork.order:
        same = fork.types[name] == deneb.types.get(name) and fork.fields.get(name) == deneb.fields.get(name)
        fork.types[name] = rename(fork.types[name])
        if same and "('struct'" not in repr(fork.types[name]):
            shared.add(name)
    fork.shared = [n for n in fork.order if n in shared]
    fork.order = [n for n in fork.order if n not in shared]


def emit_fork(source, name, builder):
    fork = resolved(source, name, builder)
    spec, rust = [], []
    if name in OLD:
        spec.append(f'\n-- {name} takes from Deneb: {", ".join(fork.shared)}')
    for ty, s, fields in definitions(fork):
        names = f'\n-- {", ".join(fields)}' if fields and s[0] == 'container' else ''
        spec.append(f'{names}\nabbrev pub {name}_{ty} : Bool → Schema\n{name}_{ty} minimal = {spec_text(s, name)}')
        rust.append(f'\n#[total]\npub fn {name}_{snake(ty)}(minimal: bool) -> Schema\n'
                    f'    ensures {{ result ≡ {"specs" if name == "deneb" else "Forks"}.{name}_{ty} minimal }}\n'
                    f'{{\n    {rust_text(s, name)}\n}}')
    return spec, rust


def covered(theorem, types):
    """The theorem that EthLib's domain covers each of these types at both presets."""
    out = [f'\npub {theorem} : (minimal : Bool) →\n    ' + ' ×\n    '.join(f'EnvelopeDomain ({t} minimal)' for t in types)]
    for m in ('true', 'false'):
        proofs = [f'(D.shape_sound false (norm_schema ({t} {m})) refl, W.valid_sound ({t} {m}) refl, D.native_sound ({t} {m}) refl, refl)' for t in types]
        out.append(f'{theorem} {m} =\n    ( ' + '\n    , '.join(proofs) + ' )')
    return '\n'.join(out)


def emit_refine(source, name, builder):
    """The import of a fork's own types, and the theorems that EthLib's domain covers them. Those of the blocks and
    states from Deneb on are in refine/Domain.antt and refine/WellFormed.antt."""
    blocks = Fork(source, name)
    for root in GLOAS_ROOTS if name == 'gloas' else ROOTS:
        blocks.resolve(root)
    order = resolved(source, name, builder).order
    messages = [f'{name}_{t}' for t in order if t not in blocks.types]
    own = [f'{name}_{t}' for t in order if t in blocks.types] if name in OLD else []
    text = [covered(f'{name}_blocks_covered', own)] if own else []
    text.append(covered(f'{name}_messages_covered', messages))
    return f'from Rattle.ssz.specs{"" if name == "deneb" else ".Forks"} use {", ".join(own + messages)}', '\n'.join(text)


REFINE_HEAD = '''-- Generated by tools/forks.py from ethereum/consensus-specs v1.7.0 (@COMMIT@) and ethereum/builder-specs. Do not edit.
-- What validators sign, what the network, the light client and the execution engine carry, the builder API's types, and
-- the blocks and states of the forks before Deneb:
-- each is in the domain where our model is proved equal to EthLib's (`Covered`), and is a valid schema.
from std.Bool use Bool, true, false
from std.Path use refl
from Rattle.ssz.specs.Progressive use norm_schema
from Refine.Progressive use EnvelopeDomain
use Refine.Domain as D
use Refine.WellFormed as W'''

SPEC_HEAD = '''-- Every fork but Deneb: generated by tools/forks.py from ethereum/consensus-specs v1.7.0 (@COMMIT@).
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
    mode = sys.argv[3] if len(sys.argv) > 3 else ''
    if mode not in ('--spec', '--rust', '--refine'):
        sys.exit('usage: tools/forks.py CONSENSUS_SPECS BUILDER_SPECS --spec|--rust|--refine')
    source, builder = Path(sys.argv[1]), Path(sys.argv[2])
    if mode == '--refine':
        parts = [emit_refine(source, name, builder) for name in OLD + ('deneb', 'electra', 'fulu', 'gloas')]
        print('\n'.join([REFINE_HEAD.replace('@COMMIT@', COMMIT)] + [use for use, _ in parts] + [text for _, text in parts]))
        return
    parts = [emit_fork(source, name, builder) for name in ('electra', 'fulu', 'gloas') + OLD + (('deneb',) if mode == '--rust' else ())]
    print(SPEC_HEAD.replace('@COMMIT@', COMMIT) if mode == '--spec' else RUST_HEAD)
    if mode == '--spec':
        shared = sorted({t for spec, _ in parts for t in re.findall(r'\bdeneb_\w+', '\n'.join(spec))})
        print(f'from package.Rattle.ssz.specs use {", ".join(shared)}')
    for spec, rust in parts:
        print('\n'.join(spec if mode == '--spec' else rust))


COMMIT = '2c9db45'

if __name__ == '__main__':
    main()
