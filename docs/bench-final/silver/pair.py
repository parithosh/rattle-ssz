#!/usr/bin/env python3
"""Interleaved rounds of rattle-ssz, libssz and Silver, whose operations differ. Usage: pair.py RAW ROUNDS CASE...

Each round runs every (contestant, operation) once, in rotating order, pinned to CPU 1. RAW rows: contestant,case,op,round,ns.
"""
import json, os, re, subprocess, sys
H = os.path.expanduser('~'); D = H + '/heldout'
OURS, LIB, SIL = H + '/bins/bc903aa-avx512', H + '/rc/target-%s/release/libssz', H + '/bins/silver-bench'
raw, rounds, cases = open(sys.argv[1], 'a'), int(sys.argv[2]), sys.argv[3:]
DEC, ENC, ROOT = 'Unmarshal', 'Marshal', 'HashTreeRoot'

def jobs(case):
    block = '-block-' in case
    j = [(n, b, s, op) for n, b, s in (('packed', OURS, 0), ('structs', OURS, 1), ('libssz-noavx', LIB % 'noavx', 0))
         for op in (DEC, ENC, ROOT)]
    j += [('libssz-native', LIB % 'native', 0, op) for op in (DEC, ENC)]
    ops = ('Accept', 'Root', 'AcceptRoot', 'Encode') if block else \
          ('Load', 'LoadRoot', 'LoadBlsRoot', 'CachedRoot', 'Encode', 'Change1Root', 'Change1', 'ChangeSlotRoot', 'ChangeSlot')
    return j + [('silver', SIL, 0, op) for op in ops]

def run(b, s, case, op):
    env = {k: v for k, v in os.environ.items() if k != 'SSZ_STRUCTS'}
    if s: env['SSZ_STRUCTS'] = '1'
    root = json.load(open(f'{D}/{case}-meta.json'))['htr']
    out = subprocess.run(['taskset', '-c', '1', b, D, case, root, op], capture_output=True, text=True, env=env)
    if out.returncode: raise SystemExit(f'FAILED {b} {case} {op}: {out.stderr[-400:]}')
    return int(re.search(rf'^{op} \d+ (\d+) ns/op', out.stdout, re.M)[1])

for case in cases:
    j = jobs(case)
    for r in range(rounds):
        k = r * 5 % len(j)
        for n, b, s, op in j[k:] + j[:k]:
            raw.write(f'{n},{case},{op},{r},{run(b, s, case, op)}\n'); raw.flush()
    print(case, 'done', flush=True)
