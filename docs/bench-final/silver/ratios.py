#!/usr/bin/env python3
"""Per-round ratios of the Silver comparison. Usage: ratios.py RAW [ours-version]   (ours: packed/structs or a commit)"""
import collections, statistics as s, sys
d = collections.OrderedDict()
for l in open(sys.argv[1]):
    n, c, o, r, t = l.strip().split(','); d.setdefault((c, int(r)), {})[n, o] = float(t)
v = sys.argv[2] if len(sys.argv) > 2 else None
P, S = (v, v + '-structs') if v else ('packed', 'structs')
D, E, R, L = 'Unmarshal', 'Marshal', 'HashTreeRoot', 'libssz-noavx'
def get(t, x):  # x: list of (contestant, op) to add; 'libssz' decode/encode is the better build of the case
    return sum(t[k] for k in x)
def unit(x): return f'{x/1e6:.2f} ms' if x >= 1e6 else f'{x/1e3:.1f} us' if x >= 1e3 else f'{x:.0f} ns'
for c in dict.fromkeys(c for c, _ in d):
    rs = [t for (k, _), t in d.items() if k == c]; have = rs[0]
    lib = lambda o: min((n for n in ('libssz-native', L) if (n, o) in have), key=lambda n: s.median(t[n, o] for t in rs), default=L)
    block = '-block-' in c
    rows = [('accept/decode', 'Accept', D), ('block root', 'Root', R), ('encode', 'Encode', E)] if block else \
           [('encode', 'Encode', E), ('keys known: load+root / decode+root', 'LoadRoot', D + R), ('bare: load+root / decode+root', 'LoadBlsRoot', D + R)]
    if block: rows.insert(1, ('accept+root / decode+root', 'AcceptRoot', D + R))
    print('##', c)
    for label, so, oo in rows:
        if ('silver', so) not in have: continue
        ops = [D, R] if oo == D + R else [oo]
        for n in (S, P, 'libssz'):
            ks = [((lib(o) if o != R else L) if n == 'libssz' else n, o) for o in ops]
            if any(k not in have for k in ks): continue
            x = [get(t, ks) / t['silver', so] for t in rs]; q = s.quantiles(x, n=4)
            print(f'{label:38}{n:18}/ silver {s.median(x):7.3f} ({q[0]:.3f}-{q[2]:.3f}) {sum(y < 1 for y in x):2}/{len(x)}  {unit(s.median(get(t, ks) for t in rs)):>10} vs {unit(s.median(t["silver", so] for t in rs))}')
    for o in ('Load', 'CachedRoot', 'Change1Root', 'Change1', 'ChangeSlotRoot', 'ChangeSlot'):
        if ('silver', o) in have:
            x = [t['silver', o] for t in rs]; q = s.quantiles(x, n=4); y = [t['silver', o] / t[S, R] for t in rs]
            print(f'silver alone {o:16}{unit(s.median(x)):>10} ({unit(q[0])} to {unit(q[2])}), our full structs root / it {1/s.median(y):.1f}')
