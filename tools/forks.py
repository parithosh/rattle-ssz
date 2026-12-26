"""Emit every fork's schemas but Deneb's (tools/deneb.py), and every fork's constructors, from consensus-specs.

Usage:
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --spec > specs/Forks.antt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --rust > src/forks.rt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --refine > refine/Messages.antt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --presets > specs/Presets.antt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --preset-rust > src/preset.rt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --preset-proofs > proofs/Preset.antt
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --shapes > tools/presets/check/shapes.rs
    python3 tools/forks.py /path/to/consensus-specs /path/to/builder-specs --refine-presets > refine/Presets.antt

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


class Num(tuple):
    """A bound: its value in each preset, and `sym`, what specs/Presets.antt writes for it with the preset `p`, or None
    where no preset changes it. `source` is its expression in consensus-specs. Two bounds are equal when their values are."""

    def __new__(cls, pair, sym, source=''):
        n = super().__new__(cls, pair)
        n.sym, n.source = sym, source
        return n


# The preset names whose value is part of a Rust type here, such as `[u8; 256]`: a preset with another is refused.
PINNED = ('BYTES_PER_LOGS_BLOOM', 'FIELD_ELEMENTS_PER_BLOB', 'FIELD_ELEMENTS_PER_CELL')
# The bounds that are more than one name, and what each is called.
DERIVED = {
    'MAX_VALIDATORS_PER_COMMITTEE * MAX_COMMITTEES_PER_SLOT': 'slot_validators',
    'SYNC_COMMITTEE_SIZE // SYNC_COMMITTEE_SUBNET_COUNT': 'subcommittee_size',
    'Uint64(EPOCHS_PER_ETH1_VOTING_PERIOD) * Uint64(SLOTS_PER_EPOCH)': 'eth1_votes',
    'MAX_ATTESTATIONS * SLOTS_PER_EPOCH': 'epoch_attestations',
    'CELLS_PER_EXT_BLOB * MAX_BLOB_COMMITMENTS_PER_BLOCK': 'block_cells',
    'Uint64(MIN_SEED_LOOKAHEAD + 1) * Uint64(SLOTS_PER_EPOCH)': 'proposer_lookahead',
    '2 * SLOTS_PER_EPOCH': 'pending_payments',
    'Uint64(MIN_SEED_LOOKAHEAD + 2) * Uint64(SLOTS_PER_EPOCH)': 'ptc_window',
}
# The names that schemas use, as they are met: the fields of `Numbers`. And the derived bounds, with their AnTT text.
NAMES, FORMULAS = {}, {}


def symbol(node):
    """What specs/Presets.antt writes for a bound with the preset `p`, or None if no preset names it."""
    names = [n.id for n in ast.walk(node) if isinstance(n, ast.Name)]
    names = [n for n in names if n not in CONSTANTS and n not in PINNED and n not in ('Uint64', 'floorlog2') and '_GINDEX' not in n]
    if not names:
        return None
    if isinstance(node, ast.Name):
        NAMES[node.id] = None
        return f'p.{node.id.lower()}'
    for n in names:
        NAMES[n] = None

    def text(e):
        if isinstance(e, ast.Constant):
            return str(e.value)
        if isinstance(e, ast.Name):
            return str(CONSTANTS[e.id]) if e.id in CONSTANTS else f'p.{e.id.lower()}'
        if isinstance(e, ast.Call):
            return text(e.args[0])
        op = {ast.Add: '+', ast.Mult: '*', ast.FloorDiv: '/'}[type(e.op)]
        side = lambda x: f'({text(x)})' if isinstance(x, ast.BinOp) or isinstance(x, ast.Call) and isinstance(x.args[0], ast.BinOp) else text(x)
        return f'{side(e.left)} {op} {side(e.right)}'
    name = DERIVED[ast.unparse(node)]
    FORMULAS[name] = (ast.unparse(node), text(node))
    return f'({name} p)'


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
        return self.number(self.attribute(cls, name))

    def number(self, node):
        return Num((value(node, p) for p in self.presets.values()), symbol(node), ast.unparse(node))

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
            return ('byte_vector', Num((int(name[5:]),) * 2, None))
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
        bound = self.number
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
        fork.deneb = resolved(source, 'deneb', builder)
        share(fork, fork.deneb)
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


def preset_proofs(fields, counts):
    """The answers to the goals of src/preset.rt."""
    out = [PRESET_PROOFS_HEAD]
    un = 'unfolding ' + ' '.join(f'Rattle.ssz.specs.Presets.{f}' for f in FORMULAS) + '\n'

    def goal(g, body, unfold=''):
        g = 'preset-impl-Preset-' + g
        out.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{unfold}{g} {"known =" if body else "= grind (usize_bits_cases)"}\n{body or ""}\n')
    for preset in ('MAINNET', 'MINIMAL'):
        goal(f'{preset}-invariant_of-result', '    grind (usize_bits_cases)', un)
    for k in ('', '-2'):
        goal(f'known-invariant_of-Preset{k}', None, un)
    goal('good-returns', '    rw (known.fields_of-self.is) known.invariant_of-self.good')
    n, order = len(fields), list(FORMULAS)
    for i, (f, (_, text)) in enumerate(FORMULAS.items()):
        fact = f'known.invariant_of-self.fits.{i}'
        if '+' in text:
            goal(f'{f}-add-allowed', f'    grind ({fact}, known.invariant_of-self.good, known.target-width)', un)
        if '*' in text:
            goal(f'{f}-mul-allowed', f'    grind ({fact}, known.target-width)', un)
        goal(f'{f}-returns', '    rw (known.fields_of-self.is) refl', un)
    # from_constants: each number by its name; past them, the constants say which preset this is.
    some = ['known.in-Some' if i == 0 else 'known.in-Some-number' if i == 1 else f'known.in-Some-number-{i}' for i in range(n)]
    call = ['known.number' if i == 0 else f'known.number-{i + 1}' for i in range(n)]
    nth = lambda base, i: base if i == 0 else f'{base}-{i + 1}'
    intro = '    λ p named pinned good fit.\n'
    for i in range(n):
        none = 'known.in-None' if i == 0 else nth('known.in-None-number', i - 1)
        goal('from_constants-' + nth('returns-in-None', i), f'{intro}    (rw {none}.is at {call[i]}.ensures.value) _ fit.{i} named.{i}')
    mine = (f'    let env = map (λ x. (x.0, x.1)) known.args.constants.now in\n    let q = numbers {" ".join(f"{s}.field-0" for s in some)} in\n'
            f'    let is : Named env q = ({", ".join(f"rw {s}.is at {c}.ensures.value" for s, c in zip(some, call))}) in\n')
    both = '    let same = named_same env p q named is in let g = subst Good same good in let f = subst (Fit usize_bits) same fit in\n'
    code = n
    for i, name in enumerate(PINNED):
        goal('from_constants-' + nth('returns-then-not-kept', i), f'{intro}    grind only ({nth("known.kept", i)}.ensures.value, {nth("known.if-not-kept", i)}.is, pinned.{i})')
    # The products, in the code's order: each formula's value is a number that the code computed.
    products = adds = 0
    computed, arms = {}, n
    for i, (f, (_, text)) in enumerate(FORMULAS.items()):
        if '/' in text:
            computed[f] = ('known.subcommittee_size.is', '')
            continue
        add = ''
        if '+' in text:
            add = f'rw {nth("known.in-Some-checked_add", adds)}.is at {nth("known.checked_add", adds)}.ensures.value'
            goal('from_constants-' + nth('returns-in-None', arms), intro + mine + both +
                 f'    grind (rw {nth("known.in-None-checked_add", adds)}.is at {nth("known.checked_add", adds)}.ensures.value, le-mul_of_pos (q.min_seed_lookahead + {re.search(r"[+] (.)", text)[1]}) q.slots_per_epoch (λ z. grind (z, g.0, g.{list(counts).index("(pending_payments p)")})), f.{n}.{i})', un)
            adds += 1
            arms += 1
        goal('from_constants-' + nth('returns-in-None', arms), intro + mine + both +
             f'    grind (rw {nth("known.in-None-product", products)}.is at {nth("known.product", products)}.ensures.value, f.{n}.{i}{", " + add if add else ""})', un)
        computed[f] = (f'rw {nth("known.in-Some-product", products)}.is at {nth("known.product", products)}.ensures.value{", " + add if add else ""}', nth('known.ranges-n', arms))
        products += 1
        arms += 1
    counted_ = list(counts)
    ready = []
    for i, c in enumerate(counted_):
        name = re.sub(r' p\)|\(|\bp\.', '', c)
        facts = [computed[x][0] for x in name.split(' * ') if x in computed]
        if '*' in name:
            facts.append(f'rw {nth("known.in-Some-product", products)}.is at {nth("known.product", products)}.ensures.value')
            fact, test = 'known.count-in-Some.ensures.value', 'known.if-not-count-in-Some.is'
        else:
            fact, test = nth('known.count', i) + '.ensures.value', nth('known.if-not-count', i) + '.is'
        given = ', '.join([fact, test] + facts)
        goal('from_constants-' + nth('returns-then-not-count', i), intro + mine + both + f'    grind ({given}, g.{i})', un)
        ready.append(f'grind ({given})')
    goal('from_constants-' + nth('returns-in-None', arms), intro + mine + both +
         f'    let past = rw {nth("known.in-None-product", products)}.is at {nth("known.product", products)}.ensures.value in\n'
         f'    let w : ptc_window q ≡ {nth("known.in-Some-product", products - 2)}.field-0 = grind only ({computed["ptc_window"][0]}) in\n'
         f'    let short : {nth("known.in-Some-product", products - 2)}.field-0 * q.ptc_size < 2 ^ 22 = rw (w) at g.{len(counted_) - 1}.1 in\n'
         '    past (elim usize_bits_cases [ inl e ↦ grind only (e, short) | inr e ↦ grind only (e, short) ])', un)
    fits = [f'grind ({fact}, known.target-width, {rng + ".n" if rng else "known.ranges-n-7.n"})' for f in order for fact, rng in [computed[f]]]
    goal('from_constants-invariant_of-result', '    record {\n      good = (' + ',\n        '.join(ready) + ');\n      fits = (' + ',\n        '.join(fits) + ') }', un)
    return '\n'.join(out).rstrip()


def emit_refine_presets(source, builder):
    """The theorems that EthLib's domain covers each type at every preset that the native structs support."""
    forks = [resolved(source, name, builder) for name in ('deneb', 'electra', 'fulu', 'gloas') + OLD]
    out, uses = [], set()

    def inside(s, fork, found):
        """The named types right inside `s`, whose validity has a lemma."""
        if s[0] in ('struct', 'deneb'):
            types = fork.deneb if s[0] == 'deneb' else fork
            if varies(s, fork):
                found.append(f'{types.name}_{s[1]}')
            return found
        for x in s[1:]:
            for y in x if isinstance(x, list) else [x]:
                if isinstance(y, tuple) and y and isinstance(y[0], str):
                    inside(y, fork, found)
        return found
    for fork in forks:
        names = [n for n in fork.order if varies(('struct', n), fork)]
        for n in names:
            s = fork.types[n]
            facts = ', '.join(['g'] + [f'{c}_valid p g' for c in dict.fromkeys(inside(s, fork, []))])
            out.append(f'\npub {fork.name}_{n}_valid : (p : Numbers) → Good p → Valid ({fork.name}_{n}_with p) × NativeSchema ({fork.name}_{n}_with p)\nunfolding replicate\n{fork.name}_{n}_valid p g = (grind ({facts}), grind ({facts}))')
            uses.add(f'{fork.name}_{n}_with')
        domain = lambda n: f'EnvelopeDomain ({fork.name}_{n}_with p)'
        text = lambda n: f'({fork.name}_{n}_with p)'
        out.append(f'\npub {fork.name}_covered_with : (p : Numbers) → Good p →\n    ' + ' ×\n    '.join(map(domain, names)) + f'\n{fork.name}_covered_with p g =\n    ( ' +
                   '\n    , '.join(f'(D.shape_sound false (norm_schema {text(n)}) refl, ({fork.name}_{n}_valid p g).0, ({fork.name}_{n}_valid p g).1, refl)' for n in names) + ' )')
    print(REFINE_PRESETS_HEAD.replace('@COMMIT@', COMMIT) + f'from Rattle.ssz.specs.Presets use Numbers, Good, {", ".join(sorted(uses))}')
    print('\n'.join(out))


def emit_shapes(source, builder):
    """The schemas again for tools/check-presets.sh, by another way: each bound is its expression in consensus-specs,
    which the library's `eval` reads with the constants of a preset file."""
    out, cases = [SHAPES_HEAD], []

    def text(s, fork):
        k = s[0]
        num = lambda n: str(n[1]) + 'usize' if n.sym is None else f'n("{re.sub("Uint64", "", n.source).replace("//", "/")}")'
        if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
            return f'{"".join(w.capitalize() for w in k.split("_"))}({num(s[1])})'
        if k in ('list_of', 'vector_of'):
            return f'{k[:-3].capitalize()}(Box::new({text(s[1], fork)}), {num(s[2])})'
        if k == 'progressive':
            return f'Progressive(Box::new({text(s[1], fork)}), vec![{", ".join("true" for _ in s[2])}])'
        if k == 'container':
            return f'Container(vec![{", ".join(text(f, fork) for f in s[1])}])'
        if k in ('struct', 'deneb'):
            return f'schema("{"deneb" if k == "deneb" else fork.name}", "{s[1]}", n)'
        return rust_text(s, fork.name)
    for name in ('deneb', 'electra', 'fulu', 'gloas') + OLD:
        fork = resolved(source, name, builder)
        for ty in fork.order:
            out.append(f'        ("{name}", "{ty}") => {text(fork.types[ty], fork)},')
            if varies(('struct', ty), fork) and fork.types[ty][0] != 'vector_of':
                cases.append(f'        ({name}, {ty}{", threads" if ty == "BeaconState" and name not in OLD else ""})')
    out.append('        _ => panic!("no type {fork} {name}"),\n    }\n}\n')
    out.append('/// Each type whose schema a preset changes: `$each!` with all of them.\nmacro_rules! types {\n    ($each:ident) => { $each! {\n' + '\n'.join(cases) + '\n    } };\n}')
    print('\n'.join(out))


def preset_rust(fields, presets, counts):
    names = list(fields.values())
    model = f'Presets.numbers {" ".join(names)}'
    out = [PRESET_RUST_HEAD, '/// The numbers of a network preset that beacon types depend on, checked: every fixed width stays short of 2^32 bytes, and\n'
           '/// every vector has an item. The methods named `_with` take one.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Preset {']
    out += [f'    {f}: usize,' for f in names]
    out.append(f'    ghost good: {{ Presets.Good ({model}) }},')
    out.append(f'    ghost fits: {{ Presets.Computed usize_bits ({model}) }},\n}}\n')
    out.append(f'impl core::marker::Model for Preset {{\n    ghost Value = {{ Presets.Numbers }};\n    ghost Preset = {{ λ {" ".join(names)}. {model} }};\n}}\n')
    out.append('impl Preset {')
    for preset in ('mainnet', 'minimal'):
        out.append(f"    /// The {preset} preset of consensus-specs v1.7.0.\n    pub const {preset.upper()}: Preset = Preset {{ " + ', '.join(f'{f}: {presets[preset][n]}' for n, f in fields.items()) + ' };\n')
    out.append('    /// The minimal preset, or mainnet.\n    #[inline]\n    #[total]\n    pub fn known(minimal: bool) -> &\'static Preset\n        ensures { result.now ≡ Presets.known minimal }\n'
               '    {\n        if minimal { &Preset::MINIMAL } else { &Preset::MAINNET }\n    }\n')
    out.append('    /// Nothing at run time: what every preset promises.\n    #[inline]\n    #[total]\n    pub fn good(&self)\n        ensures { Presets.Good self.now }\n    {\n'
               f'        let _first = self.{names[0]};\n    }}\n')
    for n, f in fields.items():
        out.append(f'    /// `{n}`.\n    #[inline]\n    #[total]\n    pub fn {f}(&self) -> usize\n        ensures {{ result ≡ self.now.{f} }}\n    {{\n        self.{f}\n    }}\n')
    for f, (source_text, text) in FORMULAS.items():
        out.append(f'    /// `{source_text.replace("Uint64", "")}`.\n    #[inline]\n    #[total]\n    pub fn {f}(&self) -> usize\n        ensures {{ result ≡ Presets.{f} self.now }}\n    {{\n'
                   f'        {text.replace("p.", "self.")}\n    }}\n')
    env = '(map (λ x. (x.0, x.1)) constants.now)'
    bad = lambda e: f'(p : Presets.Numbers) → Presets.Named {e} p → Presets.Pinned {e} → Presets.Good p → Presets.Fit usize_bits p → ⊥'
    out.append(f"""    /// The preset of some constants, such as `load_preset` reads from a preset file of consensus-specs. Of a name given twice
    /// the last counts. It refuses constants that lack a name, and numbers that the native structs can't hold: a vector
    /// without an item or of 2^22 items, a bound past `usize`, or another size for `[u8; 256]` and the like.
    #[total]
    pub fn from_constants(constants: &[(Vec<u8>, u64)]) -> Result<Preset, NoPreset>
        ensures {{ elim result [ Ok p ↦ Presets.Named {env} p × Presets.Pinned {env} | Err e ↦ ({bad(env)}) ] }}
    {{""")
    for n, f in fields.items():
        out.append(f'        let {f} = match number(b"{n}", constants) {{ Some(n) => n, None => return Err(NoPreset::Missing(b"{n}")) }};')
    for n in PINNED:
        out.append(f'        if !kept(b"{n}", {presets["mainnet"][n]}, constants) {{ return Err(NoPreset::Unsupported(b"{n}")); }}')
    code = lambda text: text.replace('p.', '')
    where = {n: re.findall(r'p\.(\w+)', text)[0].upper() for n, (_, text) in FORMULAS.items()}
    for n, (_, text) in FORMULAS.items():
        if '/' in text:
            out.append(f'        let {n} = {code(text)};')
        else:
            a, b = re.fullmatch(r'(\(.*\)|\S+) \* (\S+)', text).groups()
            plus = re.fullmatch(r'\(p\.(\w+) \+ (\d+)\)', a)
            if plus:
                out.append(f'        let {n} = match {plus[1]}.checked_add({plus[2]}) {{ Some(n) => n, None => return Err(NoPreset::Unsupported(b"{plus[1].upper()}")) }};')
                a = n
            out.append(f'        let {n} = match product({code(a)}, {code(b)}) {{ Some(n) => n, None => return Err(NoPreset::Unsupported(b"{where[n]}")) }};')
    for c in counts:
        name = re.sub(r' p\)|\(|\bp\.', '', c)
        if '*' in name:
            a, b = name.split(' * ')
            out.append(f'        match product({a}, {b}) {{ Some(n) => if !count(n) {{ return Err(NoPreset::Unsupported(b"{b.upper()}")); }}, None => return Err(NoPreset::Unsupported(b"{b.upper()}")) }}')
        else:
            out.append(f'        if !count({name}) {{ return Err(NoPreset::Unsupported(b"{where.get(name, name.upper())}")); }}')
    out.append(f'        Ok(Preset {{ {", ".join(names)} }})\n    }}\n')
    out.append("""    /// The constants of this preset, by their names in consensus-specs: what `from_constants` reads back.
    #[total]
    pub fn constants(&self) -> Vec<(Vec<u8>, u64)>
        ensures { map (λ x. (x.0, x.1)) result ≡ Presets.constants self.now }
    {
        vec![""")
    out += [f'            (copy_bytes(b"{n}"), self.{f} as u64),' for n, f in fields.items()]
    out.append('        ]\n    }\n')
    loaded = '(Expr.load (Presets.constants base.now, 0) [] text.now)'
    out.append(f"""    /// The preset of a preset file of consensus-specs: its lines `NAME: value`, over the numbers of `base` for the names that
    /// it lacks. It refuses a file with a line that it can't read. Read a preset of several files one by one, each over the last.
    #[total]
    pub fn load(text: &[u8], base: &Preset) -> Result<Preset, NoPreset>
        ensures {{ let r = {loaded} in elim result [ Ok p ↦ (r.1 ≡ 0) × Presets.Named r.0 p × Presets.Pinned r.0 | Err e ↦ (r.1 ≡ 0 → {bad('r.0')}) ] }}
    {{
        let mut constants = base.constants();
        let skipped = load_preset(text, &mut constants);
        if skipped != 0 {{ return Err(NoPreset::Unread(skipped)); }}
        Preset::from_constants(&constants)
    }}""")
    out.append('}')
    return '\n'.join(out)


def varies(s, fork):
    """Whether a schema depends on a preset's numbers."""
    if s[0] in ('struct', 'deneb'):
        types = fork.deneb if s[0] == 'deneb' else fork
        return varies(types.types[s[1]], types)
    return any(x.sym is not None if isinstance(x, Num) else varies(x, fork) for x in s[1:] if isinstance(x, tuple)) or \
        s[0] == 'container' and any(varies(f, fork) for f in s[1])


def preset_text(s, fork):
    """A schema's AnTT text with the preset `p`: a type that no preset changes is the one of the other modules."""
    k = s[0]
    num = lambda n: str(n[0]) if n.sym is None else n.sym
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return f'{k} {num(s[1])}'
    if k in ('list_of', 'vector_of'):
        return f'{k} ({preset_text(s[1], fork)}) {num(s[2])}'
    if k == 'progressive':
        mask = '[ ' + ', '.join('true' for _ in s[2]) + ' ]' if s[2] else '[]'
        return f'progressive_of ({preset_text(s[1], fork)}) {mask}'
    if k == 'container':
        return f'container (members [ {", ".join(preset_text(f, fork) for f in s[1])} ])'
    if k in ('struct', 'deneb'):
        name = f'{"deneb" if k == "deneb" else fork.name}_{s[1]}'
        if k == 'struct' and s[1].endswith('Fields') and s[1] not in fork.types:
            return f'{name}_with p'
        return f'{name}_with p' if varies(s, fork) else f'{name} false'
    return spec_text(s, fork.name)


def counted(s, fork, out):
    """The bounds in `s` that are a vector's length or a bit vector's: its width depends on them. A vector of vectors
    also has the product of both."""
    if s[0] == 'bit_vector' and s[1].sym:
        out.setdefault(s[1].sym, None)
    if s[0] == 'vector_of' and s[2].sym:
        out.setdefault(s[2].sym, None)
        inner = fork.types[s[1][1]] if s[1][0] == 'struct' else s[1]
        if inner[0] == 'vector_of' and inner[2].sym:
            out.setdefault(f'{s[2].sym} * {inner[2].sym}', None)
    for x in s[1:]:
        for y in x if isinstance(x, list) else [x]:
            if isinstance(y, tuple) and y and isinstance(y[0], str):
                counted(y, fork, out)
    return out


def emit_presets(source, builder, rust=''):
    forks = [resolved(source, name, builder) for name in ('deneb', 'electra', 'fulu', 'gloas') + OLD]
    out, laws, used = [], [], set()
    for fork in forks:
        for ty, s, fields in definitions(fork):
            # A progressive container's own schema is over the container of its fields.
            inner = fork.types[ty][1] if s[0] == 'progressive' and s[1][0] == 'struct' and s[1][1] == ty + 'Fields' else s
            if not varies(inner, fork):
                continue
            names = f'\n-- {", ".join(fields)}' if fields and s[0] == 'container' else ''
            text = preset_text(s, fork)
            used.update(re.findall(r'\b((?:%s)_\w+) false' % '|'.join(FORKS), text))
            used.add(f'{fork.name}_{ty}')
            out.append(f'{names}\nabbrev pub {fork.name}_{ty}_with : Numbers → Schema\n{fork.name}_{ty}_with p = {text}')
            laws.append(f'\npub {fork.name}_{ty}_is : (minimal : Bool) → {fork.name}_{ty}_with (known minimal) ≡ {fork.name}_{ty} minimal\n'
                        f'unfolding {" ".join(sorted(FORMULAS))}\n'
                        f'{fork.name}_{ty}_is false = refl\n{fork.name}_{ty}_is true = refl')
    presets = forks[3].presets
    fields = {n: n.lower() for n in NAMES}
    counts = {}
    for fork in forks:
        for name in fork.order:
            counted(fork.types[name], fork, counts)
    width = 118
    head = [PRESETS_HEAD.replace('@COMMIT@', COMMIT)]
    for module, prefix in (('package.Rattle.ssz.specs', True), ('package.Rattle.ssz.specs.Forks', False)):
        names = sorted(u for u in used if u.startswith('deneb_') == prefix)
        head.append(f'from {module} use {", ".join(names)}')
    head.append('\n-- The numbers of a preset that the schemas depend on, by the names of consensus-specs in lower case.\npub record Numbers : Type 0 where')
    head += [f'    pub {f} : ℕ' for f in fields.values()]
    for name, (source_text, text) in FORMULAS.items():
        head.append(f'\n-- {source_text}\nunfoldable pub {name} : Numbers → ℕ\n{name} p = {text}')
    head.append('\n-- A length that a fixed width depends on: with each short of 2 ^ 22, every fixed part is short of 2 ^ 32.\n'
                'abbrev pub Count : ℕ → Type 0\nCount n = (0 < n) × (n < 2 ^ 22)\n\n'
                '-- What the native structs ask of a preset. No limit of a list is in it: every limit is supported.\n'
                'abbrev pub Good : Numbers → Type 0\nGood p =\n    ' + ' ×\n    '.join(f'Count {c if c.startswith("(") and "*" not in c else c if "*" not in c else "(" + c + ")"}' for c in counts))
    args = ' '.join(f'n{i}' for i in range(len(fields)))
    head.append(f'\n-- The numbers, in the order of the fields of `Preset`.\nabbrev pub numbers : ({args} : ℕ) → Numbers\nnumbers {args} = record {{ ' +
                '; '.join(f'{f} = n{i}' for i, f in enumerate(fields.values())) + ' }')
    for preset in ('mainnet', 'minimal'):
        head.append(f'\nabbrev pub {preset}_numbers : Numbers\n{preset}_numbers = record {{ ' + '; '.join(f'{f} = {presets[preset][n]}' for n, f in fields.items()) + ' }')
    head.append('\nabbrev pub known : Bool → Numbers\nknown minimal = elim minimal [ false ↦ mainnet_numbers | true ↦ minimal_numbers ]')
    if rust == '--preset-proofs':
        return print(preset_proofs(fields, counts))
    if rust:
        return print(preset_rust(fields, presets, counts))
    # The file: which constants the numbers are.
    for n in list(NAMES) + list(PINNED):
        head.append(f'\nabbrev pub {n} : List ℕ\n{n} = [ {", ".join(str(ord(c)) for c in n)} ]')
    head.append('\n-- Each number is what the constants give its name.\nabbrev pub Named : Env → Numbers → Type 0\nNamed env p =\n    ' +
                ' ×\n    '.join(f'(lookup {n} env ≡ some p.{f})' for n, f in fields.items()))
    head.append("\n-- These are part of a Rust type, such as `[u8; 256]`: constants that name another value make no preset.\n"
                'abbrev pub Kept : List ℕ → ℕ → Env → Type 0\nKept name n env = elim (lookup name env) [ none ↦ Unit {0} | some v ↦ v ≡ n ]\n\n'
                'abbrev pub Pinned : Env → Type 0\nPinned env = ' + ' × '.join(f'Kept {n} {presets["mainnet"][n]} env' for n in PINNED))
    head.append('\n-- The bounds that are computed from the numbers fit a `usize` of `bits` bits.\nabbrev pub Computed : ℕ → Numbers → Type 0\nComputed bits p =\n    ' +
                ' ×\n    '.join(f'({n} p < 2 ^ bits)' for n in FORMULAS))
    head.append('\n-- So do the numbers.\nabbrev pub Fit : ℕ → Numbers → Type 0\nFit bits p =\n    ' +
                ' ×\n    '.join([f'(p.{f} < 2 ^ bits)' for f in fields.values()] + ['Computed bits p']))
    head.append('\n-- A factor is at most its product with one that is not 0.\npub le-mul_of_pos : (a b : ℕ) → (b ≡ 0 → ⊥) → a ≤ a * b\n'
                'le-mul_of_pos a zero pos = absurd (pos refl)\nle-mul_of_pos a (suc b) pos = grind')
    each = lambda x: ' '.join(f'{x}.{f}' for f in fields.values())
    head.append(f'\n-- The constants say which numbers they are.\npub named_same : (env : Env) (p q : Numbers) → Named env p → Named env q → p ≡ q\nnamed_same env p q a b =\n'
                f'    let same : (m n : ℕ) (o : Option ℕ) → o ≡ some m → o ≡ some n → m ≡ n = λ m n o x y. grind only (x, y) in\n'
                f'    let e : numbers {each("p")} ≡ numbers {each("q")} = rw ({", ".join(f"same p.{f} q.{f} (lookup {n} env) a.{i} b.{i}" for i, (n, f) in enumerate(fields.items()))}) refl in e')
    head.append('\n-- The constants of a preset, by name.\nabbrev pub constants : Numbers → Env\nconstants p = [ ' + ', '.join(f'({n}, p.{f})' for n, f in fields.items()) + ' ]')
    print('\n'.join(head + out + ['\n-- At the numbers of mainnet and of the minimal preset, each is the schema of the other modules.'] + laws))


def emit_fork(source, name, builder):
    fork = resolved(source, name, builder)
    spec, rust = [], []
    if name in OLD:
        spec.append(f'\n-- {name} takes from Deneb: {", ".join(fork.shared)}')
    for ty, s, fields in definitions(fork):
        names = f'\n-- {", ".join(fields)}' if fields and s[0] == 'container' else ''
        spec.append(f'{names}\nabbrev pub {name}_{ty} : Bool → Schema\n{name}_{ty} minimal = {spec_text(s, name)}')
        doc = STATE_DOC if ty == 'BeaconState' and name not in ('phase0', 'gloas') else ''
        rust.append(f'\n{doc}#[total]\npub fn {name}_{snake(ty)}(minimal: bool) -> Schema\n'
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

REFINE_PRESETS_HEAD = '''-- Generated by tools/forks.py from ethereum/consensus-specs v1.7.0 (@COMMIT@) and ethereum/builder-specs. Do not edit.
-- Every type that a preset changes, at every preset that the native structs support (`Good`): each is in the domain where
-- our model is proved equal to EthLib's (`Covered`), and is a valid schema. So each `_covered` theorem holds of it.
from std.Bool use false
from std.Path use refl
from native.List use replicate
from Rattle.ssz.specs use Valid, NativeSchema
from Rattle.ssz.specs.Progressive use norm_schema
from Refine.Progressive use EnvelopeDomain
use Refine.Domain as D
'''

SHAPES_HEAD = '''// Generated by tools/forks.py from consensus-specs v1.7.0. Do not edit.
use rattle_ssz::Schema::{self, *};

/// A type's schema, where `n` gives the value of an expression over a preset's constants.
pub fn schema(fork: &str, name: &str, n: &dyn Fn(&str) -> usize) -> Schema {
    match (fork, name) {'''

PRESET_PROOFS_HEAD = '''-- The answers to the goals of src/preset.rt. Generated by tools/forks.py. Do not edit.
from RattleGenerated.Prelude use ThisTarget
mod Preset ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.ssz.crate.needs as needs
from std.List use map
from std.Path use subst, refl
from std.Path use ◌≡◌
from Prim.Native.Nat use ◌+◌, ◌*◌, ◌<◌, ◌^◌
from RattleSpecs.ThisTarget use usize_bits
from RattleStatements.ThisTarget use usize_bits_cases
from std.Logic use inl, inr
from Rattle.ssz.specs.Presets use numbers, Named, Good, Fit, named_same, le-mul_of_pos, ptc_window
'''

PRESET_RUST_HEAD = '''#![dialect(Rust)]

//! The numbers of a network preset. Generated by tools/forks.py from consensus-specs v1.7.0. Do not edit.

ghost { from std.List use map };
ghost { use Rattle.ssz.specs.Presets };
ghost { use Rattle.ssz.specs.Expr };

use crate::expr::{copy_bytes, load_preset, lookup};

/// Why some constants make no preset, by the name to look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoPreset {
    /// The constants don't have this name.
    Missing(&'static [u8]),
    /// The native structs can't hold this number, or what is computed from it.
    Unsupported(&'static [u8]),
    /// So many lines of the file have no name and number.
    Unread(usize),
}

/// The value of a name, when it fits a `usize`.
#[total]
fn number(name: &[u8], constants: &[(Vec<u8>, u64)]) -> Option<usize>
    ensures { elim result [ Some n ↦ Expr.lookup name.now (map (λ x. (x.0, x.1)) constants.now) ≡ Some n | None ↦ ((n : ℕ) → n < 2 ^ usize_bits → Expr.lookup name.now (map (λ x. (x.0, x.1)) constants.now) ≡ Some n → ⊥) ] }
{
    let Some(n) = lookup(name, constants) else { return None; };
    let m = n as usize;
    if m as u64 != n { None } else { Some(m) }
}

/// Whether a name is absent or has this value.
#[total]
fn kept(name: &[u8], value: u64, constants: &[(Vec<u8>, u64)]) -> bool
    ensures { (result ≡ true) ↔ Presets.Kept name.now value (map (λ x. (x.0, x.1)) constants.now) }
{
    match lookup(name, constants) { Some(n) => n == value, None => true }
}

/// Whether a length is one that the native structs support.
#[total]
fn count(n: usize) -> bool
    ensures { (result ≡ true) ↔ Presets.Count n }
{
    n > 0 && n < 4194304
}

/// A product, when it fits a `usize`.
#[total]
fn product(a: usize, b: usize) -> Option<usize>
    ensures { elim result [ Some n ↦ n ≡ a * b | None ↦ (a * b < 2 ^ usize_bits → ⊥) ] }
{
    a.checked_mul(b)
}

'''

PRESETS_HEAD = '''-- Every fork's schemas that depend on a preset, as functions of the preset's numbers: generated by tools/forks.py from
-- ethereum/consensus-specs v1.7.0 (@COMMIT@). `X_with (known minimal)` is the schema `X minimal` of specs/Lib.antt and
-- specs/Forks.antt, which each `X_is` proves. A type that isn't here has no number that a preset may change.
from Prim.Native.Nat use ℕ, zero, suc, ◌+◌, ◌*◌, ◌/◌, ◌<◌, ◌≤◌, ◌^◌
from package.Rattle.ssz.specs use Schema, boolean, unsigned, byte_vector, byte_list,
    bit_vector, bit_list, vector_of, list_of, container, members, progressive_of
from std.Bool use Bool, false, true
from std.List use List, [], ◌∷◌
from std.Path use ◌≡◌, refl
from std.Option use Option, none, some
from package.Rattle.ssz.specs.Expr use Env, lookup'''

RUST_HEAD = '''#![dialect(Rust)]

ghost { use Rattle.ssz.specs.Forks };
ghost { use Rattle.ssz.specs.Flags };

use crate::Schema::{self, *};
use crate::expr::copy_schema;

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
}

/// The schema of a beacon state with its two epoch participation fields as consensus-specs has them, `List(Uint8, _)`.
/// It is for the states of Altair to Fulu, under any preset, and for nothing else: it goes by the fields' places, the 16th
/// and 17th. Those states have `ByteList(_)` there, as EthLib does, which `to_json` writes as hex. Under this schema
/// `to_json` writes, and `from_json` reads, the list of decimal strings of consensus-specs and the beacon API, and
/// `views::reencode_view` carries the fields to Gloas. Bytes and roots are the same: refine/Flags.antt proves it. A value has
/// `Uint8`s in place of `Bytes`, so decode under this schema what you write with it. A state of phase0 or Gloas has no
/// `ByteList` there, and comes back as it is.
#[total]
pub fn participation_as_numbers(state: &Schema) -> Schema
    ensures { result ≡ Flags.participation_as_numbers state.now }
{
    let Container(fields) = state else { return copy_schema(state); };
    let mut out = Vec::new();
    let mut rest = fields.as_slice();
    while !rest.is_empty() {
        let (field, more) = rest.split_first().unwrap();
        out.push(match field {
            ByteList(n) if out.len() == 15 || out.len() == 16 => list(Uint8, *n),
            _ => copy_schema(field),
        });
        rest = more;
    }
    Container(out)
}'''

STATE_DOC = '''/// `to_json` writes the two epoch participation fields as hex, as EthLib has byte lists there: for the numbers of
/// consensus-specs and the beacon API, use the schema that `participation_as_numbers` makes of this one.
'''


def main():
    mode = sys.argv[3] if len(sys.argv) > 3 else ''
    if mode not in ('--spec', '--rust', '--refine', '--presets', '--preset-rust', '--preset-proofs', '--shapes', '--refine-presets'):
        sys.exit('usage: tools/forks.py CONSENSUS_SPECS BUILDER_SPECS --spec|--rust|--refine|--presets|--preset-rust|--preset-proofs|--shapes|--refine-presets')
    source, builder = Path(sys.argv[1]), Path(sys.argv[2])
    if mode == '--refine-presets':
        return emit_refine_presets(source, builder)
    if mode == '--shapes':
        return emit_shapes(source, builder)
    if mode.startswith('--preset'):
        return emit_presets(source, builder, mode if mode != '--presets' else '')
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
