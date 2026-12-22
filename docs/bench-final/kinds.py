#!/usr/bin/env python3
"""What each timed operation does, so that different work never shares a column. The only place that decides it.

Usage: kinds.py FILE.csv...      adds or refreshes the columns `kind` and `how` (from `library`, `case` and `op`)

Libraries of ours: `rattle-ssz` is the native structs, `rattle-ssz-packed` the packed record, `rattle-ssz-generic` the
old schema-driven `Value`, `rattle-ssz-view` the borrowed view (not timed yet).
"""
import csv, os, sys

DECODE, CHECK, UNPACK, ENCODE, ROOT, CHANGE = 'decode', 'check', 'packed unpack', 'encode', 'root', 'root after a change'
# End to end, the only rows compared across kinds, with the difference stated.
CHECK_ROOT, DECODE_ROOT, UNPACK_ROOT, LOAD_ROOT = 'check + root', 'decode + root', 'packed unpack + root', 'load + root'
OTHER = {'Load': 'load', 'RoundTrip': 'round trip'}

VALUE = {'Unmarshal': (DECODE, 'builds every field'), 'Marshal': (ENCODE, 'writes every field'),
         'HashTreeRoot': (ROOT, 'from a decoded value'), 'RoundTrip': ('round trip', 'decode, root, encode'),
         'UnmarshalReader': (DECODE, 'builds every field, from a stream'), 'MarshalWriter': (ENCODE, 'writes every field, to a stream')}
# The same work with each call timed alone, so the state of caches and heap before it is known (pairs-afterroot.csv).
for _op in ('Unmarshal', 'Marshal'):
    for _when, _how in (('NoRoot', 'each call alone, no root between'), ('AfterRoot', 'each call right after the root of another copy')):
        VALUE[_op + _when] = (VALUE[_op][0], VALUE[_op][1] + '; ' + _how)
PACKED = {'Unmarshal': (UNPACK, 'schema-driven; keeps a copy of the bytes, no named fields'),
          'Marshal': (ENCODE, 'returns the bytes it kept, with new offsets'),
          'HashTreeRoot': (ROOT, 'from the packed record'), 'RoundTrip': ('packed round trip', 'packed unpack, root, encode')}
GENERIC = {'TypedUnmarshal': ('generic decode', 'schema-driven tree of values, no named fields'),
           'Expand': ('generic decode', 'from the packed record'), 'TypedMarshal': (ENCODE, 'from the generic tree'),
           'TypedHashTreeRoot': (ROOT, 'from the generic tree')}
VIEW = {'Check': (CHECK, 'borrows the bytes; builds nothing'), 'Root': (ROOT, 'from bytes'), 'CheckRoot': (CHECK_ROOT, 'from bytes')}
SILVER = {'Accept': (CHECK, 'slices into the bytes; builds nothing'), 'Root': (ROOT, 'from bytes'), 'AcceptRoot': (CHECK_ROOT, 'from bytes'),
          'Load': ('load', 'columns, key index and every hash tree'),
          'LoadRoot': (LOAD_ROOT, 'also builds columns, a key index and every hash tree; keys known'),
          'LoadBlsRoot': (LOAD_ROOT, 'the same, and decompresses every BLS key'),
          'CachedRoot': (CHANGE, 'cached; nothing changed'), 'Change1Root': (CHANGE, 'cached; one balance'),
          'Change1': (CHANGE, 'cached; one balance, with commit'), 'ChangeSlotRoot': (CHANGE, 'cached; one slot'),
          'ChangeSlot': (CHANGE, 'cached; one slot, with commit')}

def classify(library, case, op):
    if library == 'silver' and op == 'Encode':
        return (ENCODE, 'joins parts already encoded; body only') if '-block-' in case else (ENCODE, 'from its columns')
    table = {'rattle-ssz-packed': PACKED, 'rattle-ssz-generic': GENERIC, 'rattle-ssz-view': VIEW, 'silver': SILVER}.get(library, VALUE)
    return table[op]  # an unknown operation is an error, never a guess

def tag(path):
    rows = list(csv.DictReader(open(path)))
    fields = [f for f in rows[0] if f and f not in ('kind', 'how')] + ['kind', 'how']
    for r in rows:
        r['kind'], r['how'] = classify(r['library'], r['case'], r['op'])
    with open(path + '.tmp', 'w', newline='') as f:
        w = csv.DictWriter(f, fields, extrasaction='ignore', lineterminator='\n'); w.writeheader(); w.writerows(rows)
    os.replace(path + '.tmp', path)  # a reader never sees half a file

if __name__ == '__main__':
    for p in sys.argv[1:]:
        tag(p)
