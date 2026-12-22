"""Per-round ratios of the paired runs: ours / the better libssz build (by median), and ours / dynamic-ssz.
Usage: python3 paired.py second-machine/gloas.raw second-machine/close.raw"""
import collections, statistics as s, sys
for f in sys.argv[1:]:
    d = collections.defaultdict(dict)
    for l in open(f):
        n, c, o, r, t = l.strip().split(',')
        assert n not in d[c, o, r], (f, n, c, o, r)
        d[c, o, r][n] = float(t)
    keys = list(dict.fromkeys((c, o) for c, o, _ in d))
    print('##', f)
    for c, o in keys:
        rs = [t for (a, b, _), t in d.items() if (a, b) == (c, o)]
        med = {n: s.median(t[n] for t in rs) for n in rs[0]}
        rivals = [min((n for n in med if n.startswith('libssz')), key=med.get)] + [n for n in med if n == 'dynamic-ssz']
        for p in ('ours', 'ours-structs'):
            if p not in med: continue
            for v in rivals:
                x = [t[p] / t[v] for t in rs]; q = s.quantiles(x, n=4); w = sum(y < 1 for y in x)
                k = 'WIN' if q[2] < 1 else 'LOSS' if q[0] > 1 else 'tie'
                print(f'{c:16}{o:13}{"structs" if "-" in p else "packed":8}{v:14}{s.median(x):6.3f} {q[0]:.3f}-{q[2]:.3f} {w:2}/{len(x)} {k:5}{med[p]:11.0f}{med[v]:11.0f}')
