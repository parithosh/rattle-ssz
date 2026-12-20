"""Combine the official Go+rattle comparison.csv with rust.csv into one per-case standings table."""
import csv, sys
from collections import defaultdict
from statistics import mean
comp, rust = sys.argv[1:3]
rows = defaultdict(dict)
for r in csv.DictReader(open(comp)):
    rows[r['case']][r['library']] = float(r['mean_ns'])
samples = defaultdict(list)
for line in open(rust):
    p = line.strip().split(',')
    if len(p) == 4:
        case = p[1].title().replace('-', '') + '_' + p[2]
        samples[(case, p[0])].append(int(p[3]))
for (case, lib), v in samples.items():
    if len(v) == 10:
        rows[case][lib] = mean(v)
def fmt(ns):
    return f'{ns/1e6:.2f} ms' if ns >= 1e6 else f'{ns/1e3:.1f} µs'
out = []
for case in sorted(rows):
    if case.split('_')[1] not in ('HashTreeRoot', 'Marshal', 'Unmarshal'):
        continue
    libs = sorted(rows[case].items(), key=lambda x: x[1])
    ours = rows[case].get('rattle')
    rank = [l for l, _ in libs].index('rattle') + 1 if ours else None
    best = next((x for x in libs if x[0] != 'rattle'), None)
    out.append((case, ours, rank, len(libs), best))
    print(f"{case}|{fmt(ours) if ours else '-'}|{rank}/{len(libs)}|{best[0]} {fmt(best[1])}|{ours/best[1]:.2f}")
