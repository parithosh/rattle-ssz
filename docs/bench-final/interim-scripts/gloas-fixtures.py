import pathlib,re,json,hashlib
H=pathlib.Path.home(); out=H/'heldout'
def unsnap(b):
    i=n=s=0
    while True:
        c=b[i]; i+=1; n|=(c&127)<<s; s+=7
        if c<128: break
    o=bytearray()
    while i<len(b):
        t=b[i]; i+=1; k=t&3
        if k==0:
            l=t>>2
            if l>=60: w=l-59; l=int.from_bytes(b[i:i+w],'little'); i+=w
            l+=1; o+=b[i:i+l]; i+=l; continue
        if k==1: l=((t>>2)&7)+4; d=((t>>5)<<8)|b[i]; i+=1
        else: w=2 if k==2 else 4; l=(t>>2)+1; d=int.from_bytes(b[i:i+w],'little'); i+=w
        assert 0<d<=len(o)
        for _ in range(l): o.append(o[-d])
    assert len(o)==n; return bytes(o)
want={l.split()[0]:l.split()[1:] for l in open('.amp/in/orb-backup/gloas-inputs.txt')}
for kind,t in(('block','BeaconBlock'),('state','BeaconState')):
    for n in range(5):
        d=next((H/'gloasfix').rglob(f'gloas/ssz_static/{t}/ssz_random/case_{n}'))
        data=unsnap((d/'serialized.ssz_snappy').read_bytes()); root=re.search(r'0x([0-9a-f]{64})',(d/'roots.yaml').read_text())[1]
        name=f'gloas-{kind}-{n}'; w=want[name+'.ssz']
        assert [str(len(data)),hashlib.sha256(data).hexdigest(),root]==w,name
        (out/(name+'.ssz')).write_bytes(data); (out/(name+'-meta.json')).write_text(json.dumps({'htr':root}))
(out/'gloas-state-big-meta.json').write_text(json.dumps({'htr':want['gloas-state-big.ssz'][2]}))
print('10 fixtures match bytes, sha256 and official root')
