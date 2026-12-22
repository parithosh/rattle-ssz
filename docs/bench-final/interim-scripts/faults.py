import subprocess,json,os,re,pathlib
h=pathlib.Path.home()
def run(b,d,c,s,op):
    r=json.load(open(f'{d}/{c}-meta.json'))['htr']; e=dict(os.environ); e.pop('SSZ_STRUCTS',None)
    if s: e['SSZ_STRUCTS']='1'
    a=os.wait4; p=subprocess.Popen(['taskset','-c','1',str(b),str(d),c,r]+([op] if op else []),env=e,stdout=subprocess.PIPE,text=True); o=p.stdout.read(); _,_,u=os.wait4(p.pid,0)
    m=re.search(r'HashTreeRoot (\d+) (\d+) ns/op',o); return u.ru_minflt,(int(m[1]) if m else 0),u.ru_stime
for d,c in((h/'ssz-benchmark/res','state-mainnet'),(h/'heldout','electra-state-0'),(h/'heldout','electra-block-4'),(h/'heldout','gloas-state-0')):
  for n,b in(('f80370a',h/'bins/f80370a-avx512'),('aafe555',h/'bins/aafe555-avx512'),('bba4519',h/'bins/bba4519-avx512'),('libssz',h/'rc/target-noavx/release/libssz')):
    if n in('f80370a','aafe555') and c.startswith('gloas'): continue
    v,_,s0=run(b,d,c,1,None); t,k,s1=run(b,d,c,1,'HashTreeRoot'); print(f'{c:16}{n:9}{(t-v)/(2*k-1):9.1f} minor faults per root (N={k}), system time {1e6*(s1-s0)/(2*k-1):8.0f} us per root',flush=True)
