#!/usr/bin/env python3
"""Paired rounds on CPU 1, every contestant once a round in rotating order: pair.py OUT.csv ROUNDS PLAN...

PLAN names a set below. Each process checks bytes and roots before and after it times, and a failure stops the run.
One row a sample: library, variant, case, op, round, sample_ns, kind. Different kinds of work never share a kind.
"""
import csv, json, os, re, subprocess, sys, time
H = os.path.expanduser('~')
B, FX = os.environ.get('BINS', H + '/bins'), os.environ.get('FX', H + '/fx')
VERSION = os.environ['VERSION']  # our commit
OURS = B + '/ours'
# contestant: (library, variant, program, environment)
WHO = {
    'structs': ('rattle-ssz', f'structs@{VERSION}', OURS, {'SSZ_STRUCTS': '1'}),
    'packed': ('rattle-ssz', f'packed@{VERSION}', OURS, {}),
    'values': ('rattle-ssz', f'values@{VERSION}', OURS, {}),
    'generated': ('dynamic-ssz', 'generated@v1.5.0', B + '/dz150', {}),
    'reflection': ('dynamic-ssz', 'reflection@v1.5.0', B + '/dz150', {'MODE': 'reflection'}),
    'generated-140': ('dynamic-ssz', 'generated@v1.4.0', B + '/dz140', {}),
}
KIND = {'Unmarshal': 'decode', 'Marshal': 'encode', 'HashTreeRoot': 'root', 'UnmarshalReader': 'stream decode', 'MarshalWriter': 'stream encode',
        'Tree': 'build a tree', 'Prove': 'prove', 'ProveMany': 'prove many', 'Verify': 'verify', 'VerifyMany': 'verify many', 'PresetSchema': 'new preset'}
OP = {('values', o): 'Typed' + o for o in ('Unmarshal', 'Marshal', 'HashTreeRoot', 'UnmarshalReader', 'MarshalWriter')}


def kind(who, op):
    if who == 'packed' and op == 'Unmarshal': return 'packed unpack'          # checks and copies the bytes; no named fields
    if who == 'packed' and op in ('UnmarshalReader', 'MarshalWriter'): return KIND[op] + ', packed'
    if who == 'packed' and op == 'Marshal': return 'packed encode'            # returns the bytes it kept, with new offsets
    if who == 'values' and op in ('Unmarshal', 'UnmarshalReader'): return KIND[op] + ', tree of values'
    return KIND[op]


DENEB = ['block-mainnet', 'block-minimal', 'state-mainnet', 'state-minimal']
GLOAS = ['gloas-block-0', 'gloas-block-1', 'gloas-block-4', 'gloas-state-0', 'gloas-state-big']
CORE = [(w, o) for o in ('Unmarshal', 'Marshal', 'HashTreeRoot') for w in ('structs', 'packed', 'generated', 'generated-140', 'reflection')]
STREAM = [(w, o) for o in ('UnmarshalReader', 'MarshalWriter') for w in ('structs', 'packed', 'values', 'generated', 'generated-140', 'reflection')]
PROOFS = [(w, o) for o in ('Tree', 'Prove', 'ProveMany', 'Verify', 'VerifyMany') for w in ('values', 'generated', 'generated-140')]
TWO = CORE + [(w, 'PresetSchema') for w in ('packed', 'generated', 'reflection')]
PLANS = {'deneb': (DENEB, CORE), 'gloas': (GLOAS, CORE), 'stream': (['block-mainnet', 'state-mainnet', 'gloas-block-1'], STREAM),
         'proofs': (['block-mainnet', 'state-minimal', 'gloas-block-1'], PROOFS), 'presets': (['two-blocks', 'two-states'], TWO)}
# The first is proved alone, all of them together: validator 1000, a checkpoint's root and a balance of
# a state, or fields of a block.
INDICES = {'state-': '94557999989736,105,24189255811077', 'block-': '201,11,8', 'gloas-block-': '392,11,8', 'two-': ''}


def call(who, case, op):
    _, _, program, env = WHO[who]
    args = [FX, case, '0' * 64 if case.startswith('two-') else json.load(open(f'{FX}/{case}-meta.json'))['htr']]
    env = {**os.environ, **env, 'INDICES': next((v for k, v in INDICES.items() if case.startswith(k)), '')}
    out = subprocess.run(['taskset', '-c', '1', program, *args, OP.get((who, op), op)], capture_output=True, text=True, env=env)
    if out.returncode: raise SystemExit(f'FAILED {who} {case} {op}: {out.stderr[-600:]}')
    return re.search(r'^\w+ \d+ (\d+) ns/op', out.stdout, re.M)[1]


def main():
    path, rounds = sys.argv[1], int(sys.argv[2])
    new = not os.path.exists(path)
    with open(path, 'a', newline='') as f:
        w = csv.writer(f, lineterminator='\n')
        if new: w.writerow(['library', 'variant', 'case', 'op', 'round', 'sample_ns', 'kind'])
        for plan in sys.argv[3:]:
            cases, jobs = PLANS[plan]
            for case in cases:
                # Our structs hold no block of the minimal fixture: its blob limit is that of an older preset.
                here = [j for j in jobs if not (j[0] == 'structs' and case in ('block-minimal', 'two-blocks'))]
                start = time.time()
                for r in range(rounds):
                    k = r * 7 % len(here)
                    for who, op in here[k:] + here[:k]:
                        lib, var, _, _ = WHO[who]
                        w.writerow([lib, var, case, op, r, call(who, case, op), kind(who, op)]); f.flush()
                print(f'{time.strftime("%H:%M:%S")} {plan} {case} {time.time() - start:.0f}s', flush=True)


if __name__ == '__main__':
    main()
