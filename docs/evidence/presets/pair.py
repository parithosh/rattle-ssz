#!/usr/bin/env python3
"""Paired rounds on one CPU: the build before presets, this build, and this build's methods that take a `Preset`, in rotating order.

    pair.py OUT.csv ROUNDS FIXTURES BASE_BINARY NEW_BINARY

The binaries are bench/deneb of the two commits (AVX-512 proved builds). FIXTURES holds CASE.ssz and CASE-meta.json. Each
process checks bytes and roots before and after it times, and a failure stops the run. OUT.csv has one row a sample; the
summary is each contestant's median time, and the median over rounds of its time divided by the base's of the same round.
"""
import csv, json, os, statistics, subprocess, sys

out, rounds, fixtures, base, new = sys.argv[1], int(sys.argv[2]), *sys.argv[3:6]
WHO = {'base': (base, {}), 'minimal: bool': (new, {}), '_with': (new, {'SSZ_WITH': '1'})}
CASES = os.environ.get('CASES', 'block-mainnet state-mainnet electra-block-0 electra-state-0 fulu-block-0 fulu-state-0 gloas-block-0 gloas-state-0').split()
OPS = ['Unmarshal', 'Marshal', 'HashTreeRoot']
times = {}
with open(out, 'w', newline='') as f:
    w = csv.writer(f)
    w.writerow(['methods', 'case', 'op', 'round', 'ns'])
    for r in range(rounds):
        for case in CASES:
            root = json.load(open(f'{fixtures}/{case}-meta.json'))['htr'].removeprefix('0x')
            for op in OPS:
                names = list(WHO)
                for name in names[r % 3:] + names[:r % 3]:
                    binary, env = WHO[name]
                    text = subprocess.run(['taskset', '-c', os.environ.get('CPU', '1'), binary, fixtures, case, root, op],
                                          env=os.environ | {'SSZ_STRUCTS': '1'} | env, capture_output=True, text=True, check=True).stdout
                    ns = int([l for l in text.splitlines() if l.startswith(op + ' ')][-1].split()[2])
                    times.setdefault((name, case, op), []).append(ns)
                    w.writerow([name, case, op, r, ns])
                    f.flush()
print('case,op,base_ns,bool_ns,with_ns,bool_over_base,with_over_base,with_over_bool')
for case in CASES:
    for op in OPS:
        b, m, p = (times[n, case, op] for n in WHO)
        ratio = lambda x, y: statistics.median(a / c for a, c in zip(x, y))
        print(f'{case},{op},{statistics.median(b):.0f},{statistics.median(m):.0f},{statistics.median(p):.0f},{ratio(m, b):.3f},{ratio(p, b):.3f},{ratio(p, m):.3f}')
