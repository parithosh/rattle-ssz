#!/usr/bin/env python3
"""Generate borrowed views of SSZ containers: `check` once, then read fields straight from the bytes.

    python3 tools/borrowed.py              # every fork
    python3 tools/borrowed.py fulu         # one of them

Reads the same schemas as tools/structs.py (it imports its parser) and writes src/borrowed/FORK.rt and the laws its
named containers owe, proofs/Impls.antt. Every check and getter is generic code in src/borrowed.rt, proved once;
a fork's file only names each container's field list and its getters. Kept apart from tools/structs.py so that the
threads that edit the struct generator merge without conflicts.
"""
import re
import sys

argv, sys.argv = sys.argv, sys.argv[:1]
import structs as S  # noqa: E402

sys.argv = argv
ROOT = S.ROOT
FORKS = [*S.OLD, 'deneb', 'electra', 'fulu', 'gloas']


def body(s):
    """The schema a named alias stands for, else the schema."""
    if s[0] == 'struct':
        t = S.SCHEMAS[s[1]]
        if t[0] == 'alias':
            return t[1]
    return s


def is_container(s):
    return s[0] == 'struct' and S.SCHEMAS[s[1]][0] in ('container', 'pcontainer')


def sizes(n):
    """A preset's number as the const parameters `S, L`: the minimal preset's, then mainnet's."""
    return f'{n[0]}, {n[1]}'


def kind(s, life):
    """The view type that checks and reads a field of schema `s`, borrowing for `life`."""
    s = body(s)
    k = s[0]
    if k == 'uint':
        return {1: 'u8', 8: 'u64', 32: f"U256<{life}>"}[s[1]]
    if k == 'bool':
        return 'bool'
    if k == 'byte_vector':
        if s[1][0] == s[1][1] and s[1][0] <= 32:
            return f'[u8; {s[1][0]}]'
        return f"Bytes<{life}, {sizes(s[1])}>"
    if k == 'byte_list':
        return f"ByteList<{life}, {sizes(s[1])}>"
    if k == 'bit_vector':
        return f"BitVector<{life}, {sizes(s[1])}>"
    if k == 'bit_list':
        return f"BitList<{life}, {sizes(s[1])}>"
    if k == 'list_of':
        return f"List<{life}, {kind(s[1], life)}, {sizes(s[2])}>"
    if k == 'vector_of':
        return f"Vector<{life}, {kind(s[1], life)}, {sizes(s[2])}>"
    if k == 'prog':
        return f"Prog<{kind(s[1], life)}>"
    if is_container(s):
        return f"View<{life}, {s[1]}Fields>"
    raise ValueError(s)


def cond(n, m):
    return f'(cond {m} {n[0]} {n[1]})'


def schema(s, m):
    """The schema of `kind(s)`, as its `Kind` impl states it, at the preset `m`."""
    s = body(s)
    k = s[0]
    if k == 'uint':
        return f'specs.unsigned {s[1]}'
    if k == 'bool':
        return 'specs.boolean'
    if k == 'byte_vector':
        if s[1][0] == s[1][1] and s[1][0] <= 32:
            return f'specs.byte_vector {s[1][0]}'
        return f'specs.byte_vector {cond(s[1], m)}'
    if k in ('byte_list', 'bit_vector', 'bit_list'):
        return f'specs.{k} {cond(s[1], m)}'
    if k in ('list_of', 'vector_of'):
        return f'specs.{k} ({schema(s[1], m)}) {cond(s[2], m)}'
    if k == 'prog':
        return f'specs.progressive_of ({schema(s[1], m)}) []'
    if is_container(s):
        return f'{"specs." if s[1] in S.SHARED else S.SM}{S.owner(s[1])}_{s[1]} {m}'
    raise ValueError(s)


def model(s, x):
    """The value of `kind(s)`'s view `x`, as its `Kind` impl states it."""
    s = body(s)
    k = s[0]
    if k == 'uint':
        return {1: f'specs.number 1 {x}', 8: f'specs.number 8 {x}', 32: f'specs.wide {x}.bytes.now'}[s[1]]
    if k == 'bool':
        return f'specs.truth {x}'
    if k == 'byte_vector':
        return f'specs.octets {x}' if s[1][0] == s[1][1] and s[1][0] <= 32 else f'specs.octets {x}.bytes.now'
    if k == 'byte_list':
        return f'specs.octets {x}.bytes.now'
    if k in ('bit_vector', 'bit_list'):
        return f'specs.leaf_value (specs.{k} {cond(s[1], x + ".minimal")}) {x}.bytes.now'
    if k in ('list_of', 'vector_of') or is_container(s):
        return f'(specs.read_value ({schema(s, x + ".minimal")}) {x}.bytes.now).1'
    if k == 'prog':
        return model(s[1], x + '.inner')
    raise ValueError(s)


def preset(s, x):
    """The preset `kind(s)`'s view `x` holds, if the preset can set its value: `x.minimal`, or none for a plain value."""
    s = body(s)
    k = s[0]
    if k in ('uint', 'bool') or (k == 'byte_vector' and s[1][0] == s[1][1] and s[1][0] <= 32):
        return None
    if k == 'prog':
        return preset(s[1], x + '.inner')
    return x + '.minimal'


def held(f, value):
    """An accessor's promise: the field's value, and the preset of the view that holds it, the one this view was read under."""
    p = preset(f, 'result')
    return value if p is None else f'({value}) × ({p} ≡ self.now.minimal)'


def fields_type(fs):
    out = 'Nil'
    for f in reversed(fs):
        out = f"Cons<{kind(f, chr(39) + 'static')}, {out}>"
    return out


def container(name):
    fs = S.SCHEMAS[name][1]
    names = S.FIELDS[name]
    N = f'{S.SM}{S.F}_{name}'
    members = '[ ' + ', '.join(schema(f, 'm') for f in fs) + ' ]'
    out = [f'/// The fields of a `{name}`, first to last.',
           f'pub type {name}Chain = {fields_type(fs)};',
           '',
           f'/// The fields of a `{name}`, by name: a container that holds one holds its view by this name.',
           '#[derive(Clone, Copy)]',
           f'pub struct {name}Fields;',
           '',
           f'impl Fields for {name}Fields {{',
           f'    ghost members = {{ λ m. {members} }};',
           DELEGATE.format(chain=f'{name}Chain'),
           '}',
           '',
           f'impl Named for {name}Fields {{',
           f'    ghost schema = {{ λ m. {N} m }};',
           f'    ghost mask = {{ λ m. {mask_text(name)} }};',
           '',
           '    #[inline(always)]',
           '    #[total]',
           f'    fn word(_minimal: bool) -> Option<[u8; 32]> {{ {word_text(name)} }}',
           *parts_lines(name),
           '}',
           '',
           f'/// A checked `{name}`: its bytes, read where they lie.',
           f"pub type {name}View<'a> = View<'a, {name}Fields>;",
           '',
           f"impl<'a> View<'a, {name}Fields> {{"]
    takes = f'pub fn ssz_decode(bytes: &[u8], minimal: bool)' in struct_source(name)
    call = f'{S.F}::{name}::ssz_decode(self.bytes{", self.minimal" if takes else ""})'
    out += ['    /// The decoded struct.',
            '    #[total]',
            f'    pub fn to_struct(&self) -> {S.F}::{name}',
            f'        ensures {{ result ≡ (specs.read_value ({N} self.now.minimal) self.now.bytes.now).1 }}',
            '    {',
            f'        self.decode::<{S.F}::{name}>()',
            '    }']
    whole = f'(specs.read_value ({N} self.now.minimal) self.now.bytes.now).1'
    for i, (f, g) in enumerate(zip(fs, names)):
        t = kind(f, "'a")
        out += ['',
                '    #[inline(always)]',
                '    #[total]',
                f'    pub fn {g}(&self) -> {t}',
                f'        ensures {{ {held(f, model(f, "result") + " ≡ Borrowed.field_value " + whole + " " + str(i))} }}',
                '    {',
                f'        self.field::<{t}>({i})',
                '    }']
    out.append('}')
    arg = 'minimal' if takes else '_minimal'
    out += ['',
            f'impl Decoded for {S.F}::{name} {{',
            f'    ghost schema = {{ λ m. {N} m }};',
            '    ghost value = { λ x. x };',
            '',
            '    #[inline(always)]',
            '    #[total]',
            f'    fn decode(bytes: &[u8], {arg}: bool) -> Result<{S.F}::{name}, Error> {{ {call.replace("self.bytes", "bytes").replace("self.minimal", "minimal")} }}',
            '}']
    return '\n'.join(out)


DELEGATE = """
    #[inline]
    #[total]
    fn valid(minimal: bool) -> bool {{ {chain}::valid(minimal) }}

    #[inline(always)]
    #[total]
    fn size(minimal: bool) -> Option<usize> {{ {chain}::size(minimal) }}

    #[inline(always)]
    #[total]
    fn fixed(minimal: bool) -> Option<usize> {{ {chain}::fixed(minimal) }}

    #[inline(always)]
    #[total]
    fn inline(bytes: &[u8], h: usize, minimal: bool) -> Result<(), Error> {{ {chain}::inline(bytes, h, minimal) }}

    #[inline(always)]
    #[total]
    fn next(bytes: &[u8], h: usize, minimal: bool) -> usize {{ {chain}::next(bytes, h, minimal) }}

    #[inline(always)]
    #[total]
    fn table(bytes: &[u8], h: usize, prev: usize, first: bool, minimal: bool) -> bool {{ {chain}::table(bytes, h, prev, first, minimal) }}

    #[inline(always)]
    #[total]
    fn parts(bytes: &[u8], h: usize, prev: usize, minimal: bool) -> Result<(), Error> {{ {chain}::parts(bytes, h, prev, minimal) }}

    #[inline(always)]
    #[total]
    fn part<'b>(bytes: &'b [u8], h: usize, i: usize, minimal: bool) -> &'b [u8] {{ {chain}::part(bytes, h, i, minimal) }}

    #[inline]
    #[total]
    fn plan_fields(bytes: &[u8], h: usize, minimal: bool, plan: &mut Plan, refs: &mut Vec<Ref>) {{ {chain}::plan_fields(bytes, h, minimal, plan, refs) }}"""


def mask_of(name):
    t = S.SCHEMAS[name]
    return t[2] if t[0] == 'pcontainer' else []


def mask_text(name):
    return '[ ' + ', '.join('true' if b else 'false' for b in mask_of(name)) + ' ]' if mask_of(name) else '[]'


def parts_lines(name):
    """A container that struct `Rowed` lays out as rows offers its field schemas, so a list of its views hashes as rows."""
    if not S.rowed(('struct', name)):
        return []
    parts = ', '.join(S.runtime_schema(f) for f in S.SCHEMAS[name][1])
    return ['', '    #[inline(always)]', '    #[total]', f'    fn row_parts(_minimal: bool) -> Option<Vec<Schema>> {{ Some(vec![{parts}]) }}']


def word_text(name):
    m = mask_of(name)
    if not m:
        return 'None'
    assert all(m), name
    bits = [0] * 32
    for i, b in enumerate(m):
        if b:
            bits[i // 8] |= 1 << (i % 8)
    return 'Some([' + ', '.join(map(str, bits)) + '])'


def struct_source(name):
    """The struct's own impl in src/structs/FORK.rt, which says whether its `ssz_decode` takes the preset."""
    text = (ROOT / f'src/structs/{S.F}.rt').read_text()
    start = text.index(f'\npub struct {name} ')
    end = text.find('\npub struct ', start + 1)
    return text[start:end if end >= 0 else len(text)]


def laws(name):
    """The laws `Named` asks of a container: its schema's shape, and a progressive container's mask."""
    t = S.SCHEMAS[name]
    fs = t[1]
    N = f'{S.F}_{name}'
    imp = f'borrowed-{S.F}-impl-Named-for-{name}Fields'
    members = lambda m: '[ ' + ', '.join(schema(f, m).replace('specs.', '').replace('Forks.', '') for f in fs) + ' ]'
    fimp = f'borrowed-{S.F}-impl-Fields-for-{name}Fields'
    out = [f'pub {fimp}-wide : (m : Bool) → Valid (members ({members("m")})) → Wide ({members("m")})',
           f'{fimp}-wide true v = grind (v)',
           f'{fimp}-wide false v = grind (v)',
           '',
           f'pub {imp}-shape : (m : Bool) → unwrap ({N} m) ≡ container (members ({members("m")}))',
           f'{imp}-shape true = refl',
           f'{imp}-shape false = refl',
           '',
           f'pub {imp}-wrap : (m : Bool) → Valid (unwrap ({N} m)) → Valid ({N} m)']
    if t[0] == 'pcontainer':
        out += [f'{imp}-wrap true v = (grind, v)', f'{imp}-wrap false v = (grind, v)']
    else:
        out += [f'{imp}-wrap m v = v']
    mask = mask_text(name)
    out += ['', f'pub {imp}-masked : (m : Bool) → elim (eqb (length {{A = Bool}} {mask}) 0) [ true ↦ {N} m ≡ container (members ({members("m")})) | '
            f'false ↦ ({N} m ≡ progressive_of (container (members ({members("m")}))) {mask}) × (◌≡◌ {{A = List Bool}} {mask} (replicate (length ({members("m")})) true)) × (0 < length ({members("m")})) ]']
    if mask != '[]':
        out += ['unfolding replicate']
    out += [f'{imp}-masked true = grind', f'{imp}-masked false = grind']
    return '\n'.join(out) + '\n'


HEAD = '''#![dialect(Rust)]

//! Generated by tools/borrowed.py from the {Fork} schemas. Do not edit.

use crate::structs::{fork};
use crate::{{Error, Schema}};
use crate::packed::hash::{{Plan, Ref}};
use super::{{{uses}}};

ghost {{ use Rattle.ssz.specs }};
ghost {{ from std.Bool use cond }};
ghost {{ use Rattle.ssz.specs.Borrowed }};
ghost {{ use Rattle.ssz.specs.Forks }};
'''

LAWS_HEAD = '''-- Generated by tools/borrowed.py. Do not edit.
-- The laws each borrowed view's field list owes `Named`: the container (or progressive container) its schema is.
from std.Bool use Bool, true, false
from std.Path use ◌≡◌, refl
from std.List use List, [], ◌∷◌
from Rattle.ssz.specs use Valid, container, members, unsigned, boolean, byte_vector, byte_list, bit_vector, bit_list, list_of, vector_of, progressive_of
from Rattle.ssz.specs.Borrowed use unwrap, Wide
from native.Bool use eqb
from native.List use length, replicate
from Prim.Native.Nat use ◌<◌
'''


def names():
    return [n for n, t in S.SCHEMAS.items() if t[0] in ('container', 'pcontainer') and n not in S.SHARED]


def generate(fork):
    S.configure(fork)
    body = ''.join('\n' + container(n) + '\n' for n in names())
    used = [u for u in ('Bytes', 'BitList', 'BitVector', 'ByteList', 'Cons', 'Decoded', 'Fields', 'List', 'Named', 'Nil', 'Prog', 'U256',
                        'Vector', 'View') if re.search(rf'\b{u}\b', body)]
    text = HEAD.format(Fork=fork.capitalize(), fork=fork, uses=', '.join(used))
    if S.SHARED:
        text += f'pub use super::deneb::{{{", ".join(n + x for n in S.SHARED for x in ("Fields", "View"))}}};\n'
    text += body
    (ROOT / f'src/borrowed/{fork}.rt').write_text(text)
    imports = ', '.join(f'{S.F}_{n}' for n in names())
    module = 'Rattle.ssz.specs' if S.SM == 'specs.' else 'Rattle.ssz.specs.Forks'
    words = ''.join(word_proof(n) for n in names() if mask_of(n))
    return f'from {module} use {imports}\n', ''.join('\n' + laws(n) for n in names()), words


def word_proof(name):
    """A progressive view's `word` goal: its literal is the chunk of the mask, seen once `pack_bits` unfolds."""
    g = f'borrowed-{S.F}-impl-Named-for-{name}Fields-word-returns'
    return f'\npub {g} {{𝓁}} : needs.{g}-goal {{𝓁}}\nunfolding Rattle.ssz.specs.pack_bits native.List.replicate\n{g} known = grind\n'


def main():
    heads, bodies, words = [], [], []
    for fork in FORKS:
        h, b, w = generate(fork)
        heads.append(h)
        bodies.append(b)
        words.append(w)
    (ROOT / 'proofs/Impls.antt').write_text(LAWS_HEAD + from_std() + ''.join(heads) + ''.join(bodies))
    (ROOT / 'proofs/BorrowedWords.antt').write_text(WORDS_HEAD + ''.join(words))


WORDS_HEAD = '''-- Generated by tools/borrowed.py. Do not edit.
-- The chunk of each progressive view's active-field mask, as `Named::word` returns it.

from RattleGenerated.Prelude use ThisTarget
mod BorrowedWords ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
use Rattle.ssz.crate.needs as needs
'''


def from_std():
    return 'from std.Bool use cond\n'


if __name__ == '__main__':
    main()
