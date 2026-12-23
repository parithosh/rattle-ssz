#!/usr/bin/env python3
"""summary.py TIMINGS.csv SUMMARY.csv: medians and quartiles, and the ratio of our time to each of his, round by round."""
import csv, statistics as st, sys
from collections import defaultdict
rows = list(csv.DictReader(open(sys.argv[1])))
t, kinds = defaultdict(dict), {}
for r in rows:
    k = (r['case'], r['op'], r['library'], r['variant'])
    assert int(r['round']) not in t[k], f'{k} has round {r["round"]} twice'
    t[k][int(r['round'])] = int(r['sample_ns']); kinds[k] = r['kind']
q = lambda xs: st.quantiles(xs, n=4, method='inclusive')
with open(sys.argv[2], 'w', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['case', 'op', 'library', 'variant', 'kind', 'rounds', 'median_ns', 'q1_ns', 'q3_ns', 'against', 'against_kind', 'ratio_median', 'ratio_q1', 'ratio_q3', 'rounds_faster'])
    for k in t:
        a, b, c = q(list(t[k].values()))
        base = [*k, kinds[k], len(t[k]), round(b), round(a), round(c)]
        his = [h for h in t if h[:2] == k[:2] and h[2] == 'dynamic-ssz'] if k[2] == 'rattle-ssz' else []
        if not his: w.writerow(base + [''] * 6)
        for h in his:  # a ratio within each round, so that a slow minute of the machine hits both
            ratio = [t[k][r] / t[h][r] for r in t[k]]
            x, y, z = q(ratio)
            w.writerow(base + [h[3], kinds[h], f'{y:.3f}', f'{x:.3f}', f'{z:.3f}', f'{sum(v < 1 for v in ratio)}/{len(ratio)}'])
