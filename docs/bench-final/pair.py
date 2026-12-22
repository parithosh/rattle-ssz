#!/usr/bin/env python3
"""Paired rounds on CPU 1 in rotating order. Usage: pair.py OUT.csv VERSION ROUNDS JOBS CASE...

JOBS is a comma-separated list of contestant:op. VERSION names the rattle-ssz commit. Rows carry the kind of work.
A case that our structs cannot hold gets no structs row, never a packed one in its place.
"""
import csv, json, os, re, subprocess, sys
from kinds import classify
H = os.path.expanduser('~'); RES, HELD = os.environ.get('RES', H + '/ssz-benchmark/res'), os.environ.get('HELDOUT', H + '/heldout')
B, RC = os.environ.get('BINS', H + '/bins'), os.environ.get('RC', H + '/rc')
BIN = {'rattle-ssz': B + '/main-avx512', 'rattle-ssz-packed': B + '/main-avx512', 'dynamic-ssz': B + '/dynssz-gloas', 'silver': B + '/silver-bench',
       'libssz-native': RC + '/target-native/release/libssz', 'libssz-noavx': RC + '/target-noavx/release/libssz'}
# The operations that time each call alone need a libssz built from rust-after-root.patch (rust-build.sh).
AFTER = {'libssz-native-codec': B + '/libssz-after-native', 'libssz-noavx': B + '/libssz-after-noavx'}

def call(n, d, case, root, op=None):
    env = {k: v for k, v in os.environ.items() if k != 'SSZ_STRUCTS'}
    if n == 'rattle-ssz' and op: env['SSZ_STRUCTS'] = '1'
    path = AFTER.get(n, BIN.get(n)) if op and op.endswith(('NoRoot', 'AfterRoot')) else BIN[n]
    out = subprocess.run(['taskset', '-c', '1', path, d, case, root] + ([op] if op else []), capture_output=True, text=True, env=env)
    if out.returncode: raise SystemExit(f'FAILED {n} {case} {op}: {out.stderr[-400:]}')
    return out.stdout

def main():
    path, version, rounds, jobs = sys.argv[1], sys.argv[2], int(sys.argv[3]), [j.split(':') for j in sys.argv[4].split(',')]
    new = not os.path.exists(path)
    with open(path, 'a', newline='') as f:
        w = csv.writer(f, lineterminator='\n')
        if new: w.writerow(['library', 'variant', 'case', 'op', 'round', 'sample_ns', 'kind', 'how'])
        for case in sys.argv[5:]:
            d = RES if os.path.exists(f'{RES}/{case}.ssz') else HELD
            root = json.load(open(f'{d}/{case}-meta.json'))['htr']
            here = jobs
            if any(n == 'rattle-ssz' for n, _ in jobs) and 'structs validated' not in call('rattle-ssz', d, case, root):
                here = [j for j in jobs if j[0] != 'rattle-ssz']; print(f'{case}: no structs, cells left empty', file=sys.stderr)
            for r in range(rounds):
                k = r % len(here)
                for n, op in here[k:] + here[:k]:
                    ns = re.search(r'^\w+ \d+ (\d+) ns/op', call(n, d, case, root, op), re.M)[1]
                    lib, var = ('libssz', n[7:]) if n.startswith('libssz') else (n, version if n.startswith('rattle') else '-')
                    w.writerow([lib, var, case, op, r, ns, *classify(lib, case, op)]); f.flush()

if __name__ == '__main__':
    main()
