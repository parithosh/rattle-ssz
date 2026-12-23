"""Ratios of the release's paired rounds, by summarize.py's rules: rel.py GROUP... (reads pairs-GROUP-6274fa8.csv and the 33277dc files)"""
import csv,collections,statistics as s,sys,os
S='/home/user/workspace/repo/docs/bench-final/second-machine/'
OPS=[('Unmarshal','decode'),('Marshal','encode'),('HashTreeRoot','root')]
def load(p):
    d=collections.defaultdict(dict)
    if os.path.exists(S+p):
        for r in csv.DictReader(open(S+p)): d[r['case'],r['op'],r['library'],r['variant']][int(r['round'])]=int(r['sample_ns'])
    return d
def ratio(d,v,c,o,lib='libssz'):
    a=d.get((c,o,'rattle-ssz',v)); R=[(s.median(x.values()),k[3]) for k,x in d.items() if k[:3]==(c,o,lib)]
    if not a or not R: return None
    b=d[c,o,lib,min(R)[1]]; x=[a[i]/b[i] for i in a if i in b]; q=s.quantiles(x,n=4)
    return s.median(x),q[0],q[2],sum(t<1 for t in x),len(x),'faster' if q[2]<1 else 'slower' if q[0]>1 else 'tie',s.median(a.values()),min(R)[1]
old={}
for g in ('deneb','heldout','gloas','silver'):
    d=load(f'pairs-{g}.csv')
    for c,o in dict.fromkeys(k[:2] for k in d):
        r=ratio(d,'33277dc',c,o) if o in dict(OPS) else None
        if r and (c,o) not in old: old[c,o]=r
n=collections.Counter()
for g in sys.argv[1:]:
    d=load(f'pairs-{g}-6274fa8.csv')
    for c in dict.fromkeys(k[0] for k in d):
        for o,name in OPS:
            r=ratio(d,'6274fa8',c,o); p=old.get((c,o)); n[r[5]]+=1
            print(f'{c:16}{name:7}{r[0]:.3f} ({r[1]:.3f} to {r[2]:.3f}) {r[3]}/{r[4]} {r[5]:7} {r[6]/1e3:9.2f} us {r[7]:7} | 33277dc {p[0]:.3f} {p[5]}'+('  <<<' if p[5]!=r[5] else ''))
            y=ratio(d,'6274fa8',c,o,'dynamic-ssz')
            if y: print(f'{"":23}dynamic-ssz {y[0]:.3f} {y[5]}')
print(dict(n))
