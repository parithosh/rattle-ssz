"""Generate ordinary Rattle Rust-dialect tests from the official v0.2.0 SSZ directory."""

import json
import sys
from pathlib import Path


def schema(t):
    kind = t['kind']
    if kind.startswith('Progressive'):
        inner = schema(dict(t, kind=kind.removeprefix('Progressive')))
        mask = ','.join(str(bool(bit)).lower() for bit in t.get('activeFields', []))
        return f'Schema::Progressive(Box::new({inner}), vec![{mask}])'
    if kind == 'CompatibleUnion':
        options = [f"({int(o['selector'])}, {schema(o['type'])})" for o in t['options']]
        return 'Schema::CompatibleUnion(vec![' + ','.join(options) + '])'
    if kind == 'Container':
        fields = [schema(f['type']) for f in t['fields']]
        return 'Schema::Container(vec![' + ','.join(fields) + '])'
    if kind in ('BitList', 'BitVector', 'ByteList', 'ByteVector', 'List', 'Vector'):
        item = f"Box::new({schema(t['elementType'])}), " if 'elementType' in t else ''
        size = t.get('length', t.get('limit'))
        bound = 'usize::MAX' if size is None else int(size)
        return f'Schema::{kind}({item}{bound})'
    if kind in ('Uint8', 'Uint16', 'Uint32', 'Uint64', 'Uint128', 'Uint256'):
        return 'Schema::' + kind
    return {'Boolean': 'Schema::Bool', 'Byte': 'Schema::Uint8'}[kind]


def octets(text):
    return list(bytes.fromhex(text.removeprefix('0x')))


def value(t, v):
    kind = t['kind'].removeprefix('Progressive')
    if kind == 'CompatibleUnion':
        tag = int(v['selector'])
        option = next(o['type'] for o in t['options'] if o['selector'] == tag)
        return f"Value::CompatibleSelected({tag}, Box::new({value(option, v['data'])}))"
    if kind == 'Container':
        fields = [value(f['type'], v[f['name']]) for f in t['fields']]
        return 'Value::Sequence(vec![' + ','.join(fields) + '])'
    if kind in ('List', 'Vector'):
        if t['elementType']['kind'] == 'Byte':
            items = [f'Value::Uint8({byte})' for byte in octets(v)]
        else:
            items = [value(t['elementType'], item) for item in v]
        return 'Value::Sequence(vec![' + ','.join(items) + '])'
    if kind in ('BitList', 'BitVector'):
        word = int.from_bytes(octets(v), 'little')
        count = t.get('length', word.bit_length() - 1)
        bits = ['true' if word >> i & 1 else 'false' for i in range(count)]
        return 'Value::Bits(vec![' + ','.join(bits) + '])'
    if kind in ('ByteList', 'ByteVector'):
        return f'Value::Bytes(vec!{octets(v)})'
    if kind == 'Byte':
        return f'Value::Uint8({int(v, 16)})'
    if kind == 'Boolean':
        return 'Value::Bool(true)' if v else 'Value::Bool(false)'
    if kind == 'Uint256':
        return f"Value::Uint256({list(int(v).to_bytes(32, 'little'))})"
    return f'Value::{kind}({int(v)})'


paths = sorted(Path(sys.argv[1]).glob('*/*/*.json'))
if len(paths) != 384:
    sys.exit(f'Expected 384 SSZ v0.2.0 fixtures, found {len(paths)}')
print('use super::*;')
for i, path in enumerate(paths):
    case = json.loads(path.read_text())
    descriptor = case['typeDescriptor']
    packed = 'Union' not in schema(descriptor)
    print(f'#[test] fn vector_{i}() {{')
    print(f'    let s = {schema(descriptor)};')
    print(f"    let input: &[u8] = &{octets(case['serialized'])};")
    if case['valid']:
        print(f"    let expected = {value(descriptor, case['value'])};")
        print('    assert_eq!(s.decode(input).unwrap(), expected);')
        print('    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);')
        print(f"    assert_eq!(s.hash_tree_root(&expected).unwrap(), {octets(case['root'])});")
        if descriptor['kind'] == 'ProgressiveList' and descriptor['elementType']['kind'] == 'Byte':
            # EIP-7916 aliases ProgressiveByteList to ProgressiveList[byte].
            print('    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);')
            print(f"    let bytes = Value::Bytes(vec!{octets(case['value'])});")
            print('    assert_eq!(b.decode(input).unwrap(), bytes);')
            print('    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);')
            print(f"    assert_eq!(b.hash_tree_root(&bytes).unwrap(), {octets(case['root'])});")
        if packed:
            print('    let record = s.unpack(input).unwrap();')
            print('    assert_eq!(record.encode().as_slice(), input);')
            print(f"    assert_eq!(record.hash_tree_root(), {octets(case['root'])});")
    else:
        print('    assert!(s.decode(input).is_err());')
        if packed:
            print('    assert!(s.unpack(input).is_err());')
    print('}')


for group, count in [('proof', 37), ('multiproof', 10)]:
    paths = sorted((Path(sys.argv[1]).parent / group).glob('*/*/*.json'))
    if len(paths) != count:
        sys.exit(f'Expected {count} {group} vectors, found {len(paths)}')
    for i, path in enumerate(paths):
        case = json.loads(path.read_text())
        valid = str(case['valid']).lower()
        print(f'#[test] fn {group}_{i}() {{')
        if case['valid'] or 'leaf' not in case and group == 'proof':
            print(f"    let s = {schema(case['typeDescriptor'])};")
            print(f"    let tree = s.tree(&s.decode(&{octets(case['serialized'])}).unwrap()).unwrap();")
        if group == 'proof':
            index = int(case['index'])
            if 'leaf' not in case:
                print(f'    assert!(tree.prove({index}).is_none());')
            else:
                branch = ','.join('&' + str(octets(h)) for h in case['branch'])
                print(f"    let p = Proof::from_bytes(&{octets(case['leaf'])}, &[{branch}]);")
                print(f"    assert_eq!(p.as_ref().is_some_and(|p| p.verify({index}, {octets(case['root'])})), {valid});")
                if case['valid']:
                    print(f'    let actual = tree.prove({index}).unwrap();')
                    print('    let expected = p.unwrap();')
                    print('    assert_eq!(actual.leaf, expected.leaf);')
                    print('    assert_eq!(actual.siblings, expected.siblings);')
        else:
            indices = list(map(int, case['indices']))
            leaves = list(map(octets, case['leaves']))
            helpers = list(map(octets, case['proof']))
            print(f'    let p = MultiProof {{ leaves: vec!{leaves}, helpers: vec!{helpers} }};')
            print(f"    assert_eq!(p.verify(&{indices}, {octets(case['root'])}), {valid});")
            if case['valid']:
                print(f'    let actual = tree.prove_many(&{indices}).unwrap();')
                print('    assert_eq!(actual.leaves, p.leaves);')
                print('    assert_eq!(actual.helpers, p.helpers);')
        print('}')
