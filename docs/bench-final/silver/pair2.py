#!/usr/bin/env python3
"""Paired rounds of chosen (contestant, operation) jobs in rotating order. Usage: pair2.py RAW ROUNDS JOBS CASE...

JOBS is a comma-separated list of contestant:op. RAW rows: contestant,case,op,round,ns. Runs on CPU 1.
"""
import json, os, re, subprocess, sys
H = os.path.expanduser('~'); RES, HELD = H + '/ssz-benchmark/res', H + '/heldout'
BIN = {'libssz-noavx': (H + '/rc/target-noavx/release/libssz', 0), 'libssz-native': (H + '/rc/target-native/release/libssz', 0),
       'silver': (H + '/bins/silver-bench', 0)}
for v in ('0ebda3d', 'bc903aa'):
    BIN[v] = (f'{H}/bins/{v}-avx512', 0); BIN[v + '-structs'] = (f'{H}/bins/{v}-avx512', 1)
raw, rounds = open(sys.argv[1], 'a'), int(sys.argv[2])
jobs = [j.split(':') for j in sys.argv[3].split(',')]
for case in sys.argv[4:]:
    d = RES if os.path.exists(f'{RES}/{case}.ssz') else HELD
    root = json.load(open(f'{d}/{case}-meta.json'))['htr']
    for r in range(rounds):
        k = r % len(jobs)
        for n, op in jobs[k:] + jobs[:k]:
            b, s = BIN[n]
            env = {a: v for a, v in os.environ.items() if a != 'SSZ_STRUCTS'}
            if s: env['SSZ_STRUCTS'] = '1'
            out = subprocess.run(['taskset', '-c', '1', b, d, case, root, op], capture_output=True, text=True, env=env)
            if out.returncode: raise SystemExit(f'FAILED {n} {case} {op}: {out.stderr[-400:]}')
            raw.write(f'{n},{case},{op},{r},' + re.search(rf'^{op} \d+ (\d+) ns/op', out.stdout, re.M)[1] + '\n'); raw.flush()
