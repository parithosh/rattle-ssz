#!/usr/bin/env python3
"""Generate native SSZ structs, their spec lemmas and their proofs from the Deneb schemas of specs/Lib.antt.

    python3 tools/structs.py            # rewrites the three files below

Writes src/structs/deneb.rt (the types and their codecs), specs/StructsDeneb.antt (one write, read, reject and
root lemma per type, each an instance of the generic lemmas of specs/Structs.antt and specs/StructsList.antt) and
proofs/StructsDeneb.antt (the answers to the goals Rattle leaves). A new type costs no hand proof.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Field names, in order, from consensus-specs (phase0 through deneb).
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

# The types this run generates, in dependency order.
TYPES = sys.argv[1:] or ['Fork', 'Checkpoint', 'Eth1Data', 'BeaconBlockHeader', 'SignedBeaconBlockHeader',
                         'ProposerSlashing', 'AttestationData', 'DepositData', 'VoluntaryExit',
                         'SignedVoluntaryExit', 'Withdrawal', 'BLSToExecutionChange', 'SignedBLSToExecutionChange',
                         'Validator', 'HistoricalSummary']


# ---- schemas, parsed from specs/Lib.antt

def parse_schemas():
    text = (ROOT / 'specs/Lib.antt').read_text()
    out = {}
    for name, body in re.findall(r'^deneb_(\w+) minimal = (.*)$', text, re.M):
        out[name] = parse(body)
    return out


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
        if t.startswith('deneb_'):
            assert take() == 'minimal'
            return ('struct', t[len('deneb_'):])
        raise ValueError(t)

    return expr()


SCHEMAS = parse_schemas()


def num_spec(n):
    a, b = n
    return str(a) if a == b else f'(cond minimal {a} {b})'


def spec(s, minimal='false'):
    """The schema as AnTT text, with the preset `minimal`."""
    k = s[0]
    if k == 'uint':
        return f'unsigned {s[1]}'
    if k == 'bool':
        return 'boolean'
    if k in ('byte_vector', 'byte_list', 'bit_vector', 'bit_list'):
        return f'{k} {num_spec(s[1])}'.replace('minimal', minimal)
    if k in ('list_of', 'vector_of'):
        return f'{k} ({spec(s[1], minimal)}) {num_spec(s[2])}'.replace(' minimal ', f' {minimal} ')
    if k == 'struct':
        return f'deneb_{s[1]} {minimal}'
    raise ValueError(s)


def fixed_size(s):
    """Width of a schema whose width does not depend on the preset, or None."""
    k = s[0]
    if k == 'uint':
        return s[1]
    if k == 'bool':
        return 1
    if k == 'byte_vector' and s[1][0] == s[1][1]:
        return s[1][0]
    if k == 'struct':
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
        return all(plain(f) for f in SCHEMAS[s[1]][1])
    return False


def rust_type(s):
    k = s[0]
    if k == 'uint':
        return {8: 'u64', 32: 'U256'}[s[1]]
    if k == 'bool':
        return 'bool'
    if k == 'byte_vector':
        return f'[u8; {s[1][0]}]'
    if k == 'struct':
        return s[1]
    raise ValueError(s)


def model(s, var):
    """What a clause sees of a field `var` of schema `s`: the value `T-Fixed.value` gives it."""
    k = s[0]
    if k == 'uint' and s[1] == 8:
        return f'specs.number 8 {var}'
    if k == 'bool':
        return f'specs.truth {var}'
    if k == 'byte_vector':
        return f'specs.octets {var}'
    return var


def model_antt(s, var):
    return model(s, var).replace('specs.', '')


def to_value(s, expr):
    k = s[0]
    if k == 'uint' and s[1] == 8:
        return f'Value::Uint64({expr})'
    if k == 'uint' and s[1] == 32:
        return f'Value::Uint256({expr}.0)'
    if k == 'bool':
        return f'Value::Bool({expr})'
    if k == 'byte_vector':
        return f'bytes_value(&{expr})'
    if k == 'struct':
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
    S = f'specs.deneb_{name} false'
    copy = 'Clone, Copy, Debug, PartialEq'
    rt.append(f'#[derive({copy})]\npub struct {name} {{')
    for f, s in zip(names, fields):
        rt.append(f'    pub {f}: {rust_type(s)},')
    rt.append('}\n')
    lam = ' '.join(names)
    models = ', '.join(model(s, f) for f, s in zip(names, fields))
    rt.append(f'impl core::marker::Model for {name} {{\n    ghost Value = {{ specs.Value }};\n'
              f'    ghost {name} = {{ λ {lam}. specs.sequence (specs.values [ {models} ]) }};\n}}\n')
    rt.append(f'impl Fixed for {name} {{\n    ghost schema = {{ {S} }};\n    ghost value = {{ λ it. it }};\n'
              f'    ghost width = {{ {total} }};\n\n    #[total]\n    fn width() -> usize {{ {total} }}\n\n'
              f'    #[total]\n    fn read(bytes: &[u8]) -> Result<{name}, Error> {{\n        {name}::ssz_decode(bytes)\n    }}\n\n'
              f'    #[total]\n    fn write(&self, out: &mut Vec<u8>) {{')
    for f in names:
        rt.append(f'        self.{f}.write(out);')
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
    sp.append(f'pub deneb_{name}_write : ({ms} : Value) →\n    {hyps}\n'
              f'    let w = write_value (deneb_{name} false) (sequence (values {vs})) in\n'
              f'    w.0 × (w.1 ≡ {wires}) × (length w.1 ≡ {total})\n'
              f'deneb_{name}_write {ms} {oks} =\n'
              f'    let ss = {ss} in let vs = {vs} in\n'
              f'    let wire = write_struct_wire ss vs in\n'
              f'    let ok = write_struct_ok ss vs grind refl grind {nest([f"o{i}" for i in range(n)])} {nest([f"l{i}" for i in range(n)])}\n'
              f'        (grind ({", ".join(f"l{i}" for i in range(n))}, length-append)) in\n'
              f'    (ok, wire ∙ grind (append-nil, append_assoc), grind (wire, length-append, {", ".join(f"l{i}" for i in range(n))}))\n')
    xs = ' '.join(f'x{i}' for i in range(n))
    cat = right_concat([f'x{i}' for i in range(n)])
    lens = ' '.join(f'length x{i} ≡ {widths[i]} →' for i in range(n))
    reads = ' '.join(f'(read_value ({sch[i]}) x{i}).0 → m{i} ≡ (read_value ({sch[i]}) x{i}).1 →' for i in range(n))
    sp.append(f'pub deneb_{name}_read : (b {xs} : List ℕ) ({ms} : Value) → b ≡ {cat} →\n'
              f'    {lens}\n    {reads}\n'
              f'    let r = read_value (deneb_{name} false) b in r.0 × (sequence (values {vs}) ≡ r.1)\n'
              f'deneb_{name}_read b {xs} {ms} cat {" ".join(f"l{i}" for i in range(n))} {" ".join(f"o{i} y{i}" for i in range(n))} =\n'
              f'    let ss = {ss} in let xs = [ {", ".join(f"x{i}" for i in range(n))} ] in\n'
              f'    let len : length b ≡ {total} = grind (cat, length-append, {", ".join(f"l{i}" for i in range(n))}) in\n'
              f'    let at = read_struct_at ss b xs (struct_parts_of ss b xs grind (grind (cat, append-nil, append_assoc))) in\n'
              f'    (at.0.1 (grind, grind, grind, (grind, grind, grind (drop_of_length-le b {{i = {total}}} omega), {nest([f"o{i}" for i in range(n)])})),\n'
              f'     sym (at.1 ∙ grind ({", ".join(f"y{i}" for i in range(n))})))\n')
    sp.append(f'pub deneb_{name}_reject : (b {xs} : List ℕ) → b ≡ {cat} → {lens}\n'
              f'    (read_value (deneb_{name} false) b).0 → (field_reads [ {", ".join(f"x{i}" for i in range(n))} ] {ss}).0\n'
              f'deneb_{name}_reject b {xs} cat {" ".join(f"l{i}" for i in range(n))} ok =\n'
              f'    let ss = {ss} in let xs = [ {", ".join(f"x{i}" for i in range(n))} ] in\n'
              f'    let at = read_struct_at ss b xs (struct_parts_of ss b xs grind (grind (cat, append-nil, append_assoc))) in\n'
              f'    (at.0.0 ok).3.3\n')
    rootlist = ', '.join(f'root (build_tree ({sch[i]}) m{i} false [])' for i in range(n))
    sp.append(f'pub deneb_{name}_root : ({ms} : Value) →\n'
              f'    root (build_tree (deneb_{name} false) (sequence (values {vs})) false []) ≡ merkle_roots {d} [ {rootlist} ]\n'
              f'deneb_{name}_root {ms} =\n'
              f'    let ss = {ss} in let vs = {vs} in\n'
              f'    ap root (struct_tree ss vs) ∙ tree_roots {d} _\n')

    # proofs
    ns = lambda base, i: f'known.{base}{suffix(i)}'
    fm = lambda i: model_antt(fields[i], f's.{names[i]}')
    p = f'structs-deneb-impl-Fixed-for-{name}'
    pf.append(f'pub {p}-write-returns {{𝓁}} : needs.{p}-write-returns-goal {{𝓁}}\n{p}-write-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              + ''.join(f'    let e{i} = {ns("write", i)}.ensures.value in\n' for i in range(n)) +
              f'    let w = deneb_{name}_write {" ".join(f"({fm(i)})" for i in range(n))} {" ".join(f"e{i}.0 e{i}.2" for i in range(n))} in\n'
              f'    rw (s.is) (w.0, grind (w.1, {", ".join(f"e{i}.1" for i in range(n))}, append_assoc), w.2)\n')
    pf.append(f'pub {p}-valid-returns {{𝓁}} : needs.{p}-valid-returns-goal {{𝓁}}\n{p}-valid-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              + ''.join(f'    let e{i} = {ns("valid", i)}.ensures.value in\n' for i in range(n)) +
              f'    let w = deneb_{name}_write {" ".join(f"({fm(i)})" for i in range(n))} {" ".join(f"e{i}.0 e{i}.1" for i in range(n))} in\n'
              f'    rw (s.is) (w.0, w.2)\n')
    pf.append(f'pub {p}-root-returns {{𝓁}} : needs.{p}-root-returns-goal {{𝓁}}\n{p}-root-returns known =\n'
              f'    let s = known.fields_of-self in\n'
              f'    let t = deneb_{name}_root {" ".join(f"({fm(i)})" for i in range(n))} in\n'
              f'    rw (s.is) (grind (t, known.merkle.ensures.value, {", ".join(ns("root", i) + ".ensures.value" for i in range(n))}))\n')
    d_ = f'structs-deneb-impl-{name}-ssz_decode'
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
              f'    deneb_{name}_read b {xs} {" ".join("(" + model_antt(fields[i], f"known.{okname(i)}.field-0") + ")" for i in range(n))} cat {lens_k}\n'
              f'        {" ".join(f"y{i}.0 y{i}.1" for i in range(n))}\n')
    for i in range(n):
        if fields[i][0] in ('struct', 'bool'):
            # Only these refuse bytes of the right width.
            g = f'{d_}-returns-in-Err{suffix(i)}'
            proj = 'r' + ''.join('.1' for _ in range(i)) + '.0'
            pf.append(f'pub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\n{g} known =\n{common}'
                      f'    let bad : (read_value ({sch[i]}) x{i}).0 → ⊥ = rw known.{errname(i)}.is at {ns("read", i)}.ensures.value in\n'
                      f'    λ ok. let r = deneb_{name}_reject b {xs} cat {lens_k} ok in bad {proj}\n')
    return '\n'.join(rt), '\n'.join(sp), '\n'.join(pf)


RT_HEAD = '''#![dialect(Rust)]

//! Generated by tools/structs.py from the Deneb schemas of specs/Lib.antt. Do not edit.

use crate::{Error, Root, Value};
use super::{Fixed, U256, bytes_value, merkle};
'''

SPEC_HEAD = '''-- Generated by tools/structs.py from the Deneb schemas in Lib.antt. Do not edit.

from Prim.Native.Nat use ℕ, zero, suc, ◌<◌, ◌+◌, ◌^◌
from std.List use List, [], ◌∷◌, ◌++◌, append_assoc, append-nil
from std.Bool use Bool, false, true, cond
from std.Path use ◌≡◌, refl, ap, sym, ◌∙◌
from std.Logic use ◌↔◌
from native.List use length, length-append, replicate, drop_of_length-le
from package.Rattle.ssz.specs use Schema, Value, write_value, read_value, build_tree, root, sequence, values
from package.Rattle.ssz.specs use unsigned, byte_vector, byte_list, bit_vector, bit_list, boolean, list_of, vector_of
from package.Rattle.ssz.specs.Structs use write_struct_ok, write_struct_wire, read_struct_at, struct_parts_of, struct_tree, tree_roots, merkle_roots, field_reads
from package.Rattle.ssz.specs use {imports}
'''

PROOF_HEAD = '''-- Generated by tools/structs.py. Do not edit.

from RattleGenerated.Prelude use ThisTarget
mod StructsDeneb ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
from Prim.Native.Nat use ℕ
from std.List use append_assoc, ◌++◌
from std.Path use ◌≡◌, ap, ◌∙◌
from std.Bool use false
use Rattle.ssz.crate.needs as needs
from Rattle.ssz.specs use read_value, number, octets, truth, unsigned, byte_vector, boolean
from Rattle.ssz.specs use {imports}
from Rattle.ssz.specs.Structs use split_cat, split_len
from Rattle.ssz.specs.StructsDeneb use {lemmas}
'''


def main():
    rts, sps, pfs = [], [], []
    for name in TYPES:
        assert all(plain(f) for f in SCHEMAS[name][1]), name
        r, s, p = plain_type(name)
        rts.append(r)
        sps.append(s)
        pfs.append(p)
    (ROOT / 'src/structs/deneb.rt').write_text(RT_HEAD + '\n' + '\n'.join(rts))
    imports = ', '.join(f'deneb_{t}' for t in TYPES)
    (ROOT / 'specs/StructsDeneb.antt').write_text(SPEC_HEAD.format(imports=imports) + '\n' + '\n'.join(sps))
    lemmas = ', '.join(f'deneb_{t}_{k}' for t in TYPES for k in ('write', 'read', 'reject', 'root'))
    (ROOT / 'proofs/StructsDeneb.antt').write_text(PROOF_HEAD.format(imports=imports, lemmas=lemmas) + '\n' + '\n'.join(pfs))


if __name__ == '__main__':
    main()
