#!/usr/bin/env python3
"""Paired timing of Deneb bench binaries on one CPU, to compare them without load drift.

Usage: ab.py [--rounds N] [--cpu C] [--only SUBSTR] NAME=BINARY NAME=BINARY ...

Every binary takes `RES CASE ROOT OP` and prints `OP COUNT NS ns/op` (ours and the Rust
competitor harness both do). Each round runs every binary once per case and operation,
in rotating order, so machine load hits all of them alike. Reports, per case, each binary's
median ns and the median over rounds of the first binary's time divided by each other's.
"""
import argparse, json, os, statistics, subprocess, sys

p = argparse.ArgumentParser()
p.add_argument('--rounds', type=int, default=5)
p.add_argument('--cpu', default=os.environ.get('CLIMB_CPU', '1'))
p.add_argument('--res', default=os.path.expanduser('~/climb/res'))
p.add_argument('--only', default='')
p.add_argument('--cases', default='block-mainnet,block-minimal,state-mainnet,state-minimal')
p.add_argument('--ops', default='HashTreeRoot,Marshal,Unmarshal')
p.add_argument('bins', nargs='+')
a = p.parse_args()
bins = [(n, os.path.abspath(path)) for n, path in (b.split('=', 1) for b in a.bins)]
cases = a.cases.split(',')
ops = a.ops.split(',')
work = [(c, o) for c in cases for o in ops if a.only in f'{c} {o}']
roots = {c: json.load(open(f'{a.res}/{c}-meta.json'))['htr'] for c in cases}
t = {(c, o, n): [] for c, o in work for n, _ in bins}

def run(path, c, o):
    out = subprocess.run(['taskset', '-c', a.cpu, path, a.res, c, roots[c], o],
                         capture_output=True, text=True, check=True).stdout
    line = [l for l in out.splitlines() if l.startswith(o + ' ')][-1]
    return int(line.split()[2])

raw = open(os.environ['AB_RAW'], 'a') if os.environ.get('AB_RAW') else None
for r in range(a.rounds):
    for c, o in work:
        k = r % len(bins)
        for n, path in bins[k:] + bins[:k]:
            t[(c, o, n)].append(run(path, c, o))
            if raw: raw.write(f'{n},{c},{o},{r},{t[(c, o, n)][-1]}\n'); raw.flush()
    print(f'round {r + 1}/{a.rounds} done', file=sys.stderr)

first = bins[0][0]
head = f'{"case":28}' + ''.join(f'{n:>14}' for n, _ in bins) + ''.join(f'{first + "/" + n:>16}' for n, _ in bins[1:])
print(head)
for c, o in work:
    row = f'{c + " " + o:28}' + ''.join(f'{statistics.median(t[(c, o, n)]):14.0f}' for n, _ in bins)
    for n, _ in bins[1:]:
        ratios = [x / y for x, y in zip(t[(c, o, first)], t[(c, o, n)])]
        row += f'{statistics.median(ratios):16.3f}'
    print(row)
