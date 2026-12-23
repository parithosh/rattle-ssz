#!/usr/bin/env python3
"""The proof wheel's data: every declaration the checker admits, and what each one uses.

    wheel.py RATTLE ETHLIB_TREE OUT.js [GRAPH.json]

Runs tools/check-spec.sh with a cache of its own, reads each checked module back with `antt print`, and takes from
the kernel's listing which declarations each one names. The contracts of src/ join by the names in their text. With
GRAPH.json (a graph this script wrote before) it skips the check.
"""
import collections, csv, json, os, re, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / 'tools'))
REF = re.compile(rb'"((?:Rattle|Refine|ml|std|native|Prim|RattleIeee|RattleIntegers)\.[^"]*)"')
HEAD = re.compile(rb'^(?:[a-z]+ )*"([^"]+)"')

def base(n):  # a declaration's parts (x.@unfolding, x.@call-3) count as the declaration
    i = n.find('.@')
    return n[:i] if i > 0 else n

def listing(job):
    antt, path = job
    refs, cur, mod = collections.defaultdict(set), None, None
    p = subprocess.Popen([antt, 'print', path], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    for l in p.stdout:
        if l.startswith(b'--@ module '): mod = l[11:].strip().decode()
        if l.startswith(b'--'): continue
        if l[:1] not in b' \t\n':
            m = HEAD.match(l)
            if m and not l.startswith(b'symbol'): cur = base(m[1].decode('utf8', 'replace')); refs[cur]
        if cur:
            for r in set(REF.findall(l)): refs[cur].add(base(r.decode('utf8', 'replace')))
    p.wait()
    return mod, {k: list(v) for k, v in refs.items()}

def graph(rattle, ethlib, out):
    antt = f'{rattle}/build/cargo/release/antt'
    with tempfile.TemporaryDirectory() as t:
        script = ROOT / 'tools/.wheel-check.sh'
        script.write_text((ROOT / 'tools/check-spec.sh').read_text().replace(' check --no-cache ', ' check '))
        try: subprocess.run(['bash', script, rattle, ethlib], check=True, stdout=subprocess.DEVNULL, env={**os.environ, 'ANTT_CACHE_DIR': t + '/cache', 'TMPDIR': t})
        finally: script.unlink()
        g, mods = {}, {}
        with ProcessPoolExecutor(10) as ex:
            for mod, r in ex.map(listing, [(antt, str(p)) for p in Path(t, 'cache').rglob('*.oantt')], chunksize=4):
                for k, v in r.items(): mods[k] = mod; g.setdefault(k, set()).update(v)
    names = sorted(g); ix = {n: i for i, n in enumerate(names)}
    edges = []
    for n in names:
        e = {ix.get(r, ix.get(r.rsplit('.', 1)[0], -1)) for r in g[n]}  # a constructor or a field stands for its type
        edges.append(sorted(e - {-1, ix[n]}))
    d = {'names': names, 'module': [mods[n] for n in names], 'edges': edges}
    if out: json.dump(d, open(out, 'w'))
    return d

# (layer, sector, module prefixes); the first match counts
MODEL, REFINE, ETHLIB, FOUND = range(1, 5)
SECTORS = [
    (MODEL, 'Beacon types', r'Rattle\.ssz\.specs\.(Forks|Structs(Deneb|Electra|Fulu|Gloas|Examples|Exotic|Capella|Phase0|Altair|Bellatrix)|ExprDeneb|ExamplesTypes)'),
    (MODEL, 'Cached states', r'Rattle\.ssz\.specs\.Cached'),
    (MODEL, 'Reading in place', r'Rattle\.ssz\.specs\.Borrowed'),
    (MODEL, 'SHA-256 kernels', r'Rattle\.ssz\.specs\.(Wide|Single|ZeroRoots|Hashing)'),
    (MODEL, 'Streams, JSON, views', r'Rattle\.ssz\.specs\.(Stream|Json|Views|Ext|Expr|Tags|Recursive|NamedCompat|Paths)'),
    (MODEL, 'SSZ model', r'Rattle\.ssz'),
    (REFINE, 'Encode and decode', r'Refine\.(Codec|Decode|DecodeCovered|Packed|Coverage|Embed|WellFormed|Domain|Defaults|Lib|Described|Shipped|Fits|Slices|Beacon|Messages)'),
    (REFINE, 'Roots and proofs', r'Refine\.(Merkle|Nodes|Sha256|Inherit|Statement|Bind)'),
    (REFINE, 'Paths, JSON, types', r'Refine\.'),
    (ETHLIB, 'EthLib: codec', r"ml\.EthLib\.Serialization\.(Ssz\.(Codec|Error|Typed)|Proofs\.Ssz\.(Codec|Typed))"),
    (ETHLIB, 'EthLib: types', r"ml\.EthLib\.Serialization\.(Ssz\.Type|Proofs\.Ssz\.Type)"),
    (ETHLIB, 'EthLib: Merkle', r'ml\.EthLib\.(Serialization|Cryptography)\.(.*Merkle)'),
    (ETHLIB, 'EthLib: containers', r'ml\.(EthLib\.Consensus|BeaconDescs)'),
    (ETHLIB, 'EthLib: the rest', r'ml\.EthLib'),
    (FOUND, 'Lean’s libraries', r'ml\.'),
    (FOUND, 'AnTT’s libraries', r'(std|native|Rattle|RattleIeee|RattleIntegers)\.'),
]
HEADLINES = {  # the theorems on the proofs page
    'Refine.Shipped.fulu_mainnet_state': 'Does what EthLib does on its own state', 'Refine.Shipped.fulu_mainnet_signed_block': 'And on its own block',
    'Rattle.ssz.specs.typed_round_trip': 'Decode undoes encode', 'Rattle.ssz.specs.typed_canonical': 'One encoding per value',
    'Refine.Decode.accepts_all': 'Accepts what EthLib accepts', 'Refine.Decode.refusals_all': 'Refuses what EthLib refuses',
    'Refine.Merkle.roots_all': 'Same root as EthLib', 'Refine.Statement.hash_tree_root_binding': 'A root commits to its value',
}

def contracts():
    import theorems
    out = []
    for f in sorted((ROOT / 'src').rglob('*.rt')):
        if 'test' in f.name or 'example' in f.name or 'toy' in f.name: continue
        for name, text in theorems.contracts(str(f.relative_to(ROOT)), f.read_text()): out.append((str(f.relative_to(ROOT)), name, text))
    return out

def main():
    rattle, ethlib, out = sys.argv[1:4]
    g = json.load(open(sys.argv[4])) if len(sys.argv) > 4 else graph(rattle, ethlib, os.environ.get('WHEEL_GRAPH'))
    N, M, E = g['names'], g['module'], g['edges']; ix = {n: i for i, n in enumerate(N)}
    # what the code, the model and the refinement reach
    roots = [i for i, m in enumerate(M) if m.startswith(('Refine', 'Rattle.ssz'))]
    seen = set(roots); q = collections.deque(roots)
    while q:
        for j in E[q.popleft()]:
            if j not in seen: seen.add(j); q.append(j)
    order = sorted(seen); new = {i: k for k, i in enumerate(order)}
    rx = [(a, b, re.compile(c)) for a, b, c in SECTORS]
    sec = [next(k for k, (_, _, r) in enumerate(rx) if r.match(M[i] + '.')) for i in order]
    edges = [[new[j] for j in E[i]] for i in order]
    # contracts: the model names in their text
    fns = []
    for f, name, text in contracts():
        uses = set()
        for w in set(re.findall(r"[A-Za-z_][\w'-]*(?:\.[A-Za-z_][\w'-]*)+", text)):
            for cand in ('Rattle.ssz.' + w, 'Rattle.ssz.specs.' + w):
                if cand in ix and ix[cand] in new: uses.add(new[ix[cand]])
        short = re.sub(r'^.*?: ', '', name)
        fns.append((f, short, sorted(uses)))
    # rings: the fewest steps from a contract, or from a theorem that nothing else uses
    used = {j for e in edges for j in e}
    starts = {j for _, _, u in fns for j in u} | {k for k in range(len(order)) if k not in used and sec[k] < 9}
    depth = {k: 1 for k in starts}; q = collections.deque(starts)
    while q:
        k = q.popleft()
        for j in edges[k]:
            if j not in depth: depth[j] = depth[k] + 1; q.append(j)
    cover = set()
    for r in csv.DictReader(open(ROOT / 'docs/ethlib-coverage.csv')):
        cover |= {x.split()[0] for x in re.split(r'[;,]\s*', r['our_theorems']) if x.strip()}
    gold = [k for k, i in enumerate(order) if N[i] not in HEADLINES and N[i].rsplit('.', 1)[-1] in cover and M[i].startswith(('Refine', 'Rattle.ssz'))]
    data = {'sectors': [[a, b] for a, b, _ in SECTORS], 'names': [N[i] for i in order], 'sec': sec, 'depth': [depth.get(k, 0) for k in range(len(order))],
            'edges': edges, 'fns': fns, 'gold': gold, 'head': {new[ix[n]]: t for n, t in HEADLINES.items() if n in ix}}
    Path(out).write_text('window.WHEEL=' + json.dumps(data, ensure_ascii=False, separators=(',', ':')) + ';')
    print(len(order), 'declarations,', sum(map(len, edges)), 'links,', len(fns), 'contracts,', len(gold), 'gold', len(data['head']), 'headlines')
    print(collections.Counter(data['depth']).most_common(40)); print(collections.Counter(SECTORS[s][1] for s in sec))
    print('contracts without a link', sum(not u for _, _, u in fns)); print('missing', [n for n in HEADLINES if n not in ix])

if __name__ == '__main__': main()
