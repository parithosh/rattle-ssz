"""Score a bench run: 1000 x geometric mean over cases of max(ours / best competitor, FLOOR).

Usage: score.py COMPETITORS_CSV BENCH_TXT
COMPETITORS_CSV rows: case,library,mean_ns (bench/orb1.csv layout); `rattle` rows are ignored.
BENCH_TXT lines: `<fixture> <Op> <iterations> <ns> ns/op` (eval.sh output); the median sample counts.
Below FLOOR (20% ahead of the best competitor) a case earns nothing more, so effort goes where we trail.
"""
import csv
import math
import sys
from statistics import median

FLOOR = 0.8
comp, bench = sys.argv[1:3]
best = {}
for r in csv.DictReader(open(comp)):
    if r['library'] != 'rattle':
        ns = float(r['mean_ns'])
        if ns < best.get(r['case'], (math.inf, ''))[0]:
            best[r['case']] = (ns, r['library'])
ours = {}
for line in open(bench):
    parts = line.split()
    if len(parts) == 5 and parts[4] == 'ns/op':
        case = parts[0].title().replace('-', '') + '_' + parts[1]
        ours.setdefault(case, []).append(int(parts[3]))
logs, missing = [], []
print(f"{'case':28} {'ours ns':>14} {'best ns':>14} {'ratio':>7}  best library")
for case in sorted(best):
    if case.split('_')[1] not in ('HashTreeRoot', 'Marshal', 'Unmarshal'):
        continue
    if case not in ours:
        missing.append(case)
        continue
    t, (b, lib) = median(ours[case]), best[case]
    r = t / b
    logs.append(math.log(max(r, FLOOR)))
    print(f'{case:28} {t:14.0f} {b:14.0f} {r:7.3f}  {lib}')
if missing:
    print('missing cases:', ' '.join(missing))
    sys.exit(1)
print(f'NANOCLIMB_SCORE={1000 * math.exp(sum(logs) / len(logs)):.1f}')
