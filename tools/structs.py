#!/usr/bin/env python3
"""Generate native SSZ structs, their spec lemmas and their proofs: for the consensus forks from the schemas of
specs/Lib.antt and specs/Forks.antt, and for any other types from a description in tools/structs/.

    python3 tools/structs.py              # every fork and every description
    python3 tools/structs.py examples     # one of them

For a fork or a description NAME, writes src/structs/NAME.rt (the types and their codecs), specs/StructsNAME.antt
(one write, read, reject and root lemma per type, each an instance of the generic lemmas of specs/Structs.antt,
specs/StructsList.antt and specs/StructsExotic.antt) and proofs/StructsNAME.antt (the answers to the goals Rattle
leaves); a description also gets specs/NAMETypes.antt, its schemas. A new type costs no hand proof. A description
(see read_description) lists containers, unions and progressive types; a new one needs `pub mod NAME;` in
src/structs.rt, its two spec modules in specs/Lib.antt and its proof module in proofs/Lib.antt.
"""
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Deneb's field names, in order, from consensus-specs. The later forks' are in specs/Forks.antt's comments.
FIELDS = {
    'Fork': ['previous_version', 'current_version', 'epoch'],
    'Checkpoint': ['epoch', 'root'],
    'Eth1Data': ['deposit_root', 'deposit_count', 'block_hash'],
    'BeaconBlockHeader': ['slot', 'proposer_index', 'parent_root', 'state_root', 'body_root'],
    'SignedBeaconBlockHeader': ['message', 'signature'],
    'ProposerSlashing': ['signed_header_1', 'signed_header_2'],
    'AttestationData': ['slot', 'index', 'beacon_block_root', 'source', 'target'],
    'IndexedAttestation': ['attesting_indices', 'data', 'signature'],
    'AttesterSlashing': ['attestation_1', 'attestation_2'],
    'Attestation': ['aggregation_bits', 'data', 'signature'],
    'DepositData': ['pubkey', 'withdrawal_credentials', 'amount', 'signature'],
    'Deposit': ['proof', 'data'],
    'VoluntaryExit': ['epoch', 'validator_index'],
    'SignedVoluntaryExit': ['message', 'signature'],
    'SyncAggregate': ['sync_committee_bits', 'sync_committee_signature'],
    'Withdrawal': ['index', 'validator_index', 'address', 'amount'],
    'ExecutionPayload': ['parent_hash', 'fee_recipient', 'state_root', 'receipts_root', 'logs_bloom', 'prev_randao',
                         'block_number', 'gas_limit', 'gas_used', 'timestamp', 'extra_data', 'base_fee_per_gas',
                         'block_hash', 'transactions', 'withdrawals', 'blob_gas_used', 'excess_blob_gas'],
    'BLSToExecutionChange': ['validator_index', 'from_bls_pubkey', 'to_execution_address'],
    'SignedBLSToExecutionChange': ['message', 'signature'],
    'BeaconBlockBody': ['randao_reveal', 'eth1_data', 'graffiti', 'proposer_slashings', 'attester_slashings',
                        'attestations', 'deposits', 'voluntary_exits', 'sync_aggregate', 'execution_payload',
                        'bls_to_execution_changes', 'blob_kzg_commitments'],
    'BeaconBlock': ['slot', 'proposer_index', 'parent_root', 'state_root', 'body'],
    'SignedBeaconBlock': ['message', 'signature'],
    'Validator': ['pubkey', 'withdrawal_credentials', 'effective_balance', 'slashed', 'activation_eligibility_epoch',
                  'activation_epoch', 'exit_epoch', 'withdrawable_epoch'],
    'SyncCommittee': ['pubkeys', 'aggregate_pubkey'],
    'ExecutionPayloadHeader': ['parent_hash', 'fee_recipient', 'state_root', 'receipts_root', 'logs_bloom',
                               'prev_randao', 'block_number', 'gas_limit', 'gas_used', 'timestamp', 'extra_data',
                               'base_fee_per_gas', 'block_hash', 'transactions_root', 'withdrawals_root',
                               'blob_gas_used', 'excess_blob_gas'],
    'HistoricalSummary': ['block_summary_root', 'state_summary_root'],
    'BeaconState': ['genesis_time', 'genesis_validators_root', 'slot', 'fork', 'latest_block_header', 'block_roots',
                    'state_roots', 'historical_roots', 'eth1_data', 'eth1_data_votes', 'eth1_deposit_index',
                    'validators', 'balances', 'randao_mixes', 'slashings', 'previous_epoch_participation',
                    'current_epoch_participation', 'justification_bits', 'previous_justified_checkpoint',
                    'current_justified_checkpoint', 'finalized_checkpoint', 'inactivity_scores',
                    'current_sync_committee', 'next_sync_committee', 'latest_execution_payload_header',
                    'next_withdrawal_index', 'next_withdrawal_validator_index', 'historical_summaries'],
}


DENEB_FIELDS = dict(FIELDS)

# The types this run generates, in dependency order.
TYPES = sys.argv[1:] or ['Fork', 'Checkpoint', 'Eth1Data', 'BeaconBlockHeader', 'SignedBeaconBlockHeader',
                         'ProposerSlashing', 'AttestationData', 'DepositData', 'Deposit', 'VoluntaryExit',
                         'SignedVoluntaryExit', 'Withdrawal', 'BLSToExecutionChange', 'SignedBLSToExecutionChange',
                         'Validator', 'HistoricalSummary']


# ---- schemas, parsed from specs/Lib.antt

def parse_schemas():
    text = (ROOT / ('specs/Lib.antt' if F == 'deneb' else 'specs/Forks.antt')).read_text()
    out = {name: parse(body) for name, body in re.findall(rf'^{F}_(\w+) minimal = (.*)$', text, re.M)}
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
            assert take() == 'cond' and take() == 'minimal'
            a, b = int(take()), int(take())
            assert take() == ')'
            return (a, b)
        n = int(take())
        return (n, n)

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
        if t.startswith(F + '_'):
            assert take() == 'minimal'
            return ('struct', t[len(F) + 1:])
        raise ValueError(t)

    return expr()


F, SM = 'deneb', 'specs.'
SCHEMAS, _ = parse_schemas()

# A deposit's Merkle proof: 33 roots, as `DepositProof`, a type of one width whose every value writes.
DEPOSIT_PROOF = ('vector_of', ('byte_vector', (32, 32)), (33, 33))


def num_spec(n):
    a, b = n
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
        return f'{k} ({spec(s[1], minimal)}) {num_spec(s[2])}'.replace(' minimal ', f' {minimal} ')
    if k == 'prog':
        return f'progressive_of ({spec(s[1], minimal)}) []'
    if k == 'struct':
        return f'{F}_{s[1]} {minimal}'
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
    rt.append(f'        self.{names[-1]}.put(rest);')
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
    chain = f'k{n - 2}'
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
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return s[1][0] != s[1][1]
    if k in ('list_of', 'vector_of'):
        return preset(s[1]) or s[2][0] != s[2][1]
    if k == 'prog':
        return preset(s[1])
    if k == 'struct':
        return any(preset(f) for f in parts(s[1]))
    return False


def width(s):
    """The width of a schema of fixed size, as (minimal, mainnet), or None."""
    k = s[0]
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


def num_rt(n):
    a, b = n
    return str(a) if a == b else f'pick(minimal, {a}, {b})'


def num_sp(n, m):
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
        return f'var_list_size(&self.{f}, {lim(s[2])}, minimal)', 'var_list_size', True
    if k == 'list_checked':
        return f'checked_list_size(&self.{f}, {lim(s[2])}, minimal)', 'checked_list_size', True
    if k == 'vector_checked' and not CACHED:
        return f'checked_vector_size(&self.{f}, {lim(s[2])}, minimal)', 'checked_vector_size', True
    return f'self.{f}.size_at(minimal)', 'size_at', False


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
        return f'write_var_list(&self.{f}, {lim(s[2])}, minimal, out)', 'write_var_list', True, False
    if k == 'list_checked':
        return f'write_checked_list(&self.{f}, {lim(s[2])}, minimal, out)', 'write_checked_list', True, False
    if k == 'vector_checked' and not CACHED:
        return f'write_checked_vector(&self.{f}, {lim(s[2])}, minimal, out)', 'write_checked_vector', True, False
    return f'self.{f}.write_at(minimal, out)', 'write_at', False, False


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
        return f'{rtype(s).replace("Kept<", "Kept::<", 1)}::read_at({x}, minimal)', 'read_at'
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
        return f'read_var_list({x}, {lim(s[2])}, minimal)', 'read_var_list'
    if k == 'list_checked':
        return f'read_checked_list({x}, {lim(s[2])}, minimal)', 'read_checked_list'
    if k == 'vector_checked':
        return f'read_checked_vector({x}, {lim(s[2])}, minimal)', 'read_checked_vector'
    return f'{s[1]}::read_at({x}, minimal)', 'read_at'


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
        return f'var_list_root(&self.{f}, {lim(s[2])}, minimal)', 'var_list_root', True, True
    if k == 'list_checked':
        return f'checked_list_root(&self.{f}, {lim(s[2])}, minimal)', 'checked_list_root', True, True
    if k == 'vector_checked':
        return f'checked_vector_root(&self.{f}, {lim(s[2])}, minimal)', 'checked_vector_root', True, True
    return f'self.{f}.root_at(minimal)', 'root_at', True, False


def cons_eq(n):
    """`[ v0, … ] ≡ [ w0, … ]` from `y0 : v0 ≡ w0`, …."""
    out = 'refl'
    for i in reversed(range(n)):
        out = f'ap₂ (λ a l. a ∷ l) y{i} ({out})'
    return out


def rspec(t):
    """A schema's AnTT text as a Rattle contract writes it."""
    return re.sub(r'\b(unsigned|byte_vector|byte_list|bit_vector|bit_list|boolean|list_of|vector_of|progressive_of)\b', r'specs.\1', t).replace(F + '_', SM + F + '_')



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
        return f'plan_var_list(&self.{f}, {lim(s[2])}, minimal, plan)', 'plan_var_list'
    if k == 'list_checked':
        return f'plan_checked_list(&self.{f}, {lim(s[2])}, minimal, plan)', 'plan_checked_list'
    if k == 'vector_checked' and not CACHED:
        return f'plan_checked_vector(&self.{f}, {lim(s[2])}, minimal, plan)', 'plan_checked_vector'
    return f'self.{f}.plan_at(minimal, plan)', 'plan_at'

def plus(terms):
    return ' + '.join(terms)


def checked_type(name, variable_item, fixed_item=False):
    fields = SCHEMAS[name][1]
    names = FIELDS[name]
    assert len(fields) == len(names), name
    n = len(fields)
    d = depth(n)
    pre = any(preset(f) for f in fields)
    ws = [width(f) for f in fields]
    ptrs = [i for i in range(n) if ws[i] is None]
    head = (sum(4 if w is None else w[0] for w in ws), sum(4 if w is None else w[1] for w in ws))
    # A progressive container's struct: the codec of the container inside it, which exotic_type wraps.
    direct = SCHEMAS[name][0] == 'pcontainer'
    S = f'{SM}{F}_{name}{"Fields" if direct else ""} minimal'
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
    rt.append(f'    #[total]\n    pub(crate) fn size_at(&self, minimal: bool) -> Result<usize, Error>\n'
              f'        ensures {{ let w = specs.write_value ({S}) self.now in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{')
    for i, (f, s) in enumerate(zip(names, fields)):
        c = size_call(s, f, None)
        if c is None:
            rt.append(f'        self.{f}.valid();')
            zfacts[i] = ('valid', zn.call('valid'))
            continue
        picks = [zn.call('pick') for _ in range(c[0].count('pick('))]
        derefs = [zn.call('deref')] if c[2] else []
        cn = zn.call(c[1])
        okn, errn = zn.ok(c[1])
        zorder.append(('size', i, zn.matches))
        rt.append(f'        let n{i} = match {c[0]} {{ Ok(n) => n, Err(e) => return Err(e) }};')
        chk = None
        if ws[i] is not None:
            wr_ = num_rt(ws[i])
            if 'pick(' in wr_:
                pk = zn.call('pick')
                chk = (f'if-n{i}-pick', pk)
            else:
                chk = (f'if-n{i}-ne{wr_}', None)
            rt.append(f'        if n{i} != {wr_} {{ return Err(Error::Length); }}')
        zfacts[i] = ('size', cn, okn, picks + derefs, chk, errn)
    prev = num_rt(head)
    hpick = None
    adds = []
    for j, i in enumerate(ptrs):
        if j == 0 and 'pick(' in prev:
            hpick = zn.call('pick')
        an_ = zn.call('add')
        aok, aerr = zn.ok('add')
        adds.append((an_, aok))
        zorder.append(('add', j, zn.matches, an_, aerr, i))
        rt.append(f'        let t{j} = match crate::add({prev}, n{i}) {{ Ok(t) => t, Err(e) => return Err(e) }};')
        prev = f't{j}'
    if not ptrs and 'pick(' in prev:
        hpick = zn.call('pick')
    rt.append(f'        Ok({prev})\n    }}\n')

    # write
    wn = Names()
    rt.append(f'    #[total]\n    pub(crate) fn write_at(&self, minimal: bool, out: &mut Vec<u8>)\n'
              f'        requires {{ (specs.write_value ({S}) self.now).0 }}\n'
              f'        ensures {{ out.new ≡ out.old ++ (specs.write_value ({S}) self.now).1 }}\n    {{')
    wfacts = []    # (kind, known name, field index)
    offs = []      # per pointer j: the known facts that give its offset
    for i, (f, s) in enumerate(zip(names, fields)):
        if ws[i] is None:
            j = ptrs.index(i)
            if j == 0:
                if head[0] == head[1]:
                    rt.append(f'        crate::append_bytes(out, &crate::encode_uint32({head[0]}));')
                    enc = wn.call('encode_uint32')
                    offs.append(('const', enc))
                else:
                    pk = 'pick-o0'
                    rt.append(f'        let o0 = {num_rt(head)};')
                    rt.append(f'        crate::append_bytes(out, &crate::encode_uint32(o0 as u32));')
                    enc = wn.call('encode_uint32')
                    offs.append(('pick', enc, pk))
            else:
                q = ptrs[j - 1]
                c = size_call(fields[q], names[q], None)
                spk = []
                for _ in range(c[0].count('pick(')):
                    spk.append(wn.call('pick'))
                    wfacts.append(('pick', spk[-1], q))
                sc = wn.call(c[1])
                sd = wn.call('deref') if c[2] else None
                okn, errn = wn.ok(c[1])
                mn = wn.call('match-' + c[1])
                rt.append(f'        let s{j} = match {c[0]} {{ Ok(n) => n, Err(_) => 0 }};')
                prevo = 'o0' if j == 1 and head[0] != head[1] else (str(head[0]) if j == 1 else f'o{j - 1}')
                ad = wn.call('add')
                aokn, aerrn = wn.ok('add')
                amn = wn.call('match-add')
                rt.append(f'        let o{j} = match crate::add({prevo}, s{j}) {{ Ok(t) => t, Err(_) => 0 }};')
                rt.append(f'        crate::append_bytes(out, &crate::encode_uint32(o{j} as u32));')
                enc = wn.call('encode_uint32')
                offs.append(('add', enc, q, sc, okn, errn, mn, ad, aokn, aerrn, amn, j, sd, spk))
            wfacts.append(('append', wn.call('append_bytes'), i))
        else:
            c = write_call(s, f)
            ex = []
            for _ in range(c[0].count('pick(')):
                ex.append(wn.call('pick'))
                wfacts.append(('pick', ex[-1], i))
            if c[2]:
                ex.append(wn.call('deref'))
                wfacts.append(('deref', ex[-1], i))
            wfacts.append(('fixed' if c[3] else 'write', wn.call(c[1]), i, ex))
            rt.append(f'        {c[0]};')
    for i in ptrs:
        c = write_call(fields[i], names[i])
        ex = []
        for _ in range(c[0].count('pick(')):
            ex.append(wn.call('pick'))
            wfacts.append(('pick', ex[-1], i))
        if c[2]:
            ex.append(wn.call('deref'))
            wfacts.append(('deref', ex[-1], i))
        wfacts.append(('fixed' if c[3] else 'write', wn.call(c[1]), i, ex))
        rt.append(f'        {c[0]};')
    rt.append('    }\n')

    # read
    dn = Names()
    rt.append(f'    #[total]\n    pub(crate) fn read_at(bytes: &[u8], minimal: bool) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({S}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{')
    rt.append('        if bytes.len() > u32::MAX as usize { return Err(Error::Overflow); }')
    wl = ', '.join('None' if w is None else f'Some({num_rt(w)})' for w in ws)
    wpicks = [dn.call('pick') for _ in range(wl.count('pick('))]
    rt.append(f'        let widths = [{wl}];')
    dn.call('parse_fields')
    dn.ok('parse_fields')
    rt.append('        let parts = match crate::parse_fields(&widths, bytes) { Ok(p) => p, Err(e) => return Err(e) };')
    rt.append(f'        if parts.len() != {n} {{ return Err(Error::Length); }}')
    for i in range(n):
        src = 'parts' if i == 0 else 'rest'
        nxt = '_' if i == n - 1 else 'rest'
        rt.append(f'        let (x{i}, {nxt}) = {src}.split_first().unwrap();')
    # Each field's preset number, named once, so that the claim below and the read's contract say the same.
    lims = {}
    for i, (f, s) in enumerate(zip(names, fields)):
        c = read_call(s, f"x{i}")
        m_ = re.search(r'pick\(minimal, (\d+), (\d+)\)', c[0])
        if m_:
            lims[i] = (m_.group(0), f'(cond minimal {m_.group(1)} {m_.group(2)})')
            rt.append(f'        let lim{i} = {m_.group(0)};')
    def rs_(i):
        t = rspec(spec(fields[i], 'minimal'))
        return t.replace(lims[i][1], f'lim{i}') if i in lims else t
    rt.append(f'        prove! {{ (specs.read_value ({S}) bytes.now).0 → {" × ".join(f"(specs.read_value ({rs_(i)}) x{i}.now.now).0" for i in range(n))} }};')
    dfacts = {}
    for i, (f, s) in enumerate(zip(names, fields)):
        c = read_call(s, f"x{i}")
        if i in lims:
            c = (c[0].replace(lims[i][0], f'lim{i}'),) + tuple(c[1:])
        picks = [f'pick-lim{i}'] if i in lims else []
        cn = dn.call(c[1])
        okn, errn = dn.ok(c[1])
        dfacts[i] = (cn, okn, picks, errn, dn.matches)
        rt.append(f'        let {f} = match {c[0]} {{ Ok(v) => v, Err(e) => return Err(e) }};')
    vmods = ', '.join(cmodel(s, an(f)) for f, s in zip(names, fields))
    rt.append(f'        prove! {{ let r = specs.read_value ({S}) bytes.now in r.0 × (specs.sequence (specs.values [ {vmods} ]) ≡ r.1) }};')
    rt.append(f'        Ok({name} {{ {", ".join(names)} }})\n    }}\n')

    # root
    rn = Names()
    codec_end = len(rt)
    hashed = [] if direct or CACHED else list(zip(names, fields))
    rt.append(f'    #[total]\n    pub(crate) fn root_at(&self, minimal: bool) -> Result<Root, Error>\n'
              f'        ensures {{ elim result [ Ok r ↦ r ≡ specs.root (specs.build_tree ({S}) self.now false []) | Err e ↦ ((specs.write_value ({S}) self.now).0 → ⊥) ] }}\n    {{')
    rfacts = []
    leaves = []
    for i, (f, s) in enumerate(hashed):
        c = root_call(s, f)
        if c[2]:
            ex = []
            for _ in range(c[0].count('pick(')):
                ex.append(rn.call('pick'))
                rfacts.append(('pick', ex[-1]))
            cn = rn.call(c[1])
            if c[3]:
                ex.append(rn.call('deref'))
                rfacts.append(('deref', ex[-1]))
            okn, errn = rn.ok(c[1])
            rfacts.append(('ok', okn, cn, c[1], i, errn, ex, rn.matches))
            rt.append(f'        let r{i} = match {c[0]} {{ Ok(r) => r, Err(e) => return Err(e) }};')
            leaves.append(f'r{i}')
        else:
            leaves.append(c[0])
    # the plain roots are evaluated in the array, after the matches
    for i, (f, s) in enumerate(hashed):
        c = root_call(s, f)
        if not c[2]:
            for _ in range(c[0].count('pick(')):
                rfacts.append(('pick', rn.call('pick')))
            if c[3]:
                rfacts.append(('deref', rn.call('deref')))
            rfacts.append(('plain', rn.call(c[1])))
    rt.append(f'        Ok(merkle(&[{", ".join(leaves)}], {d}))\n    }}\n')

    # plan: the fields' nodes in a plan of hashes, reduced to the container's node, or put along a progressive one's spine
    codec_plan = len(rt)
    SP = f'{SM}{F}_{name} minimal'
    rt.append(f'    /// The value as a node in a plan of hashes, when it writes.\n    #[total]\n    pub(crate) fn plan_at(&self, minimal: bool, plan: &mut Plan) -> Ref\n'
              f'        requires {{ specs.Sound plan.old × (specs.write_value ({SP}) self.now).0 }}\n'
              f'        ensures {{ specs.Builds plan.old plan.new result (specs.root (specs.build_tree ({SP}) self.now false [])) }}\n    {{')
    pn = Names()
    pfacts = []
    for i, (f, s_) in enumerate(zip(names, fields)):
        c = plan_call(s_, f)
        code_ = c[0]
        picks = [pn.call('pick') for _ in range(code_.count('pick('))]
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

    if direct or CACHED:
        del rt[codec_end:codec_plan]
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
    mp = 'minimal: bool' if pre else ''
    ma = 'minimal' if pre else 'false'
    Sp = S if pre else f'{SM}{F}_{name} false'
    rt.append(f'    /// The SSZ bytes of the value, if it has them.\n    #[total]\n    pub fn ssz_encode(&self{", " + mp if mp else ""}) -> Result<Vec<u8>, Error>\n'
              f'        ensures {{ let w = specs.write_value ({Sp}) self.now in elim result [ Ok b ↦ w.0 × (b ≡ w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{\n'
              f'        let n = match self.size_at({ma}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
              f'        let mut out = Vec::with_capacity(n);\n        self.write_at({ma}, &mut out);\n        Ok(out)\n    }}\n')
    rt.append(f'    /// The same bytes, added to the end of `out`. An error leaves `out` as it was.\n    #[total]\n    pub fn ssz_append(&self{", " + mp if mp else ""}, out: &mut Vec<u8>) -> Result<(), Error>\n'
              f'        ensures {{ let w = specs.write_value ({Sp}) self.now in elim result [ Ok _ ↦ w.0 × (out.new ≡ out.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (out.new ≡ out.old) ] }}\n    {{\n'
              f'        match self.size_at({ma}) {{ Ok(n) => out.reserve(n), Err(e) => return Err(e) }}\n'
              f'        self.write_at({ma}, out);\n        Ok(())\n    }}\n')
    rt.append(f'    /// The value whose SSZ bytes these are, if they are one.\n    #[total]\n    pub fn ssz_decode(bytes: &[u8]{", " + mp if mp else ""}) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({Sp}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{\n'
              f'        {name}::read_at(bytes, {ma})\n    }}\n')
    # The plan of hashes, from the fields: the wide kernel batches every level of the whole tree.
    body_ = (f'        let n = match self.size_at({ma}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
             f'        let mut plan = start(n);\n'
             f'        let r = self.plan_at({ma}, &mut plan);\n'
             f'        Ok(finish(plan, r, crate::lanes::WIDE))\n')
    rt.append(f'    /// The hash tree root of the value, if it has one.\n    #[total]\n    pub fn hash_tree_root(&self{", " + mp if mp else ""}) -> Result<Root, Error>\n'
              f'        ensures {{ let writes = (specs.write_value ({Sp}) self.now).0 in elim result [ Ok r ↦ writes × (r ≡ specs.root (specs.build_tree ({Sp}) self.now false [])) | Err e ↦ (writes → ⊥) ] }}\n    {{\n'
              + body_ + '    }\n}\n')
    if direct:
        del rt[codec_end:]
    if variable_item:
        rt.append(f'impl Variable for {name} {{\n    ghost schema = {{ λ m. {SM}{F}_{name} m }};\n    ghost value = {{ λ it. it }};\n\n'
                  f'    #[total]\n    fn facts(minimal: bool) {{}}\n\n'
                  f'    #[total]\n    fn size(&self, minimal: bool) -> Result<usize, Error> {{\n        self.size_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{\n        self.write_at(minimal, out);\n    }}\n\n'
                  f'    #[total]\n    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{\n        {name}::read_at(bytes, minimal)\n    }}\n\n'
                  f'    #[total]\n    fn root(&self, minimal: bool) -> Result<Root, Error> {{\n        self.root_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn plan(&self, minimal: bool, plan: &mut Plan) -> Ref {{\n        self.plan_at(minimal, plan)\n    }}\n\n'
                  f'    #[total]\n    fn native(&self) {{\n        self.native_at();\n    }}\n}}\n')

    if CACHED:
        del rt[native_start:]

    if fixed_item:
        wrt = num_rt(head)
        rt.append(f'impl Checked for {name} {{\n    ghost schema = {{ λ m. {SM}{F}_{name} m }};\n    ghost value = {{ λ it. it }};\n'
                  f'    ghost width = {{ λ m. cond m {head[0]} {head[1]} }};\n\n'
                  f'    #[total]\n    fn width(minimal: bool) -> usize {{\n        pick(minimal, {head[0]}, {head[1]})\n    }}\n\n'
                  f'    #[total]\n    fn size(&self, minimal: bool) -> Result<usize, Error> {{\n        let _ = &self.{names[0]};\n'
                  f'        match self.size_at(minimal) {{\n            Ok(n) => return Ok(n),\n            Err(e) => return Err(e),\n        }}\n    }}\n\n'
                  f'    #[total]\n    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{\n        self.write_at(minimal, out);\n    }}\n\n'
                  f'    #[total]\n    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{\n        {name}::read_at(bytes, minimal)\n    }}\n\n'
                  f'    #[total]\n    fn root(&self, minimal: bool) -> Result<Root, Error> {{\n        self.root_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn plan(&self, minimal: bool, plan: &mut Plan) -> Ref {{\n        self.plan_at(minimal, plan)\n    }}\n\n'
                  f'    #[total]\n    fn native(&self) {{\n        self.native_at();\n    }}\n}}\n')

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
    T = f'{F}_{name}{"Fields" if direct else ""}'
    clauses = ['false', 'true'] if pre else ['m']

    def clause(lemma, args, text):
        out = []
        for c in clauses:
            t = text if c == 'm' else re.sub(r'\bm\b', c, text)
            out.append(f'{lemma} {c} {args} =\n{t}')
        return '\n'.join(out)

    ss_txt = '[ ' + ', '.join(sch) + ' ]'
    # The validity of a union or a progressive type is no computation for `grind only`: its lemma says it.
    vtt = ', '.join(['tt'] + [f'{F}_{e}_valid m' for e in reachable_exotic(fields)])
    oks = [f'o{i}' for i in range(n)]
    fits = [f'grind (small)' if W[i] is None else f'l{i}' for i in range(n)]
    lens = [f'l{i}' for i in range(n) if W[i] is not None]
    hargs = ' '.join(f'o{i}' + (f' l{i}' if W[i] is not None else '') for i in range(n))
    sp.append(f'-- {name}\n')
    sp.append(f'pub {T}_write : (m : Bool) ({vars_} : Value) →\n    {" ".join(hyps)}\n    {total} < 2 ^ 32 →\n'
              f'    let w = write_value ({T} m) (sequence (values {vs})) in w.0 × (w.1 ≡ {wire}) × (length w.1 ≡ {total})\n' +
              clause(f'{T}_write', f'{vars_} {hargs} small',
                     f'    let ss = {ss_txt} in let vs = {vs} in\n'
                     f'    let wire = write_struct_wire ss vs in\n'
                     f'    let ok = write_struct_ok ss vs grind refl grind {nest(oks)} {nest(fits)}\n'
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
            projs.append('p.1' + '.1' * i + '.0')
    projs.append('grind (p.2, p.1, length-append, encoded_length)')
    sp.append(f'pub {T}_unwrite : (m : Bool) ({vars_} : Value) →\n    (write_value ({T} m) (sequence (values {vs}))).0 →\n    {" × ".join(concl)}\n' +
              clause(f'{T}_unwrite', f'{vars_} ok',
                     f'    let ss = {ss_txt} in let vs = {vs} in\n    let p = write_struct_parts ss vs ok in\n    ({", ".join(projs)})') + '\n')
    wd = '[ ' + ', '.join('none' if w is None else f'some {w}' for w in W) + ' ]'
    xs = ' '.join(f'x{i}' for i in range(n))
    xl = '[ ' + ', '.join(f'x{i}' for i in range(n)) + ' ]'
    rd = lambda i: f'(read_value ({sch[i]}) x{i})'
    rhyps = ' '.join(f'{rd(i)}.0 → v{i} ≡ {rd(i)}.1 →' for i in range(n))
    sp.append(f'pub {T}_read : (m : Bool) (b {xs} : List ℕ) ({vars_} : Value) →\n'
              f'    parse_fields (widths {wd}) b ≡ {xl} → AcceptFields (widths {wd}) b → length b < 2 ^ 32 →\n'
              f'    {rhyps}\n    let r = read_value ({T} m) b in r.0 × (sequence (values {vs}) ≡ r.1)\n' +
              clause(f'{T}_read', f'b {xs} {vars_} parts accept small {" ".join(f"o{i} y{i}" for i in range(n))}',
                     f'    let ss = {ss_txt} in\n    let at = read_struct_at ss b {xl} (grind only (parts)) in\n'
                     f'    let eq : {vs} ≡ [ {", ".join(f"{rd(i)}.1" for i in range(n))} ] = {cons_eq(n)} in\n'
                     f'    (at.0.1 (small, grind only ({vtt}), grind only (accept), (grind only (accept), grind only ({vtt}), grind only (accept), {nest(oks)})),\n'
                     f'     sym (at.1 ∙ sym (ap (λ l. sequence (values l)) eq)))') + '\n')
    sp.append(f'pub {T}_reject : (m : Bool) (b : List ℕ) → (read_value ({T} m) b).0 → AcceptFields (widths {wd}) b\n' +
              clause(f'{T}_reject', 'b ok', f'    let ss = {ss_txt} in grind ((read_struct_ok ss b).0 ok)') + '\n')
    fconcl = ' × '.join(f'{rd(i)}.0' for i in range(n))
    sp.append(f'pub {T}_fields : (m : Bool) (b {xs} : List ℕ) → parse_fields (widths {wd}) b ≡ {xl} → (read_value ({T} m) b).0 →\n    {fconcl}\n' +
              clause(f'{T}_fields', f'b {xs} parts ok',
                     f'    let ss = {ss_txt} in\n    let at = read_struct_at ss b {xl} (grind (parts)) in\n'
                     f'    let f = (at.0.0 ok).3.3 in ({", ".join("f" + ".1" * i + ".0" for i in range(n))})') + '\n')
    inl = [i for i in range(n) if W[i] is not None]
    iconcl = ' × '.join(f'(length x{i} ≡ {W[i]})' for i in inl) or 'Unit {0}'
    sp.append(f'pub {T}_inline : (m : Bool) (b {xs} : List ℕ) → parse_fields (widths {wd}) b ≡ {xl} → AcceptFields (widths {wd}) b → Bytes b →\n    {iconcl}\n' +
              clause(f'{T}_inline', f'b {xs} parts accept bytes',
                     f'    let ws = widths {wd} in let a = accepted_fields ws b bytes accept in\n'
                     f'    let fits = subst (λ xs. Fits ws xs (head_size ws)) parts a.0 in ({", ".join("fits" + ".1" * i + ".0" for i in inl) or "tt"})') + '\n')
    sp.append(f'pub {T}_count : (m : Bool) (b : List ℕ) → AcceptFields (widths {wd}) b → Bytes b → length (parse_fields (widths {wd}) b) ≡ {n}\n' +
              clause(f'{T}_count', 'b accept bytes',
                     f'    let ws = widths {wd} in grind (fits_count ws (parse_fields ws b) (head_size ws) (accepted_fields ws b bytes accept).0)') + '\n')
    if fixed_item:
        sp.append(f'pub {T}_fixed : (m : Bool) → (fixed ({T} m) ≡ some (cond m {head[0]} {head[1]})) × Valid ({T} m) × (basic ({T} m) ≡ false)\n' +
                  clause(f'{T}_fixed', '', '    (grind, grind, grind)').replace(f'{T}_fixed false  =', f'{T}_fixed false =').replace(f'{T}_fixed true  =', f'{T}_fixed true =').replace(f'{T}_fixed m  =', f'{T}_fixed m =') + '\n')
    if name in PACKED_ROOT and not direct:
        sp.append(f'pub {T}_native : (m : Bool) → NativeSchema ({T} m) × Packable ({T} m)\n' +
                  clause(f'{T}_native', '', '    (grind, grind)').replace(f'{T}_native false  =', f'{T}_native false =').replace(f'{T}_native true  =', f'{T}_native true =') + '\n')
    rootlist = ', '.join(f'root (build_tree ({sch[i]}) v{i} false [])' for i in range(n))
    sp.append(f'pub {T}_root : (m : Bool) ({vars_} : Value) →\n'
              f'    root (build_tree ({T} m) (sequence (values {vs})) false []) ≡ merkle_roots {d} [ {rootlist} ]\n' +
              clause(f'{T}_root', vars_, f'    let ss = {ss_txt} in let vs = {vs} in\n    ap root (struct_tree ss vs) ∙ tree_roots {d} _') + '\n')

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
    lines = [f'pub {p}-write_at-returns {{𝓁}} : needs.{p}-write_at-returns-goal {{𝓁}}\n{p}-write_at-returns known =',
             '    let s = known.fields_of-self in let m = known.args.minimal in',
             f'    let u = {T}_unwrite m {mv} (rw s.is at known.requires) in',
             f'    let w = {T}_write m {mv} {" ".join(f"u.{k}" for k in range(nu))} in']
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
    lines.append(f'    rw (s.is) (grind ({", ".join(facts)}))')
    pf.append('\n'.join(lines) + '\n')

    # size_at: the value writes, at the size the adds reach
    lines = [f'pub {p}-size_at-returns {{𝓁}} : needs.{p}-size_at-returns-goal {{𝓁}}\n{p}-size_at-returns known =',
             '    let s = known.fields_of-self in let m = known.args.minimal in']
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
    lines.append(f'    let w = {T}_write m {mv} {" ".join(wargs)} small in')
    lines.append(f'    rw (s.is) (w.0, grind (w.2{", " + afs if afs else ""}))')
    pf.append('\n'.join(lines) + '\n')

    # size_at: each way it refuses, the value does not write
    head_l = ['    let s = known.fields_of-self in let m = known.args.minimal in',
              f'    rw (s.is) (λ ok. let u = {T}_unwrite m {mv} ok in']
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

    # write_at: each field's write has what it requires
    for kd, nm, i, *rest in wfacts:
        if kd != 'write':
            continue
        ex = ''.join(f', known.{x}.ensures.value' for x in rest[0])
        pf.append(f'pub {p}-write_at-{nm}-requires {{𝓁}} : needs.{p}-write_at-{nm}-requires-goal {{𝓁}}\n{p}-write_at-{nm}-requires known =\n'
                  '    let s = known.fields_of-self in let m = known.args.minimal in\n'
                  f'    let u = {T}_unwrite m {mv} (rw s.is at known.requires) in grind (u.{upos[i]}{ex})\n')

    if n > 40:
        # Past what the default tactic takes in: bytes without a layout read as nothing.
        pf.append(f'pub {p}-read_at-returns-in-Err {{𝓁}} : needs.{p}-read_at-returns-in-Err-goal {{𝓁}}\n{p}-read_at-returns-in-Err known =\n'
                  '    let bad = rw known.in-Err.is at known.parse_fields.ensures.value in\n'
                  f'    λ ok. let a = {T}_reject known.args.minimal known.args.bytes.now ok in absurd (bad.0 (grind (a{"".join(f", known.{x}.ensures.value" for x in wpicks)})))\n')
    # read_at: the parts, their widths, and the fields read from them
    wpf = ''.join(f', known.{x}.ensures.value' for x in wpicks)
    common = ['    let b = known.args.bytes.now in let m = known.args.minimal in',
              '    let pf = rw known.in-Ok.is at known.parse_fields.ensures.value in',
              f'    let accept : AcceptFields (widths {wd}) b = grind (pf.0{wpf}) in',
              f'    let pmap : map (λ it. it.now) known.in-Ok.field-0 ≡ parse_fields (widths {wd}) b = grind (pf.1{wpf}) in',
              '    let bytes = bytes_of_items b known.ranges.bytes-items in']
    pf.append(f'pub {p}-read_at-returns-then-len-ne{n} {{𝓁}} : needs.{p}-read_at-returns-then-len-ne{n}-goal {{𝓁}}\n{p}-read_at-returns-then-len-ne{n} known =\n'
              + '\n'.join(common) + '\n'
              f'    λ ok. absurd (known.if-len-ne{n}.is (grind (known.len-2.ensures.value, pmap, {T}_count m b accept bytes, length-map known.in-Ok.field-0 (λ it. it.now))))\n')
    X = [f'known.unwrap-x{i}.result.0.now.now' for i in range(n)]
    chain = []
    for i in range(n):
        src = 'known.deref.result.now' if i == 0 else f'known.unwrap-x{i - 1}.result.1.now'
        sf = 'split_first' if i == 0 else f'split_first-{i + 1}'
        chain.append(f'    let c{i} : {src} ≡ known.unwrap-x{i}.result.0.now ∷ known.unwrap-x{i}.result.1.now = grind (known.{sf}.ensures.value, known.unwrap-x{i}.ensures.value) in')
    xl_k = '[ ' + ', '.join(X) + ' ]'
    after = common + chain + [
        f'    let cnt : length known.deref.result.now ≡ {n} = grind (known.len-2.ensures.value, known.if-len-ne{n}.is, known.deref.ensures.value) in',
        f'    let all : parse_fields (widths {wd}) b ≡ {xl_k} = grind (pmap, known.deref.ensures.value, cnt, {", ".join(f"c{i}" for i in range(n))}, length-eq-zero_iff known.unwrap-x{n - 1}.result.1.now) in']
    inl_i = [i for i in range(n) if W[i] is not None]
    for i in range(n):
        if kind(fields[i]) != 'fixed':
            continue
        cn = dfacts[i][0]
        k = inl_i.index(i)
        proj = 'inl' if len(inl_i) == 1 else 'inl.' + str(k)
        pf.append(f'pub {p}-read_at-{cn}-requires {{𝓁}} : needs.{p}-read_at-{cn}-requires-goal {{𝓁}}\n{p}-read_at-{cn}-requires known =\n'
                  + '\n'.join(after) + '\n'
                  f'    let inl = {T}_inline m b {" ".join(X)} all accept bytes in grind ({proj})\n')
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
    rl.append(f'    {T}_read m b {" ".join(X)} {vm} all accept small {" ".join(rargs)}')
    pf.append(f'pub {p}-read_at-prove-2 {{𝓁}} : needs.{p}-read_at-prove-2-goal {{𝓁}}\n{p}-read_at-prove-2 known =\n' + '\n'.join(rl) + '\n')
    pf.append(f'pub {p}-read_at-prove {{𝓁}} : needs.{p}-read_at-prove-goal {{𝓁}}\n{p}-read_at-prove known =\n' + '\n'.join(after) + '\n'
              + (f'    rw ({", ".join(f"known.pick-lim{i}.ensures.value" for i in sorted(lims))}) (λ ok. {T}_fields m b {" ".join(X)} all ok)\n'
                 if lims else f'    λ ok. {T}_fields m b {" ".join(X)} all ok\n'))

    # read_at: a nested container that refuses its part refuses the whole; prove! states that every field reads.
    for i in range(n):
        cn, okn, picks, errn, k = dfacts[i]
        if kind(fields[i]) != 'checked' or k > 9:
            continue
        g = f'{p}-read_at-returns-in-Err-{k}'
        pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n'
                  f'    let bad = rw known.{errn}.is at known.{cn}.ensures.value in λ ok. bad (known.prove ok){"" if n == 1 else "." + str(i)}\n')
    # root_at: a field without a root does not write, so neither does the value.
    for r in rfacts:
        if r[0] != 'ok':
            continue
        _, okn, cn, callee, i, errn, ex, k = r
        g = f'{p}-root_at-returns-in-Err' + ('' if k == 1 else f'-{k}')
        exs = ''.join(f', known.{x}.ensures.value' for x in ex)
        pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n'
                  '    let s = known.fields_of-self in let m = known.args.minimal in\n'
                  f'    rw (s.is) (λ ok. let u = {T}_unwrite m {mv} ok in (rw known.{errn}.is at known.{cn}.ensures.value) (grind (u.{upos[i]}{exs})))\n')

    if fixed_item:
        q = f'structs-{F}-impl-Checked-for-{name}'
        pf.append(f'pub {q}-width-returns {{𝓁}} : needs.{q}-width-returns-goal {{𝓁}}\n{q}-width-returns known =\n'
                  f'    let m = known.args.minimal in let f = {T}_fixed m in let e = known.pick.ensures.value in\n'
                  '    (e, grind (e), grind (e), grind (f.0, e), f.1, f.2)\n')
        wargs = ' '.join(f'u.{k}' for k in range(nu))
        pf.append(f'pub {q}-size-returns-in-Ok {{𝓁}} : needs.{q}-size-returns-in-Ok-goal {{𝓁}}\n{q}-size-returns-in-Ok known =\n'
                  '    let s = known.fields_of-self in let m = known.args.minimal in\n'
                  '    let e = rw (s.is) at (rw known.in-Ok.is at known.size_at.ensures.value) in\n'
                  f'    let u = {T}_unwrite m {mv} e.0 in let w = {T}_write m {mv} {wargs} in\n'
                  '    rw (s.is) (e.0, e.1, e.1 ∙ w.2)\n')

    # plan_at: the fields' nodes grow the plan; each field writes, as the container does
    bn_ = Names()
    pcalls = []   # (result fact, borrow, deref facts, pick facts, callee)
    for i, (f, s_) in enumerate(zip(names, fields)):
        c = plan_call(s_, f)
        picks = [bn_.call('pick') for _ in range(c[0].count('pick('))]
        derefs = [] if CACHED or c[0].startswith('self.') else [bn_.call('deref')]
        bor_ = bn_.call('borrow-' + c[1])
        pcalls.append((f'{c[1]}-r{i}', bor_, derefs, picks, c[1]))
    ts_ = [f'build_tree ({sch[i]}) {fm(i)} false []' for i in range(n)]
    before = lambda i: 'known.args.plan.old' if i == 0 else f'known.{pcalls[i - 1][1]}.new'
    ok_ = '(rw s.is at known.requires.1)'
    if direct:
        ok_ = f'((progressive_write ({F}_{name}Fields m) [ {", ".join(["true"] * n)} ] (sequence (values [ {", ".join(fm(i) for i in range(n))} ]))).1 (rw s.is at known.requires.1))'
    head_ = ['    let s = known.fields_of-self in let m = known.args.minimal in',
             f'    let u = {T}_unwrite m {mv} {ok_} in',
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
        if k in ('fixed', 'bitvector') or k == 'bytes' and not CACHED:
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
            if 'list_u8' in callee or CACHED:
                flags = ''
            tail = f'(g{i}.0, {flags}{bound})'
        else:
            tail = f'(g{i}.0, grind only ({ok}{ex}))'
        g = f'{p}-plan_at-{res}-requires'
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
        sub = lambda g, body, un='': pf.append(f'pub {p}-plan_at-{g} {{𝓁}} : needs.{p}-plan_at-{g}-goal {{𝓁}}\n{un}{p}-plan_at-{g} known =\n' + full + body + '\n')
        sub('spine-node-allowed', f'\n    λ bad. absurd (bad {ts_n} g{n}.0 g{n}.2 omega omega)')
        sub('leaf-word-allowed', node + '\n    λ bad. absurd (bad b.0)')
        sub('join-allowed', node + leaf + '\n    λ bad. absurd (bad l.0 (l.1 known.spine-node.result _ b.2).0 l.3.0)')
        sub('returns', node + leaf +
            '\n    let j = known.join.ensures.value l.0 (l.1 known.spine-node.result _ b.2).0 l.3.0 in'
            f'\n    rw (s.is) (grown_progressive {ss_} {vs_} {mask} {wd_} known.args.plan.old {before(n)} known.borrow-spine.new known.borrow-leaf.new'
            f' known.args.plan.new {ids_all} known.spine-node.result known.leaf-word.result known.join.result refl refl refl g{n} b l j)', 'unfolding Rattle.ssz.specs.pack_bits native.List.replicate\n')
    else:
        pf.append(f'pub {p}-plan_at-reduce-allowed {{𝓁}} : needs.{p}-plan_at-reduce-allowed-goal {{𝓁}}\n{p}-plan_at-reduce-allowed known =\n'
                  + full + f'\n    λ bad. absurd (bad (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2)\n')
        pf.append(f'pub {p}-plan_at-returns {{𝓁}} : needs.{p}-plan_at-returns-goal {{𝓁}}\n{p}-plan_at-returns known =\n'
                  + full + f'\n    rw (s.is) (grown_struct {ss_} {vs_} known.args.plan.old {before(n)} known.args.plan.new {ids_all} known.reduce.result g{n}'
                  f' (known.reduce.ensures.value (field_trees (values {vs_}) {ss_}) g{n}.0 g{n}.2))\n')

    if direct:
        p_ = re.escape(p)
        own = lambda ls: [re.sub(rf'({p_}-(?:size|write|read))_at-', r'\1_fields-', l) for l in ls]
        rt = [re.sub(r'fn (size|write|read)_at\(', r'fn \1_fields(', l) for l in rt]
        return '\n'.join(rt), '\n'.join(sp), '\n'.join(own(pf))
    if CACHED:
        return '\n'.join(rt), '\n'.join(sp), '\n'.join(pf)
    lines = [f'pub {p}-root_at-returns {{𝓁}} : needs.{p}-root_at-returns-goal {{𝓁}}\n{p}-root_at-returns known =',
             '    let s = known.fields_of-self in let m = known.args.minimal in',
             f'    let t = {T}_root m {mv} in']
    facts = ['t', 'known.merkle.ensures.value']
    for r in rfacts:
        if r[0] == 'deref':
            facts.append(f'known.{r[1]}.ensures.value')
        elif r[0] == 'ok':
            okn, callee = r[1], r[3]
            lines.append(f'    let r{r[4]} = rw known.{okn}.is at known.{r[2]}.ensures.value in')
            facts.append(f'r{r[4]}')
        else:
            facts.append(f'known.{r[1]}.ensures.value')
    lines.append(f'    rw (s.is) (grind ({", ".join(facts)}))')
    pf.append('\n'.join(lines) + '\n')
    return '\n'.join(rt), '\n'.join(sp), '\n'.join(pf)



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
    fn size(&self, minimal: bool) -> Result<usize, Error> {{ self.size_at(minimal) }}

    #[total]
    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{ self.write_at(minimal, out); }}

    #[total]
    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{ {name}::read_at(bytes, minimal) }}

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
    configure(fork)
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
    S = f'{SM}{F}_{name} minimal'
    pre = preset(('struct', name))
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
    rt.append(f'    /// The size of the value\'s SSZ bytes, if it writes.\n    #[total]\n    pub(crate) fn size_at(&self, minimal: bool) -> Result<usize, Error>\n'
              f'        ensures {{ let w = {W(S)} in elim result [ Ok n ↦ w.0 × (n ≡ length w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{')
    if t[0] == 'union':
        rt.append('        let n = match self {')
        for tag, o, ty in t[1]:
            rt.append(f'            {name}::{variant(o)}(x) => match {opt_call(ty, "size")} {{ Ok(n) => n, Err(e) => return Err(e) }},')
        rt.append('        };\n        if n >= 4294967295 {\n            return Err(Error::Length);\n        }\n        Ok(n + 1)\n    }\n')
    else:
        c = ('self.size_fields(minimal)',) if direct else ('self.0.size_at(minimal)',) if t[1][0] == 'struct' else size_call(t[1], '0', None)
        rt.append(f'        {c[0]}\n    }}\n')
    # write_at
    rt.append(f'    /// Appends the value\'s SSZ bytes.\n    #[total]\n    pub(crate) fn write_at(&self, minimal: bool, out: &mut Vec<u8>)\n'
              f'        requires {{ ({W(S)}).0 }}\n        ensures {{ out.new ≡ out.old ++ ({W(S)}).1 }}\n    {{')
    if t[0] == 'union':
        rt.append('        match self {')
        for tag, o, ty in t[1]:
            call = opt_call(ty, 'write')
            rt.append(f'            {name}::{variant(o)}(x) => {{\n                crate::append_bytes(out, &[{tag}]);\n                {call};\n            }}')
        rt.append('        }\n    }\n')
    else:
        c = 'self.write_fields(minimal, out)' if direct else 'self.0.write_at(minimal, out)' if t[1][0] == 'struct' else write_call(t[1], '0')[0]
        rt.append(f'        {c};\n    }}\n')
    # read_at
    rt.append(f'    /// The value whose SSZ bytes these are, if they are one.\n    #[total]\n    pub(crate) fn read_at(bytes: &[u8], minimal: bool) -> Result<{name}, Error>\n'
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
            rt.append(f'        {name}::read_fields(bytes, minimal)\n    }}\n')
        elif t[1][0] == 'struct':
            rt.append(f'        match {t[1][1]}::read_at(bytes, minimal) {{ Ok(v) => Ok({name}(v)), Err(e) => Err(e) }}\n    }}\n')
        else:
            rt.append(f'        match {read_call(t[1], "bytes")[0]} {{ Ok(v) => Ok({name}(v)), Err(e) => Err(e) }}\n    }}\n')
    # root_at and plan_at
    rt.append(f'    /// The hash tree root of the value, if it writes.\n    #[total]\n    pub(crate) fn root_at(&self, minimal: bool) -> Result<Root, Error>\n'
              f'        ensures {{ elim result [ Ok r ↦ r ≡ specs.root (specs.build_tree ({S}) self.now false []) | Err e ↦ (({W(S)}).0 → ⊥) ] }}\n    {{')
    if t[0] == 'union':
        rt.append('        match self {')
        for tag, o, ty in t[1]:
            call = opt_call(ty, 'root')
            rt.append(f'            {name}::{variant(o)}(x) => match {call} {{ Ok(r) => Ok(pair(r, uint64_root({tag}))), Err(e) => Err(e) }},')
        rt.append('        }\n    }\n')
    elif direct:
        rt.append('        let n = match self.size_at(minimal) { Ok(n) => n, Err(e) => return Err(e) };\n'
                  '        let mut plan = start(n);\n        let r = self.plan_at(minimal, &mut plan);\n'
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
        rt.append(f'    /// The value as a node in a plan of hashes, when it writes.\n    #[total]\n    pub(crate) fn plan_at(&self, minimal: bool, plan: &mut Plan) -> Ref\n'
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
    mp = 'minimal: bool' if pre else ''
    ma = 'minimal' if pre else 'false'
    Sp = S if pre else f'{SM}{F}_{name} false'
    rt.append(f'    /// The SSZ bytes of the value, if it has them.\n    #[total]\n    pub fn ssz_encode(&self{", " + mp if mp else ""}) -> Result<Vec<u8>, Error>\n'
              f'        ensures {{ let w = specs.write_value ({Sp}) self.now in elim result [ Ok b ↦ w.0 × (b ≡ w.1) | Err e ↦ (w.0 → ⊥) ] }}\n    {{\n'
              f'        let n = match self.size_at({ma}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n'
              f'        let mut out = Vec::with_capacity(n);\n        self.write_at({ma}, &mut out);\n        Ok(out)\n    }}\n')
    rt.append(f'    /// The same bytes, added to the end of `out`. An error leaves `out` as it was.\n    #[total]\n    pub fn ssz_append(&self{", " + mp if mp else ""}, out: &mut Vec<u8>) -> Result<(), Error>\n'
              f'        ensures {{ let w = specs.write_value ({Sp}) self.now in elim result [ Ok _ ↦ w.0 × (out.new ≡ out.old ++ w.1) | Err e ↦ (w.0 → ⊥) × (out.new ≡ out.old) ] }}\n    {{\n'
              f'        match self.size_at({ma}) {{ Ok(n) => out.reserve(n), Err(e) => return Err(e) }}\n'
              f'        self.write_at({ma}, out);\n        Ok(())\n    }}\n')
    rt.append(f'    /// The value whose SSZ bytes these are, if they are one.\n    #[total]\n    pub fn ssz_decode(bytes: &[u8]{", " + mp if mp else ""}) -> Result<{name}, Error>\n'
              f'        ensures {{ let r = specs.read_value ({Sp}) bytes.now in elim result [ Ok v ↦ r.0 × (v ≡ r.1) | Err e ↦ (r.0 → ⊥) ] }}\n    {{\n'
              f'        {name}::read_at(bytes, {ma})\n    }}\n')
    rt.append(f'    /// The hash tree root of the value, if it has one.\n    #[total]\n    pub fn hash_tree_root(&self{", " + mp if mp else ""}) -> Result<Root, Error>\n'
              f'        ensures {{ let writes = (specs.write_value ({Sp}) self.now).0 in elim result [ Ok r ↦ writes × (r ≡ specs.root (specs.build_tree ({Sp}) self.now false [])) | Err e ↦ (writes → ⊥) ] }}\n    {{\n'
              + (f'        let n = match self.size_at({ma}) {{ Ok(n) => n, Err(e) => return Err(e) }};\n        let mut plan = start(n);\n'
                 f'        let r = self.plan_at({ma}, &mut plan);\n        Ok(finish(plan, r, crate::lanes::WIDE))\n    }}\n}}\n' if direct else
                 f'        if let Err(e) = self.size_at({ma}) {{ return Err(e); }}\n        self.root_at({ma})\n    }}\n}}\n'))
    if variable_item:
        rt.append(f'impl Variable for {name} {{\n    ghost schema = {{ λ m. {SM}{F}_{name} m }};\n    ghost value = {{ λ it. it }};\n\n'
                  f'    #[total]\n    fn facts(minimal: bool) {{}}\n\n'
                  f'    #[total]\n    fn size(&self, minimal: bool) -> Result<usize, Error> {{\n        self.size_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{\n        self.write_at(minimal, out);\n    }}\n\n'
                  f'    #[total]\n    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{\n        {name}::read_at(bytes, minimal)\n    }}\n\n'
                  f'    #[total]\n    fn root(&self, minimal: bool) -> Result<Root, Error> {{\n        self.root_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn plan(&self, minimal: bool, plan: &mut Plan) -> Ref {{\n        self.plan_at(minimal, plan)\n    }}\n\n'
                  f'    #[total]\n    fn native(&self) {{\n        self.native_at();\n    }}\n}}\n')
    T = f'{F}_{name}'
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
        goal('plan_at-plan_basic_vector-requires', '    let s = known.fields_of-self in let m = known.args.minimal in\n'
             f'    let c = write_vector_count ({spec(item)}) {count} (map {lam} s.field-0) (rw (s.is) at known.requires.1) in\n'
             f'    (known.requires.0, refl, grind, grind only (c.0, length-map s.field-0 {lam}, known.deref.ensures.value, known.pick.ensures.value))')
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
    if variable_item:
        q = f'structs-{F}-impl-Variable-for-{name}-facts-returns'
        pf.append(f'pub {q} {{𝓁}} : needs.{q}-goal {{𝓁}}\n{q} known =\n    (grind, {T}_valid known.args.minimal, grind, grind)\n')
    if fixed_item:
        # A progressive container of one width, as an item of lists and vectors: its width and size are its container's.
        inner = None if direct else t[1]
        wd = width(('struct', name))
        mask = '[]' if t[0] == 'alias' or not t[2] else '[ ' + ', '.join('true' if b else 'false' for b in t[2]) + ' ]'
        if direct:
            size_body = (f'        let _ = &self.{FIELDS[name][0]};\n        match self.size_fields(minimal) {{\n'
                         '            Ok(n) => return Ok(n),\n            Err(e) => return Err(e),\n        }')
        elif t[0] == 'alias':
            size_body = f'        check_items(&self.0);\n        match {size_call(t[1], "0", None)[0]} {{\n            Ok(n) => return Ok(n),\n            Err(e) => return Err(e),\n        }}'
        elif plain(inner):
            size_body = f'        let _ = &self.0;\n        self.0.valid();\n        Ok({wd[1]})'
        else:
            size_body = '        let _ = &self.0;\n        match self.0.size(minimal) {\n            Ok(n) => Ok(n),\n            Err(e) => Err(e),\n        }'
        rt.append(f'impl Checked for {name} {{\n    ghost schema = {{ λ m. {SM}{F}_{name} m }};\n    ghost value = {{ λ it. it }};\n'
                  f'    ghost width = {{ λ m. cond m {wd[0]} {wd[1]} }};\n\n'
                  f'    #[total]\n    fn width(minimal: bool) -> usize {{\n        pick(minimal, {wd[0]}, {wd[1]})\n    }}\n\n'
                  f'    #[total]\n    fn size(&self, minimal: bool) -> Result<usize, Error> {{\n{size_body}\n    }}\n\n'
                  f'    #[total]\n    fn write(&self, minimal: bool, out: &mut Vec<u8>) {{\n        self.write_at(minimal, out);\n    }}\n\n'
                  f'    #[total]\n    fn read(bytes: &[u8], minimal: bool) -> Result<{name}, Error> {{\n        {name}::read_at(bytes, minimal)\n    }}\n\n'
                  f'    #[total]\n    fn root(&self, minimal: bool) -> Result<Root, Error> {{\n        self.root_at(minimal)\n    }}\n\n'
                  f'    #[total]\n    fn plan(&self, minimal: bool, plan: &mut Plan) -> Ref {{\n        self.plan_at(minimal, plan)\n    }}\n\n'
                  f'    #[total]\n    fn native(&self) {{\n        self.native_at();\n    }}\n}}\n')
        sp += (f'\npub {T}_fixed : (m : Bool) → (fixed ({T} m) ≡ some (cond m {wd[0]} {wd[1]})) × Valid ({T} m) × (basic ({T} m) ≡ false)\n'
               f'{T}_fixed false = (grind, {T}_valid false, grind)\n{T}_fixed true = (grind, {T}_valid true, grind)\n')
        q = f'structs-{F}-impl-Checked-for-{name}'
        pf.append(f'pub {q}-width-returns {{𝓁}} : needs.{q}-width-returns-goal {{𝓁}}\n{q}-width-returns known =\n'
                  f'    let m = known.args.minimal in let f = {T}_fixed m in let e = known.pick.ensures.value in\n'
                  '    (e, grind (e), grind (e), grind (f.0, e), f.1, f.2)\n')
        if direct:
            # The container inside gives the size: its fields write at their widths.
            mv = ' '.join('(' + cmodel(f, f's.{an(x)}').replace('specs.', '') + ')' for f, x in zip(t[1], FIELDS[name]))
            pos, args = 0, []
            for f in t[1]:
                args += [f'u.{pos}', f'u.{pos + 1}']
                pos += 2
            for arm, body in (('Ok', f'    let u = {T}Fields_unwrite m {mv} e.0 in let w = {T}Fields_write m {mv} {" ".join(args)} u.{pos} in\n'
                                     f'    rw (s.is) (pw.2 ({T}_valid m) e.0, grind (pw.0, e.1), e.1 ∙ w.2)\n'),
                              ('Err', '    rw (s.is) (λ ok. e (pw.1 ok))\n')):
                pf.append(f'pub {q}-size-returns-in-{arm} {{𝓁}} : needs.{q}-size-returns-in-{arm}-goal {{𝓁}}\n{q}-size-returns-in-{arm} known =\n'
                          '    let s = known.fields_of-self in let m = known.args.minimal in\n'
                          f'    let e = rw (s.is) at (rw known.in-{arm}.is at known.size_fields.ensures.value) in\n'
                          f'    let pw = progressive_write ({F}_{name}Fields m) {mask} (sequence (values [ {", ".join(cmodel(f, f"s.{an(x)}").replace("specs.", "") for f, x in zip(t[1], FIELDS[name]))} ])) in\n' + body)
            return '\n'.join(rt), sp, '\n'.join(pf)
        if t[0] == 'alias':
            item, count = t[1][1], num_sp(t[1][2], 'm')
            vs = f'(map (λ x. {model_antt(item, "x")}) s.field-0)'
            pf.append(f'pub {q}-size-returns-in-Ok {{𝓁}} : needs.{q}-size-returns-in-Ok-goal {{𝓁}}\n{q}-size-returns-in-Ok known =\n'
                      '    let s = known.fields_of-self in let m = known.args.minimal in\n'
                      '    let e = rw (known.deref-2.ensures.value, known.pick.ensures.value) at (rw known.in-Ok.is at known.vector_size.ensures.value) in\n'
                      '    let c = rw (known.deref.ensures.value) at known.check_items.ensures.value in\n'
                      f'    let wide = vector_wide ({spec(item)}) {count} {width(item)[0]} {vs} refl c.1 e.0 in\n'
                      '    rw (s.is) (e.0, e.1, e.1 ∙ grind (wide))\n')
            return '\n'.join(rt), sp, '\n'.join(pf)
        cs = spec(inner, 'm')
        pw = f'progressive_write ({cs}) {mask} x'
        if plain(inner):
            pf.append(f'pub {q}-size-returns {{𝓁}} : needs.{q}-size-returns-goal {{𝓁}}\n{q}-size-returns known =\n'
                      '    let m = known.args.minimal in let s = known.fields_of-self in let x = s.field-0 in\n'
                      f'    let v = known.valid.ensures.value in let pw = {pw} in\n'
                      f'    rw (s.is) (pw.2 ({T}_valid m) v.0, grind (pw.0, v.1), grind)\n')
        else:
            pf.append(f'pub {q}-size-returns {{𝓁}} : needs.{q}-size-returns-goal {{𝓁}}\n{q}-size-returns known =\n'
                      '    let m = known.args.minimal in let s = known.fields_of-self in let x = s.field-0 in let pw = ' + pw + ' in\n'
                      '    elim known.match-size.branch [\n'
                      '      inl way ↦ let e = rw way.in-Ok.is at known.size.ensures.value in\n'
                      f'        rw (s.is, way.value-is) (pw.2 ({T}_valid m) e.0, grind (pw.0, e.1), e.2)\n'
                      '    | inr way ↦ let bad = rw way.in-Err.is at known.size.ensures.value in\n'
                      '        rw (s.is, way.value-is) (λ ok. bad (pw.1 ok)) ]\n')
    return '\n'.join(rt), sp, '\n'.join(pf)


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
'''

PROGRESSIVE_HEAD = '''use super::{progressive_list_size, progressive_write_list, progressive_read_list, progressive_write_list_bytes, progressive_read_list_bytes};
use super::{progressive_write_list_u8, progressive_read_list_u8, progressive_var_list_size, progressive_write_var_list, progressive_read_var_list};
use super::{progressive_checked_list_size, progressive_write_checked_list, progressive_read_checked_list, ProgressiveBytes};
use super::{progressive_plan_list, progressive_plan_rows, progressive_plan_basic_list, progressive_plan_bytelist, progressive_plan_var_list};
use super::{progressive_plan_checked_list, progressive_plan_list_u8};
use super::{progressive_bytelist_size, progressive_write_bytelist, progressive_read_bytelist, check_items};
use super::{checked_vector_size, write_checked_vector, read_checked_vector, checked_vector_root, plan_checked_vector};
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
from Rattle.ssz.specs use AcceptFields, parse_fields, widths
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
'''


def configure(fork):
    """Point the generator at one fork's schemas, or at the types of a description in tools/structs/."""
    global F, SM, SCHEMAS
    F = fork
    FIELDS.clear()
    if (ROOT / f'tools/structs/{fork}.ssz').exists():
        SM = f'{fork.capitalize()}Types.'
        SCHEMAS, names = read_description(ROOT / f'tools/structs/{fork}.ssz')
        FIELDS.update(names)
        return
    SM = 'specs.' if fork == 'deneb' else 'Forks.'
    SCHEMAS, names = parse_schemas()
    FIELDS.update(DENEB_FIELDS if fork == 'deneb' else names)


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


def generate(fork):
    configure(fork)
    order = list(SCHEMAS)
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
    (ROOT / f'src/structs/{fork}.rt').write_text(head + '\n' + '\n'.join(rts))
    imports = ', '.join(f'{F}_{t}' for t in plain_types + checked + [t for t in exotic if t not in checked] + fields_of)
    sps = needed('\n'.join(sps), '\n'.join(rts + pfs))
    (ROOT / f'specs/Structs{Fork}.antt').write_text(SPEC_HEAD.format(Fork=Fork, schema_file=schema_file, spec_module=spec_module, imports=imports) +
        ('from package.Rattle.ssz.specs use progressive_of\n' if fields_of else '') + '\n' + sps)
    proofs = set(re.findall(r'[\w-]+', '\n'.join(pfs)))
    lemmas = ', '.join(l for l in [f'{F}_{t}_{k}' for t in plain_types for k in ('write', 'wire', 'read', 'reject', 'root')] +
                       [f'{F}_{t}_{k}' for t in checked + fields_of for k in ('write', 'unwrite', 'read', 'reject', 'fields', 'inline', 'count', 'root')] +
                       [f'{F}_{t}_native' for t in checked if t in PACKED_ROOT and SCHEMAS[t][0] == 'container'] +
                       [f'{F}_{t}_fixed' for t in checked if t in fixed_items] if l in proofs)
    proof_head = PROOF_HEAD.format(Fork=Fork, spec_module=spec_module, imports=imports, lemmas=lemmas)
    if fields_of:
        proof_head += 'from Rattle.ssz.specs use progressive_of\nfrom Rattle.ssz.specs.Structs use grown_progressive\nfrom Rattle.ssz.specs.StructsList use vector_wide\n'
    if exotic:
        proof_head += (f'from Rattle.ssz.specs.Structs{Fork} use ' + ', '.join(f'{F}_{t}_valid' for t in exotic if t not in checked or f'{F}_{t}_valid' in proofs) +
                       ''.join(f', {F}_{t}_fixed' for t in exotic if t in fixed_items) +
                       ''.join(f', {F}_{t}_native' for t in exotic if SCHEMAS[t][0] == 'progressive') + '\n'
                       'from Rattle.ssz.specs.StructsExotic use union_write, compat_write, union_read, compat_read, union_read_none, progressive_write\n'
                       'from Rattle.ssz.specs use choices, none_option\nfrom std.Bool use true\n')
    (ROOT / f'proofs/Structs{Fork}.antt').write_text(proof_head + '\n' + '\n'.join(pfs))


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


def byte_widths():
    """Give every byte array width the consensus types or a description use a `Fixed` impl: the arguments of
    byte_vectors! in src/structs.rt. [u8; 32] has its own impl."""
    widths = {4, 20, 48, 96, 256}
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


def main():
    byte_widths()
    described = sorted(f.stem for f in (ROOT / 'tools/structs').glob('*.ssz'))
    for fork in sys.argv[1:] or ['deneb', 'electra', 'fulu', 'gloas'] + described:
        generate(fork)
        if fork in STATES:
            cached_state(fork)


if __name__ == '__main__':
    main()
