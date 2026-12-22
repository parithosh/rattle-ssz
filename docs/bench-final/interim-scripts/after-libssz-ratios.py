#!/usr/bin/env python3
"""Paired ratios from after-libssz*.raw, run in second-machine/. Below 1: rattle-ssz is faster. Medians of 40 calls per process."""
import re
from statistics import median, quantiles
def load(p):
    t = {}
    for l in open(p):
        n, s, c, r, out = l.rstrip('\n').split('|', 4)
        m = re.match(r'(\w{3}) min (\d+) med (\d+) mean \d+ faults (\d+)', out)
        if m: t[c, m[1], n, int(r)] = (int(m[3]), int(m[2]), int(m[4]))
    return t
def show(name, a, b):
    r = [x / y for x, y in zip(a, b)]; q = quantiles(r, n=4, method='inclusive')
    print(f'{name} {median(r):.3f} ({q[0]:.3f}-{q[2]:.3f}) {sum(x < 1 for x in r):2}/{len(r)}  medians {median(a)/1e3:9.1f} {median(b)/1e3:9.1f} us', end='')
def series(t, c, m, n, i=0): return [t[k][i] for k in sorted(t) if k[:3] == (c, m, n)]
t = load('after-libssz.raw'); O = '0ebda3d-structs'
OPS = {'sd': 'decode', 'se': 'encode'}; WHEN = {'a': 'no root', 'r': 'root before each'}
print('rattle-ssz structs 0ebda3d / libssz: ratio (quartiles) rounds won, medians ours theirs, best ratio, minor faults per call')
for c in ('state-mainnet', 'gloas-state-big'):
    for o in OPS:
        for w in WHEN:
            for L in ('libssz-native', 'libssz-noavx'):
                a, b = series(t, c, o + w, O), series(t, c, o + w, L); assert len(a) == len(b) == 12, (c, o, w, L)
                show(f'{c:16}{OPS[o]} {WHEN[w]:17}{L:14}', a, b)
                x, y = min(series(t, c, o + w, O, 1)), min(series(t, c, o + w, L, 1))
                print(f'  best {x/y:.3f}  faults {median(series(t, c, o + w, O, 2)):.0f} {median(series(t, c, o + w, L, 2)):.0f}')
print('\neach library against itself: root before each / no root')
for c in ('state-mainnet', 'gloas-state-big'):
    for o in OPS:
        for n in (O, 'libssz-native', 'libssz-noavx'): show(f'{c:16}{OPS[o]} {n:16}', series(t, c, o + 'r', n), series(t, c, o + 'a', n)); print()
print('\nroot itself: rattle-ssz structs / libssz-noavx')
R = {}
for l in open('after-libssz-roots.raw'):
    n, c, op, r, ns = l.strip().split(','); R[c, n, int(r)] = int(ns)
for c in ('state-mainnet', 'gloas-state-big'):
    a, b = ([R[k] for k in sorted(R) if k[:2] == (c, n)] for n in (O, 'libssz-noavx')); assert len(a) == len(b) == 12; show(f'{c:16}', a, b); print()
print('\ncheck: native build with only the hashing crate built without AVX / plain native build, no root')
u = load('after-libssz-builds.raw')
for m in ('sda', 'sea'): show(f'state-mainnet {m}  ', series(u, 'state-mainnet', m, 'mixed'), series(u, 'state-mainnet', m, 'plain-native')); print()
