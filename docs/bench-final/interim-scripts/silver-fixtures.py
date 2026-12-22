import pathlib,re,json,hashlib,struct,importlib.util,sys
H=pathlib.Path.home(); out=H/'heldout'
src=open(pathlib.Path(__file__).parent/'gloas-fixtures.py').read(); ns={}; exec(src[src.index('def unsnap'):src.index('want=')],ns); unsnap=ns['unsnap']
def put(name,data,root,how):
    (out/(name+'.ssz')).write_bytes(data); (out/(name+'-meta.json')).write_text(json.dumps({'htr':root})); print(name,len(data),hashlib.sha256(data).hexdigest(),root,how)
b=(out/'live.signed.ssz').read_bytes(); assert struct.unpack('<I',b[:4])[0]==100
put('fulu-block-live',b[100:],'a17c8d4c5f6850aa91dfe5a6ed1fdfccb6dc62ca646f38111296d265749f6845','root from the beacon API, slot 15925248')
T=next((H/'silverfix').rglob('mainnet/fulu')).parent
for n in range(5):
    d=T/f'fulu/ssz_static/BeaconBlock/ssz_random/case_{n}'; data=unsnap((d/'serialized.ssz_snappy').read_bytes()); root=re.search(r'0x([0-9a-f]{64})',(d/'roots.yaml').read_text())[1]
    old=(out/f'fulu-block-{n}.ssz').read_bytes(); print('fulu-block',n,'same as the fixture used so far' if old==data and json.load(open(out/f'fulu-block-{n}-meta.json'))['htr']==root else 'DIFFERENT')
for fork in('fulu','gloas'):
    base=T/f'{fork}/sanity/blocks/pyspec_tests'
    best=[]
    for d in base.iterdir():
        bl=sorted(d.glob('blocks_*.ssz_snappy'),key=lambda p:int(re.search(r'_(\d+)\.',p.name)[1]))
        if (d/'post.ssz_snappy').exists() and bl:
            sb=unsnap(bl[-1].read_bytes()); best.append((len(sb),d.name,len(bl),sb))
    best.sort(key=lambda x:-x[0])
    for l,n,k,_ in best[:4]: print(fork,n,'blocks',k,'last block bytes',l)
    l,n,k,sb=next(b for b in best if b[1]=='full_random_operations_2'); post=unsnap((base/n/'post.ssz_snappy').read_bytes())
    put(f'{fork}-state-sanity',post,sb[100+48:100+80].hex(),f'post state of {n}; root = state_root of its last block')
