# rounds.py OUT.csv ROUNDS CPU [CASES]: the four unproved prototypes, in rotating order. Paths are those of the orb that ran it.
import subprocess,json,os,sys,csv
H=os.path.expanduser('~'); R=int(sys.argv[2]); cpu=sys.argv[3]; V=['base','decode','encode','both']
B=dict(zip(V,[f'{H}/deneb-p{x}' for x in ['base','dec','enc','both']])); held=f'{H}/workspace/repo/.amp/in/orb-backup/heldout'
cases=['block-mainnet','fulu-block-live']+[f'electra-block-{i}' for i in range(5)]+[f'fulu-block-{i}' for i in (0,2,4)]+[f'gloas-block-{i}' for i in range(5)]+['state-mainnet','electra-state-0','gloas-state-0']
import re
if len(sys.argv)>4: cases=[c for c in cases if re.fullmatch(sys.argv[4],c)]
f=open(sys.argv[1],'w'); w=csv.writer(f); w.writerow(['case','op','variant','round','ns'])
for r in range(R):
    for c in cases:
        d=held if os.path.exists(f'{held}/{c}.ssz') else f'{H}/climb/res'
        root=json.load(open(f'{d}/{c}-meta.json'))['htr']
        for op in ['Unmarshal','Marshal']:
            k=(r+cases.index(c))%4
            for v in V[k:]+V[:k]:
                o=subprocess.run(['taskset','-c',cpu,B[v],d,c,root,op],env=os.environ|{'SSZ_STRUCTS':'1'},capture_output=True,text=True,check=True).stdout
                w.writerow([c,{'Unmarshal':'decode','Marshal':'encode'}[op],v,r,[l for l in o.splitlines() if l.startswith(op+' ')][-1].split()[2]]); f.flush()
