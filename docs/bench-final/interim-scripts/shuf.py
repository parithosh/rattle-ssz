#!/usr/bin/env python3
"""Processes in random order on CPU 1. Usage: shuf.py OUT.csv ROUNDS SEED JOB... -- CASE:OP...
JOB is NAME=PATH[+s][+wSECONDS]: +s runs our structs, +w runs the operation that long before the timed loop starts.
Rows: job,case,op,round,position,previous job,ns."""
import json, os, random, re, subprocess, sys
H = os.path.expanduser('~'); RES, HELD = H + '/ssz-benchmark/res', H + '/heldout'
out, rounds, seed = open(sys.argv[1], 'a'), int(sys.argv[2]), int(sys.argv[3])
i = sys.argv.index('--'); jobs = [j.split('=', 1) for j in sys.argv[4:i]]; rnd = random.Random(seed)
if not out.tell(): out.write('job,case,op,round,position,previous,sample_ns\n')
prev = '-'
for case, op in (c.split(':') for c in sys.argv[i + 1:]):
    d = RES if os.path.exists(f'{RES}/{case}.ssz') else HELD
    root = json.load(open(f'{d}/{case}-meta.json'))['htr']
    for r in range(rounds):
        order = jobs[:]; rnd.shuffle(order)
        for pos, (n, spec) in enumerate(order):
            path, *flags = spec.split('+')
            env = {k: v for k, v in os.environ.items() if k not in ('SSZ_STRUCTS', 'WARM')}
            for f in flags:
                if f == 's': env['SSZ_STRUCTS'] = '1'
                else: env['WARM'] = f[1:]
            p = subprocess.run(['taskset', '-c', '1', path, d, case, root, op], capture_output=True, text=True, env=env)
            if p.returncode: raise SystemExit(f'FAILED {n} {case} {op}: {p.stderr[-400:]}')
            out.write(f'{n},{case},{op},{r},{pos},{prev},' + re.search(rf'^{op} \d+ (\d+) ns/op', p.stdout, re.M)[1] + '\n'); out.flush(); prev = n
