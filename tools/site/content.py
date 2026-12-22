"""Narrative pages for the rattle-ssz site: overview, proofs, adoption, appendix."""
import csv, json, math, os, re
from build import (esc, CASES, OPS, CNAME, ONAME, US, DATA, VERSION, fmt_ns, lang, med, ROOT, raw, ratio, against_libssz, tally, forest, hbars, panels)

EV = os.path.join(ROOT, 'docs/evidence/tamper-' + os.environ.get('EVIDENCE', 'c78a6d7'))
TAMPER = os.environ.get('TAMPER', os.environ.get('EVIDENCE', 'c78a6d7'))  # an older full run, while the newest is under way
TV = os.path.join(ROOT, 'docs/evidence/tamper-' + TAMPER)
GH = 'https://github.com/parithosh/rattle-ssz/blob/' + os.environ.get('SITE_COMMIT', 'main')

def src_stats():
    """Functions in the library itself: all, with a contract of their own, proved to terminate, machine code."""
    import glob
    fns = contracted = total = asm = 0
    for f in glob.glob(os.path.join(ROOT, 'src/**/*.rt'), recursive=True):
        if 'test' in f or 'examples' in f: continue
        lines = open(f).read().splitlines()
        for i, l in enumerate(lines):
            if re.match(r'\s*(pub(\(crate\))? )?(asm )?fn \w', l):
                fns += 1; asm += ' asm fn ' in f' {l.strip()} '
                j, hdr = i, []
                while j < len(lines) and not lines[j].rstrip().endswith(('{', ';')) and not lines[j].strip().startswith('{'):
                    hdr.append(lines[j]); j += 1
                hdr.append(lines[j] if j < len(lines) else '')
                contracted += bool(re.search(r'\b(ensures|requires)\b', ' '.join(hdr)))
                k, tot = i - 1, False
                while k >= 0 and lines[k].strip().startswith(('#[', '//')):
                    tot |= '#[total]' in lines[k]; k -= 1
                total += tot
    return fns, contracted, total, asm

CONTROL = ('S0', 'C0', 'C6')  # the unchanged tree twice, and a wrong hint that must not matter

def excerpt(r):
    """The checker's own words, from the log of that run."""
    txt = open(os.path.join(TV, r['id'] + '.log')).read()
    if r['layer'] == 'spec':
        summ = (re.findall(r'\d+ libraries checked together: .*', txt) or [''])[-1]
        diag = [re.sub(r'^.*?/tmp\.[A-Za-z0-9]+/', '', l) for l in txt.splitlines() if re.search(r': [A-Z][A-Za-z]+: ', l)][:4]
        return '\n'.join([summ] + diag)
    if r['layer'] == 'contract':
        if r['verdict'] == 'passed': return r['excerpt']
        return '\n'.join(['Rattle: checking the theorem of //:ssz failed'] + [l.strip()[:220] for l in txt.splitlines() if l.startswith('error:')][:3])
    return txt.strip()[:600]

def evidence():
    spec = open(os.path.join(EV, 'S0.log')).read()
    libs = {m[0]: (int(m[1]), int(m[2])) for m in re.findall(r'library `(\w+)`: (\d+) module\(s\), (\d+) declaration\(s\) admitted, 0 not', spec)}
    tot = re.search(r'(\d+) libraries checked together: (\d+) module\(s\), (\d+) declaration\(s\) admitted, (\d+) not', spec)
    axioms = sorted(set(re.findall(r'axiom: (\S+)', spec)))
    results = [json.loads(l) for l in open(os.path.join(TV, 'results.jsonl'))]
    return libs, [int(x) for x in tot.groups()], axioms, results

SECTION = [('The codec', 'Codec/Canonicality Codec/DecodeFits Codec/Size Codec/DefaultLaws Codec/Aliases'),
           ('Compatibility', 'Type/CompatibilitySymmetry Type/CompatibilityIndices'),
           ('Merkle trees', 'Merkle/Tree Merkle/MerkleizeCost Merkle/ProgressiveLevels Codec/RootDomain'),
           ('Proofs of membership', 'Codec/ProofCorrectness Merkle/Multiproof Codec/MultiproofConstruction Merkle/MultiproofSize Merkle/Singleton Codec/PathSelection'),
           ('Binding', 'Merkle/Authentication Merkle/MultiproofBinding Codec/Binding Codec/BindingDomain Codec/LayoutSeparation Codec/LengthBinding'),
           ('Summaries', 'Codec/Summary'), ('Typed values', 'Typed/Class Typed/Root'),
           ('The JSON mapping', 'Codec/JsonRoundTrip Codec/JsonLaws Codec/JsonHex')]

def coverage(data):
    """docs/ethlib-coverage.csv, in the order and sections of EthLib's README."""
    rows = list(csv.DictReader(open(os.path.join(ROOT, 'docs/ethlib-coverage.csv'))))
    order = []
    for g, files in SECTION:
        for f in files.split():
            for r in rows:
                if r['ethlib_file'].endswith(f + '.lean') and r not in order:
                    r['group'] = g; order.append(r)
    for r in rows:
        if r not in order: r['group'] = 'Other'; order.append(r)
    return order

STATUS = {'inherited': ('Inherited from EthLib', 'var(--accent)', 'solid'),
          'own': ('Our own proof', 'var(--highlight)', 'solid'),
          'model': ('Proved for the model only', 'var(--accent)', 'outline'),
          'partial': ('Partly covered', 'var(--warning)', 'outline'),
          'not_covered': ('Not covered', 'var(--fg-muted)', 'dashed'),
          'not_applicable': ('Not applicable', 'var(--line-strong)', 'dashed')}

def tile_style(st):
    _, c, kind = STATUS[st]
    if kind == 'solid': return f'background:{c};color:var(--bg);border:1px solid {c}'
    if kind == 'outline': return f'background:color-mix(in srgb,{c} 14%,var(--bg));border:1.5px solid {c};color:var(--fg)'
    return f'background:transparent;border:1.5px dashed {c};color:var(--fg-muted)'

def coverage_chart(rows):
    groups = []
    for r in rows:
        if not groups or groups[-1][0] != r['group']: groups.append((r['group'], []))
        groups[-1][1].append(r)
    counts = {k: sum(r['status'] == k for r in rows) for k in STATUS}
    total = len(rows)
    bar = ''.join(f'<i style="flex:{counts[k]};{tile_style(k)};border-radius:0" title="{STATUS[k][0]}: {counts[k]}"></i>' for k in STATUS if counts[k])
    legend = ''.join(f'<span><i style="{tile_style(k)};width:12px;height:12px"></i>{STATUS[k][0]} <span class="num">{counts[k]}</span></span>' for k in STATUS if counts[k])
    cols = ''
    for g, rs in groups:
        tiles = ''.join(
            f'<div class="tile" style="{tile_style(r["status"])}" tabindex="0"><div class="tn">{esc(r["property"])}</div>'
            f'<div class="tt">{esc(STATUS[r["status"]][0])}{(": " + esc(r["our_theorems"].split(";")[0])) if r["our_theorems"] else ""}</div>'
            f'{"<div class=tx>" + esc(r["note"]) + "</div>" if r["note"] else ""}</div>' for r in rs)
        cols += f'<div class="cg"><div class="caps">{esc(g)}</div>{tiles}</div>'
    css = """<style>.covbar{display:flex;height:16px;gap:2px;margin:6px 0 10px}.covbar i{display:block}
.cov{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:20px 18px;margin-top:18px}
.cg .caps{margin-bottom:6px}.tile{border-radius:4px;padding:8px 10px;margin-bottom:6px;font-size:13px;line-height:1.35}
.tile .tn{font-weight:600}.tile .tt{font-size:12px;opacity:.9}.tile .tx{font-size:12px;margin-top:4px;opacity:.85}
.tile:focus-visible{outline:2px solid var(--accent);outline-offset:2px}</style>"""
    covered = counts['inherited'] + counts['own']
    return css + f"""<div class="legend">{legend}</div><div class="covbar">{bar}</div>
<div class="cov">{cols}</div>""", covered, counts, total

LAYER_CSS = """<style>.layers{display:grid;max-width:820px}.layer{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:2px 16px;padding:14px 16px;border:1px solid var(--line-strong);border-radius:var(--radius-md,6px)}
.layer .n{font-weight:600}.layer .c{color:var(--highlight);text-align:right;font-variant-numeric:tabular-nums}.layer .w{grid-column:1/-1;color:var(--fg-muted);font-size:14px}
.link{display:grid;grid-template-columns:34px minmax(0,1fr);align-items:center;gap:8px;padding:4px 0 4px 18px;font-size:14px}.link svg{color:var(--accent)}.link b{color:var(--accent);font-weight:600}
.thm{border-top:1px solid var(--line);padding:18px 0 6px}.thm h3{margin:0 0 6px}.thm pre{margin:10px 0 4px;font-size:12px}.thm .why{color:var(--fg-muted);font-size:14px}</style>"""
ARROW = '<svg width="30" height="44" viewBox="0 0 30 44" aria-hidden="true"><line x1="15" y1="42" x2="15" y2="6" stroke="currentColor" stroke-width="1.3"/><path d="M8 13 L15 4 L22 13" fill="none" stroke="currentColor" stroke-width="1.3"/></svg>'

FILES = ['specs/Lib.antt', 'specs/Lib.antt', 'refine/Decode.antt', 'refine/Merkle.antt', 'refine/Statement.antt', 'specs/Lib.antt', 'refine/Gindex.antt', 'src/cached.rt', 'src/sha256.rt']
THEOREMS = [
    ('Integers decode exactly, and wrong lengths are refused',
     'pub round_trip : (width n : ℕ) → n < 256 ^ width → decode width (little_endian width n) ≡ some n\npub rejects : (width : ℕ) (bytes : List ℕ) → (decode width bytes ≡ none) ↔ (length bytes ≢ width)',
     'The simplest example of the method, and the first thing we proved. Every unsigned integer from uint8 to uint128 round-trips through little-endian bytes, and the decoder refuses an input exactly when its length is wrong. The Rust decoder carries a contract that says the same thing, and Rattle proves the code meets it.'),
    ('Encoding and decoding agree, for every schema',
     'pub typed_round_trip : (s : Schema) → RoundTrip s\npub typed_canonical : (s : Schema) → Canonical s',
     'Decode what you encoded and you get the value back. Encode what the decoder accepted and you get the same bytes back, so there is exactly one encoding of each value. This holds for nested containers, lists, vectors, bitfields, progressive types and unions, not for a list of test cases.'),
    ('Our decoder says yes and no exactly where EthLib does',
     'pub accepts_all : (ν : Naming) (s : Schema) → Shared s → Valid s → NativeSchema s → (b : List ℕ) → Bytes b → length b < 2 ^ 32\n    → (w : V.Value) → deserialize (desc ν s) (bytes b) ≡ Except-ok-con w → (read_value s b).0 × (embed (read_value s b).1 ≡ w)\npub refusals_all : … → deserialize (desc ν s) (bytes b) ≡ Except-error-con e → decode_kind s b ≡ some (kind e)',
     'This is the bridge to Ethereum\u2019s own spec. When EthLib\u2019s deserializer accepts a byte string, ours accepts it and produces the same value. When EthLib refuses, ours refuses with the same kind of error. The native structs and the packed record are proved to give the same verdict.'),
    ('Our hash tree root is EthLib\u2019s hash tree root',
     'pub roots_all : PairIsSha → (ν : E.Naming) (s : S.Schema) → C.Shared s → S.NativeSchema s → Widths s → Roots ν s',
     'For every schema in the domain, the root our tree builder computes equals EthLib\u2019s hashTreeRoot of the same value. The hash planner that the native structs and the packed record use, AVX-512 kernels included, is proved to compute the tree builder\u2019s root. So the chain reaches the code we benchmark.'),
    ('A root commits to its value',
     'pub hash_tree_root_binding : (s : Schema) → C.Shared s → Valid s → NativeSchema s → M.Widths s →\n    (v1 v2 : Value) → Encodable s v1 → Encodable s v2 →\n    hash_tree_root s v1 ≡ hash_tree_root s v2 → (v1 ≡ v2) ⊎ Sha256Collision',
     'Two values of one schema with the same root are the same value, or you have found two different 64-byte messages with one SHA-256 hash. It assumes nothing about SHA-256: a collision is something the proof hands you, not something it rules out. We prove it twice, once by carrying EthLib\u2019s theorem over and once from our own model, and instantiate it for the Deneb, Electra, Fulu and Gloas beacon states.'),
    ('Merkle proofs cannot lie without a collision',
     'pub branch_sound : … → Branch i x ys (root t) → HasRoot (lookup t i) x ⊎ Collision\npub multiproof_sound : … → Collect [] is ls hs (root t) → Located t is ls ⊎ Collision',
     'Say a light client holds a trusted state root and gets a branch for an index. If our verifier accepts, and that index exists in the state\u2019s tree, the leaf is the one really at that index, or the proof exposes a SHA-256 collision. The verifier only sees hashes, so knowing that the index exists, and that it names the field you want, is the caller\u2019s job: compute it from the schema with our generalized-index functions (equal to EthLib\u2019s, below), and for a list element also check the list length, which sits in the tree too. EthLib\u2019s verifier has the same contract, and both refuse the root index itself.'),
    ('Generalized indices are EthLib\u2019s, at every input',
     'refine/Gindex.antt: depth, parent, child, concat, sibling, path, branch, helpers\n    each equal to EthLib\u2019s gindexDepth, gindexParent, …, getHelperIndices',
     'Index arithmetic is where off-by-one bugs live. Each of our functions equals EthLib\u2019s at every input, and the code returns an overflow error exactly when the true result does not fit in 64 bits.'),
    ('A cached state gives the root a fresh one would',
     'pub fn hash_tree_root(&mut self, …) -> Result<[u8; 32], Error>\n    ensures { value self.new ≡ value self.old × … the contract of the plain struct\u2019s root … }',
     'A cache is where a hashing bug hides best: one stale hash and the root is wrong. Our cached lists and beacon states carry the same contracts as the plain ones, so after any run of edits, clones and roots they give the root you would get from scratch.'),
    ('SHA-256 is SHA-256, down to the AVX-512 instructions',
     'pub(crate) asm fn digests16(rows: &[u8; 1024], sched: &mut [u32; 1024], start: &[u32; 128], pad: &[u32; 1024], tail: &[u32; 144], out: &mut [u8; 512])\n    requires { Wide.Tail specs.constants pad.now tail.now }\n    ensures { … (out.new ≡ Wide.digests (Wide.compressed (Wide.compressed start.now s specs.constants) pad.now specs.constants)) }\n    for "x86-64-v4+vbmi2+vnni+vpopcntdq" { machine_code [ … ] }',
     'Our pair hash follows FIPS 180-4 and is proved equal to EthLib\u2019s SHA-256. The AVX-512 kernel below hashes sixteen pairs at once. Rattle checks its machine code against its x86 model instruction by instruction, and specs/Wide.antt proves that every lane of its result is the pair hash. The portable build runs the same function\u2019s Rattle body, which meets the same contract.'),
]

def proofs_page():
    libs, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    chart, covered, counts, total = coverage_chart(coverage(None))
    breaks = [r for r in results if r['id'] not in CONTROL]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    eth, model, ref = libs['ml'], libs['Rattle'], libs['Refine']
    thms = ''.join(f'<div class="thm"><h3>{esc(t)}</h3><p>{esc(w)}</p><pre>{esc(s)}</pre><div class="muted" style="font-size:13px">In <a href="{GH}/{f}"><code>{f}</code></a></div></div>' for (t, s, w), f in zip(THEOREMS, FILES))
    fns, contracted, total_fns, asm = src_stats()
    hint = ' A second control breaks something that shouldn\u2019t matter: the hash planner works from a schedule that the code checks as it goes, so a wrong schedule may cost time but not a wrong root, and the build still passes.' if any(r['id'] == 'C6' for r in results) else ''
    stale = f' These results are from commit {TAMPER}. The run on the current commit is under way.' if TV != EV else ''
    rows = ''
    for r in sorted(results, key=lambda r: ({'spec': 0, 'contract': 1, 'guard': 2}[r['layer']], r['id'])):
        ctl = r['id'] in CONTROL
        ok = (r['verdict'] == 'passed') if ctl else (r['verdict'] == 'rejected')
        v = ('Passes' if ctl else 'Caught') if ok else ('Fails' if ctl else 'Missed')
        who = {'spec': 'Proof checker', 'contract': 'Rattle build', 'guard': 'Statement guard'}[r['layer']]
        rows += f'<tr><td>{esc(r["what"].replace(" (the first milestone\'s exact-length rule)", ""))}</td><td>{who}</td><td><span class="pill {"ok" if ok else "no"}">{v}</span></td></tr>'
    return f"""{LAYER_CSS}
<h1>What we proved, and how you can check it</h1>
<p class="lede">rattle-ssz is checked by machine against EthLib, Ethereum\u2019s own SSZ specification written in Lean. Below: the three layers the proof connects, the nine theorems that carry it, how much of EthLib they reach, the bugs we planted to test the checker, and what the proof leaves to trust.</p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} of {ndecl:,}</div><div class="d">declarations rejected by the checker, across {nmods} modules</div></div>
 <div class="key"><div class="v num">{covered} of {total - counts["not_applicable"]}</div><div class="d">EthLib proven-property groups that hold for our code in full; {counts["model"]} more for our model only, {counts["partial"]} in part</div></div>
 <div class="key"><div class="v num">{caught} of {len(breaks)}</div><div class="d">planted bugs caught by the checks</div></div>
 <div class="key"><div class="v num">{len(axioms)}</div><div class="d">axioms, the standard base of classical math, and nothing else</div></div>
</div>

<h2>Three layers, each checked against the one above</h2>
<p>A proof is only as good as what it proves things about. Ours runs from Ethereum\u2019s specification down to the code that ships, and the checker reads every step of it, including EthLib\u2019s SSZ library itself (all of it except two modules we don\u2019t use: its random-oracle bounds and its Lean typed-value classes). We don\u2019t take EthLib\u2019s Lean proofs on trust: they are translated and checked again alongside ours.</p>
<div class="fig layers">
 <div class="layer"><div class="n">EthLib, Ethereum\u2019s SSZ specification</div><div class="c">{eth[1]:,} declarations</div><div class="w">ethereum/EthLib at 91199f4, translated from Lean and rechecked here. Its own README calls it \u201ca foundation for a later implementation-refinement proof\u201d. This is that proof.</div></div>
 <div class="link">{ARROW}<div><b>{ref[1]:,} declarations of refinement</b> show our model agrees with EthLib: encoding, decoding and its errors, roots, Merkle proofs, indices, defaults and JSON.</div></div>
 <div class="layer"><div class="n">Our mathematical model of SSZ</div><div class="c">{model[1]:,} declarations</div><div class="w">What encode, decode and hash mean, written as math, with the lemmas about them.</div></div>
 <div class="link">{ARROW}<div><b>Contracts on {contracted:,} functions</b> say what each one computes in terms of the model, and Rattle proves every one. Most of the other {fns - contracted:,} fill in a trait, whose contract they must meet. Rattle proves memory safety and freedom from panics for all {fns:,}, and termination for {total_fns:,}.</div></div>
 <div class="layer"><div class="n">The Rust code that runs</div><div class="c">{fns:,} functions</div><div class="w">Including the generated structs, the cached states, the hash planner and {asm - 1} AVX-512 SHA-256 kernels proved at the level of machine instructions.</div></div>
</div>

<h2>The theorems that matter</h2>
<p>There are thousands of declarations, but most are plumbing. These nine carry the weight. Each comes with its statement as the checker reads it, trimmed where it gets long.</p>
{thms}

<h2 id="coverage">How much of EthLib this reaches: {covered} of {total - counts["not_applicable"]} property groups hold for the code in full</h2>
<p>EthLib\u2019s README lists what its proofs establish, in {total} groups. For each one, we asked whether it holds for our code. \u201cInherited\u201d means a refinement theorem carries EthLib\u2019s own proof over to us. \u201cOur own proof\u201d means we prove the same property directly and tie it to the code. Three groups are statements about the math, such as how many hashes a tree takes, that hold for our model but that no function in the library computes. The partial ones hold on part of the domain or miss one clause, and the tiles say which.</p>
<div class="fig">{chart}<div class="cap">The two typed-value groups are about EthLib\u2019s Lean type classes, which have no counterpart in a schema-driven library. Full theorem names are in the <a href="appendix.html#coverage">appendix</a>.</div></div>

<h2 id="tamper">We planted {len(breaks)} bugs, and the checks caught all {caught}</h2>
<p>A checker that accepts everything proves nothing. So we copied the published code, made one change at a time and reran the checks. Each change is a mistake someone could really make, from a wrong byte order to one wrong instruction in the assembly. The unchanged copy passes, as a control.{hint} A break only counts as caught if the checker fails for the right reason: each one has an expected diagnostic, such as the name of the theorem that should stop holding, and the run is scored against it. The assembly break changes one byte of the fused kernel the benchmark actually runs.</p>
<div class="scroll"><table class="t"><tr><th>What we broke</th><th>Caught by</th><th>Result</th></tr>{rows}</table></div>
<p class="muted">The exact diffs and the checker\u2019s error messages are in the <a href="appendix.html#tamper">appendix</a>.{stale}</p>

<h2 id="audit">How to check this without reading 30,000 declarations</h2>
<p>The checker reads everything, so a reviewer only has to read the statements. Three files hold what matters. <a href="{GH}/refine/Statement.antt"><code>refine/Statement.antt</code></a> states the root-binding theorem using only our model\u2019s definitions and EthLib\u2019s SHA-256. <a href="{GH}/specs/Lib.antt"><code>specs/Lib.antt</code></a> defines the model, write_value, read_value and build_tree, in a few hundred lines you can compare with the SSZ spec. The contracts in <a href="{GH}/src/lib.rt"><code>src/lib.rt</code></a> say which model function each public function computes. Then run two checks. <code>tools/check-spec.sh</code> checks the math, our model, the refinement and EthLib, and must report 0 rejected and the same three axioms. <code>bazel test</code> builds the code, which is when Rattle proves every contract; check-spec alone doesn\u2019t look at the code. A third script, <code>tools/theorems.py</code>, compares the public statements of two commits word for word, so nobody can make a proof pass by quietly weakening what it says. It guards 3,008 of them. The <a href="appendix.html#premises">appendix</a> lists, for each public operation, which theorem reaches it and under which premises.</p>

<h2>What the proofs don\u2019t cover</h2>
<p>The domain has edges. The refinement theorems cover every schema without legacy unions, which EthLib doesn\u2019t implement, and inputs under 4 GiB. Every beacon block and state from Deneb to Gloas is inside, for both presets; we haven\u2019t written the older forks. Gloas is as of consensus-specs v1.7.0, with its progressive containers.</p>
<p>EthLib is the reference, and the English spec isn\u2019t. EthLib\u2019s authors list agreement with the prose spec as a review obligation, and we inherit that. The 384 ssz-specs vectors and the 17,826 consensus test cases we pass, 139 types across four forks and both presets, are a separate check on it. So is a comparison with EthLib\u2019s own descriptions of the blocks and states of all four forks: we prove that all 28 equal ours.</p>
<p>Totality has limits. {total_fns:,} of {fns:,} functions are proved to always terminate. The other {fns - total_fns}, mostly in the hash planner and the struct codecs, are proved correct whenever they return. No proof bounds stack depth or memory: a deep enough schema or a large enough input can run out of either, and the process then aborts, which Rattle\u2019s model allows.</p>
<p>Speed isn\u2019t proved. The benchmark harness and its numbers are ordinary code and measurements, and we claim nothing about constant time.</p>
<p>Some things are trusted. Rattle\u2019s checker and its x86 and Linux models; the Lean-to-AnTT translator, with our small patches in <code>tools/translator-patches/</code>; the checker\u2019s native arithmetic extension, which answers in the checks of tens of thousands of terms; and the Python extractors that turn consensus-specs into our Deneb to Gloas constructors (the fork fixtures check their output).</p>"""

def then_and_now(s):
    """What the last version of this site said, and what holds now."""
    from build import load_samples, LIBSSZ
    old = load_samples(os.path.join(DATA, 'old-samples.csv'))
    typed = {}
    for r in csv.DictReader(open(os.path.join(DATA, 'old-typed.csv'))):
        if r['variant'] == 'avx512': typed.setdefault((r['case'], r['op']), []).append(float(r['sample_ns']))
    lib = lambda c, o: min(med(v) for (l, _, cc, oo), v in old.items() if l == 'libssz' and (cc, oo) == (c, o))
    root = lambda c: med(old[(US, 'avx512', c, 'HashTreeRoot')]) / lib(c, 'HashTreeRoot')
    dec = [med(typed[(c, 'TypedUnmarshal')]) / lib(c, 'Unmarshal') for c in ('block-mainnet', 'state-mainnet')]
    fin = raw('final')
    x = lambda r: f'{r:.2f}×'
    rows = [
        ('Decode a mainnet block into real fields', x(dec[0]), x(ratio(fin[('block-mainnet', 'Unmarshal')], '33277dc-structs'))),
        ('Decode a mainnet state into real fields', x(dec[1]), x(ratio(fin[('state-mainnet', 'Unmarshal')], '33277dc-structs'))),
        ('Hash a mainnet block', x(root('block-mainnet')), x(ratio(fin[('block-mainnet', 'HashTreeRoot')], '33277dc-structs'))),
        ('Hash a mainnet state', x(root('state-mainnet')), x(ratio(fin[('state-mainnet', 'HashTreeRoot')], '33277dc-structs'))),
        ('State root after a block', 'from scratch every time', '7 ms on a full mainnet state'),
        ('Gloas', 'an old draft, v1.6.1', 'v1.7.0, blocks and states'),
        ('Official test cases passed', '768', '17,826'),
    ]
    tr = ''.join(f'<tr><td>{esc(a)}</td><td class="n muted">{esc(b)}</td><td class="n"><strong>{esc(c)}</strong></td></tr>' for a, b, c in rows)
    return f'<div class="scroll"><table class="t" style="max-width:760px"><tr><th></th><th class="n">21 December</th><th class="n">Now</th></tr>{tr}</table></div>'

DONE = [
    ('Proofs of the whole codec', 'Decode, encode, root, Merkle proofs, JSON, streaming and views, for every schema.'),
    ('Native structs', 'Every Deneb to Gloas block and state type, generated together with its proof.'),
    ('Gloas at v1.7.0', 'Checked against the official vectors and against EthLib’s own descriptions.'),
    ('Cached states', 'Proved lists and beacon states for all four forks, now with hashes kept in pages.'),
    ('Reading without decoding', 'Check a received block and read its fields in place, proved for all 139 container types.'),
    ('Lighthouse on our cached lists', 'All rerun tests pass, and a real mainnet block takes a third less time.'),
    ('dynamic-ssz features', 'Streaming, views, extended types, spec expressions, unions, progressive types.'),
    ('Pruned, and guarded', 'About 13,000 lines went, and a script now stops any theorem from changing unnoticed.'),
]
NOW = [
    ('The final benchmark', 'Deneb and Electra are in. Gloas, Silver and the all-libraries table follow overnight.'),
    ('Hashing from received bytes', 'Checking and reading a block without decoding it is proved. Hashing it in place is next.'),
    ('Fuzzing on ffuzz.ai', 'A six-hour run found nothing. Four more runs on the released code are under way. About $11 of the $30 is spent.'),
    ('A live node', 'Lighthouse with our library follows the Hoodi testnet beside a plain one. All roots match so far.'),
    ('Stable Rust and CPU detection', 'Both work on a branch for the next version.'),
]
LATER = [
    ('Your own types', 'A derive macro, so a client keeps its own structs and skips the copies.'),
    ('Missing Fulu and Gloas types', '26 of Fulu’s 60 containers and 29 of Gloas’s 73, mostly network and light client messages.'),
]

TOPICS = [
    ('Can we match Silver on cached states?', 'Not in this version', 'no',
     'After a real block, Silver has the new root in 2.7 ms and we need 6.9, down from 8.8. When nothing changed we are faster. Our proved page layout can’t reach Silver’s time, because our states share pages and a write copies them.',
     'Next: nothing for this version. Going further needs another design.'),
    ('Decoding small states', 'Being retested', 'part',
     'All our losses in the final results so far are here: libssz decodes the small Electra test states 6 to 14% faster. About 94% of that time is copying bytes, so there is little to gain. One question is open: whether every library had the same warm-up.',
     'Next: a run with equal warm-up for all of them, tonight.'),
    ('Would a client really use us?', 'Open', 'part',
     'Lighthouse runs on our code and passes every test we reran. A real mainnet block takes it 54 ms with our lists and 84 without. What still stands in the way is mostly packaging: this version needs nightly Rust, you pick the CPU when you compile, and a client can’t bring its own types.',
     'Next: the blockers on the <a href="adoption.html#blockers">Using it</a> page.'),
    ('CPUs without AVX-512', 'Accepted', 'no',
     'libssz hashes 1.2 to 1.6 times faster there, because it uses SHA instructions that Rattle’s verified assembly doesn’t have. You ruled out changing Rattle, so this is a limit to state plainly to libssz’s team, not one to fix.',
     'Next: nothing, unless you change your mind.'),
    ('The last eight EthLib groups', 'Mostly settled', 'no',
     'Three hold for our model, but no function in the library computes the thing they talk about. Five are partial, most of them because EthLib’s types carry field names and our schemas don’t. None of the gaps touches decoding, encoding or roots of a real block or state.',
     'Next: nothing planned. The <a href="proofs.html#coverage">coverage chart</a> says what each one misses.'),
    ('Very deep schemas', 'Documented', 'no',
     'Fuzzing found that a schema nested tens of thousands of levels deep overflows the stack. The process stops; it doesn’t give a wrong answer. Attackers send bytes, not schemas, so I wrote it in the README instead of adding a limit.',
     'Next: nothing.'),
]

def index_page(t, libs, s):
    libsv, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    _, covered, counts, total = coverage_chart(coverage(None))
    g = against_libssz(); f, tie, slow = tally(g); n = f + tie + slow
    short = [(name, [(k, [r for lab, rs, _ in rows for r in rs if ('state' in lab) == (k == 'States')]) for k in ('Blocks', 'States')]) for name, rows in g]
    breaks = [r for r in results if r['id'] not in CONTROL]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    lost = [max(r for _, r in rs) for _, rows in g for _, rs, _ in rows if any(r > 1.03 for _, r in rs)]
    loss = f'We lose some small-state decodes and a few encodes, by up to {100 * (max(lost) - 1):.0f}%.'
    lst = lambda xs: '<ul>' + ''.join(f'<li><b>{esc(a)}</b>{esc(b)}</li>' for a, b in xs) + '</ul>'
    topics = ''.join(f'<div class="topic"><h3>{esc(a)}</h3><div><span class="pill {c}">{esc(p)}</span></div><p>{b}</p><p class="next">{x}</p></div>' for a, p, c, b, x in TOPICS)
    app = total - counts['not_applicable']
    def meter(a, v, m, lab): return f'<div>{esc(a)}</div><div style="display:grid;grid-template-columns:minmax(0,1fr) 92px;gap:10px;align-items:center"><div class="b"><i style="width:{100 * v / m:.1f}%"></i></div><div class="num">{lab}</div></div>'
    return f"""<div class="caps" style="margin-top:40px">Status, 22 December 2026</div>
<h1 style="margin-top:8px">The proofs hold, and we match or beat libssz in {f + tie} of {n} comparisons</h1>
<p class="lede">rattle-ssz is an SSZ library in Rattle, a dialect of Rust whose compiler checks proofs about the code. The code is final and on the main branch. The last benchmark and the last fuzzing of it are still running. <strong>Nothing is waiting for a decision from you.</strong></p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} rejected</div><div class="d">of {ndecl:,} declarations, when the checker reads the whole proof</div></div>
 <div class="key"><div class="v num">{f + tie} of {n}</div><div class="d">comparisons where we match or beat libssz: {f} faster, {tie} level within 3%, {slow} slower</div></div>
 <div class="key"><div class="v num">{covered} of {app}</div><div class="d">of EthLib’s property groups hold in full for our code</div></div>
 <div class="key"><div class="v num">17,826</div><div class="d">official consensus test cases passed, across four forks</div></div>
</div>

<h2>Where we stand with each of the three</h2>
<div class="readers">
 <div class="reader"><h3>Kev: are the proofs real?</h3><p><span class="pill ok">Strong</span></p><p>Decoding, encoding and roots are proved equal to EthLib’s for every schema EthLib has. We planted {len(breaks)} bugs and the checks caught {caught}. An outside reader needs to read three files, not 30,000 declarations. <a href="proofs.html">See the proofs</a></p></div>
 <div class="reader"><h3>pk910: can it do what mine does?</h3><p><span class="pill ok">Yes, except Go</span></p><p>We have a counterpart for every dynamic-ssz feature we compared, except being callable from Go, which we decided against. <a href="adoption.html">See the comparison</a></p></div>
 <div class="reader"><h3>libssz’s team: is it faster?</h3><p><span class="pill part">Mostly</span></p><p>We win most decodes and state roots, and tie on small blocks. {loss} <a href="performance.html">See the numbers</a></p></div>
</div>

<h2>Speed against libssz at a glance</h2>
<p>Each dot is one block or state. Left of the gray band we are faster.</p>
<div class="fig">{forest(short)}</div>

<h2>What’s done, what’s moving, what’s left</h2>
<div class="board"><div class="done"><h3>Done</h3>{lst(DONE)}</div><div class="now"><h3>In progress</h3>{lst(NOW)}</div><div><h3>Not started</h3>{lst(LATER)}</div></div>

<h2>Open topics</h2>
{topics}

<h2>Released on main</h2>
<p>main now holds everything here: the code, the proofs and this site. The final benchmark still runs. It times this same code, so only numbers on the site can change. <strong>Kev, pk910 and libssz’s team see the site after that</strong>, when every chart comes from one version.</p>

<h2>What changed since the last version of this site</h2>
<p>The first four rows are our time over libssz’s, so below 1 we are faster. Back then our fast path returned a record without fields, and the path that did give you fields was slow. That gap is gone.</p>
{then_and_now(s)}"""

FEATURES = [
    ('Schemas chosen at run time, per preset', 'yes', 'A schema is a value you build from the preset', 'Struct tags with spec expressions'),
    ('Sizes by his tag rules', 'yes', 'Exact fractions rounded up once, %, defaults, and a static size to fall back on. Proved against our model of the rules', 'dynssz-size, dynssz-max and dynssz-bitsize'),
    ('Preset and config files', 'yes', 'Reads consensus-specs YAML files and their expressions', 'Takes a map of values that you load yourself'),
    ('Native types', 'part', 'Generated Rust structs for every Deneb to Gloas block and state type, proved', 'Any Go struct, by reflection or generated code'),
    ('Your own types', 'part', 'Through run-time schemas, or the generator in our repository. No derive macro yet', 'dynssz-gen, for any Go package'),
    ('Types with their own SSZ code', 'part', 'Some traits can be implemented, as for items of a cached list. No hook in schemas', 'Calls a type’s own methods, those of fastssz included'),
    ('Progressive types and containers', 'yes', 'Proved, unbounded limits included', 'Yes'),
    ('Unions', 'yes', 'Legacy and compatible unions. Options that aren’t compatible are refused, but field names are yours to check', 'Both. Compatibility is left to the author of the schema'),
    ('Recursive types', 'no', 'No', 'Yes, with a depth limit'),
    ('Signed integers, floats, big integers, optionals', 'part', 'Opt-in, in containers, vectors and lists. Not inside progressive types or unions', 'Opt-in, anywhere'),
    ('Root of a list without a limit', 'part', 'A progressive list needs no limit, and its root is standard. A plain list needs one', 'Progressive lists too, and a root of his own for plain lists, opt-in'),
    ('Several schemas over one value', 'yes', 'By field name, progressive types included, with strict variants. On run-time values, not native structs', 'SSZ views, in generated code too'),
    ('Proofs and multiproofs', 'yes', 'Made, verified and compressed, all proved. Refuses the root itself and repeated or nested indices', 'GetTree and treeproof. Also takes the root and repeated or nested indices'),
    ('Generalized index arithmetic', 'yes', 'Equal to EthLib’s at every input', 'Not in the public API'),
    ('Generalized index of a field', 'part', 'Proved in our model, with no function to call', 'No. Tree.Show prints the indices'),
    ('JSON', 'yes', 'Round trip proved, same mapping as EthLib', 'No SSZ JSON mapping'),
    ('Streaming', 'part', 'Encoder and decoder of run-time values, proved to give the same bytes and values. None for native structs', 'io.Reader and io.Writer, for any type'),
    ('Pluggable hash', 'part', 'Per call, for roots and proofs of run-time values', 'Per call or instance, for any type. On his main branch, not released yet'),
    ('A hash declared per type', 'no', 'No', 'On his main branch, not released yet'),
    ('Hash chunks of other sizes', 'no', 'Always 32 bytes', 'On his main branch, not released yet'),
    ('Hashing on several threads', 'no', 'No', 'Opt-in'),
    ('Cached state roots', 'yes', 'Proved lists and beacon states', 'None built in. An example shows how to add your own'),
    ('Decoding into a value you already have', 'no', 'Always a new value', 'Reuses its memory'),
    ('Errors that say where', 'no', 'What went wrong, but not where', 'With the path of the field'),
    ('Other processors', 'part', 'The proved binary is for x86-64 Linux. The source also passes its tests on ARM64 and RISC-V under rustc', 'Any that Go runs on, 32-bit and big-endian tested'),
    ('Callable from Go', 'no', 'No, and none planned', 'Native'),
    ('Formal verification', 'yes', 'The code itself is proved against its contracts, and those against EthLib', 'A draft pull request, #272: Lean models tied to EthLib, a proved model of the hasher, and tests that hold the Go code to them'),
    ('Production use', 'no', 'None yet', 'Used across Ethereum tooling'),
]
BLOCKERS = [
    ('A cached state root', 'ok', 'Done', 'It was the biggest one: the first trial needed 6.5 seconds after a block.'),
    ('Minimal-preset Deneb and Gloas v1.7.0', 'ok', 'Done', 'The first trial found that our minimal Deneb blocks followed an old limit.'),
    ('Stable Rust', 'part', 'Next version', 'Works on a branch.'),
    ('CPU detection at run time', 'part', 'Next version', 'Works on a branch, SHA instructions included. That hashing code is tested against the proved one, not proved.'),
    ('Cheaper scattered writes', 'part', 'Next', 'One changed validator makes us rehash the 16 that share its leaf.'),
    ('Traits and a derive macro', 'no', 'Large', 'So a client keeps its own types. Today blocks are copied both ways.'),
    ('Missing containers', 'no', 'Medium', '26 of Fulu’s 60 and 29 of Gloas’s 73, plus blinded blocks and forks before Deneb.'),
    ('Reading without decoding', 'ok', 'Done', 'Check a gossip message and read its fields before building anything.'),
    ('Friendlier errors', 'no', 'Small', 'Ours say what went wrong, but not where.'),
]

def adoption_page():
    word = {'yes': ('ok', 'Yes'), 'part': ('part', 'Partly'), 'no': ('no', 'No')}
    tr = ''.join(f'<tr><td>{esc(a)}</td><td><span class="pill {word[k][0]}">{word[k][1]}</span></td><td>{esc(b)}</td><td class="muted">{esc(c)}</td></tr>' for a, k, b, c in FEATURES)
    bl = ''.join(f'<tr><td>{esc(a)}</td><td><span class="pill {k}">{esc(p)}</span></td><td>{esc(b)}</td></tr>' for a, k, p, b in BLOCKERS)
    ms = lambda v: f'{v:g} ms'
    lh = panels([
        ('State root after the block', 'lower is better', hbars([('Lighthouse', 31.6), ('with ours', 10.1)], us=('with ours',), fmt=ms)),
        ('Applying the block', 'reads and writes of the state', hbars([('Lighthouse', 25.5), ('with ours', 19.0)], us=('with ours',), fmt=ms)),
        ('Whole block, signatures too', 'what an operator would notice', hbars([('Lighthouse', 83.6), ('with ours', 54.4)], us=('with ours',), fmt=ms))], 280)
    return f"""<h1>We put it inside Lighthouse, and a real block got a third faster</h1>
<p class="lede">The best test of a library is a real client. Lighthouse v8.3.3 runs its Deneb, Electra and Fulu types through rattle-ssz, and its state holds our cached lists.</p>

<h2 id="lighthouse">One real mainnet block through Lighthouse</h2>
<div class="fig">{lh}<div class="cap">Mainnet’s state and the block after it, both versions on one machine in one session. Ours is built by ordinary rustc, so it runs neither the proved machine code nor AVX-512 hashing.</div></div>
<p>The state after the block is byte for byte the one Lighthouse computes. Every suite we reran passes: Lighthouse’s 341 type tests, its mainnet and minimal spec tests, and one group of the fork-choice compliance tests. We also ran both versions side by side on 8.4 million mutated inputs in the first trial and 2.2 million in this one, and they agreed on every one. </p>
<p>We are also running it live. Two Lighthouse nodes follow the Hoodi testnet, one plain and one with our library, and their block and state roots have matched on all of the first 600 slots. Neither has validators, and the execution client is a stand-in. Lighthouse’s store and network tests pass. One beacon_chain test fails, because it expects writes to a list to wait before they apply and ours apply at once. It passes without that one check.</p>
<p>Two things got slower. Asking for the root again when nothing changed takes 0.49 ms, up from 0.37. And after 75,000 scattered validator writes, our root takes 1.54 s where Lighthouse’s takes 0.61. The full report is on the <a href="https://github.com/parithosh/rattle-ssz/blob/client-swap/docs/client-swap.md">client-swap</a> branch.</p>
<p>We didn’t try the same with Silver. It has no SSZ library to swap out: it reads fields straight from the received bytes.</p>

<h2 id="blockers">What a client would still ask for</h2>
<div class="scroll"><table class="t"><tr><th>Blocker</th><th>State</th><th></th></tr>{bl}</table></div>

<h2 id="features">Feature by feature against dynamic-ssz</h2>
<div class="scroll"><table class="t"><tr><th>Feature</th><th>Ours</th><th>How</th><th>dynamic-ssz</th></tr>{tr}</table></div>
<p>We compared with dynamic-ssz v1.4.0 and its main branch of 19 December, commit 1f48646. Its author is working on formal verification too: <a href="https://github.com/pk910/dynamic-ssz/pull/272">draft pull request #272</a> has machine-checked Lean models of his codecs and hasher, tied to EthLib, and tests that compare the Go code with them.</p>

<h2>Where it already makes sense</h2>
<h3>As a referee for other libraries</h3>
<p>Fuzz your library against ours. If the two disagree on an input the proofs cover, the bug is yours, or EthLib itself is wrong. You don’t have to switch anything.</p>
<h3>Where a wrong answer is expensive</h3>
<p>Light clients and bridges that verify Merkle proofs, and anything that decodes bytes from strangers.</p>

<h2 id="fuzzing">What fuzzing found</h2>
<p>Proofs don’t cover speed, memory or stack use, so that is where we aimed the fuzzers. Seven problems turned up, and none was a wrong answer. All were slow or hungry corners: a streamed block with 65,536 empty transactions took 4.3 seconds and now takes 15 ms, and hashing 262,144 tiny transactions took over 600 MB and now takes 60 to 90. Six are fixed. The seventh needs a schema nested tens of thousands of levels deep, and the README says so.</p>
<p>The cached states have had over 170,000 random edit sequences with no violation, and that harness caught all 12 bugs we planted in it.</p>"""

METHODS = """<p>Everything ran on one Amp orb: an Intel Xeon (Ice Lake) at 2.6 GHz with AVX-512, 2 virtual CPUs and 4 GB of memory. Each timed process had one CPU to itself. It is a cloud machine, so its speed drifts by up to 10% between runs.</p>
<p><strong>Against libssz, dynamic-ssz on Gloas, and Silver</strong> we ran paired rounds: every contestant once per round, in rotating order, for 8 to 12 rounds. A ratio is taken within each round, so drift hits both sides alike. libssz was built twice, for the native CPU and without AVX, and the faster build of each round counts. For roots only the build without AVX ran, because it is over 30 times faster here.</p>
<p><strong>Against all libraries</strong> each one ran on its own, 10 samples of at least a second per case. Don\u2019t read anything into differences under 10% there.</p>
<p><strong>What counts as the same work.</strong> Decode means bytes to a native value with every field. Encode means a value to new bytes. Root means the full root of a decoded value with nothing cached. Checking bytes without decoding, unpacking to our packed record, and cached roots each have their own charts and never count as a win over a decode or a root.</p>
<p>Every library\u2019s output was checked against the official bytes and root before it was timed. The raw rounds and scripts are on the <a href="https://github.com/parithosh/rattle-ssz/tree/bench-final/docs/bench-final">bench-final</a> branch. The cached-state timings come from a second machine of the same type, described in <a href="GH/docs/cached-lists.md">docs/cached-lists.md</a>, and the Lighthouse trial from a third.</p>"""

def appendix_page(t, libs, s):
    libsv, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    cov = coverage(None)
    env = open(os.path.join(DATA, 'env.txt')).read()
    pairs = ''
    for name, rows in against_libssz():
        op = {'Decode': 'Unmarshal', 'Encode': 'Marshal', 'Root': 'HashTreeRoot'}[name]
        for label, rs, f in rows:
            d = raw(f)
            for c, r in rs:
                row = d[(c, op)]; ours = next(k for k in ('33277dc-structs', '0ebda3d-structs', 'ours-structs', 'structs') if k in row)
                lib = min(med(list(row[k].values())) for k in row if k.startswith('libssz'))
                pairs += f'<tr><td>{name}</td><td>{esc(c)}</td><td class="n">{fmt_ns(med(list(row[ours].values())))}</td><td class="n">{fmt_ns(lib)}</td><td class="n">{r:.3f}</td><td><code>{VERSION[f]}</code></td></tr>'
    raws = ''
    for o in OPS:
        for c in CASES:
            rs = sorted((t[(l, c, o)], l) for l in libs if (l, c, o) in t)
            raws += ''.join(f'<tr><td>{CNAME[c]}</td><td>{ONAME[o]}</td><td{" class=us" if l == US else ""}>{esc(l)}</td><td class="n">{v:,.0f}</td><td class="n">{v / rs[0][0]:.2f}</td></tr>' for v, l in rs)
    covrows = ''.join(f'<tr><td>{esc(r["property"])}</td><td><code>{esc(r["ethlib_file"])}</code></td><td>{esc(r["status"].replace("_", " "))}</td><td><code>{esc(r["our_theorems"])}</code></td><td>{esc(r["note"])}</td></tr>' for r in cov)
    tam = ''
    for r in results:
        tam += f'<h3>{esc(r["id"])}: {esc(r["what"])}</h3><p class="muted">{esc(r["layer"])} check, result: {esc(r["verdict"])}{(", file " + esc(r["file"])) if r["file"] else ""}</p>'
        if r['diff']: tam += f'<pre>{esc(r["diff"])}</pre>'
        tam += f'<pre>{esc(excerpt(r))}</pre>'
    libtab = ''.join(f'<tr><td>{esc(k)}</td><td class="n">{v[0]}</td><td class="n">{v[1]:,}</td></tr>' for k, v in libsv.items())
    return f"""<h1>Appendix</h1>
<p class="lede">Everything the other pages summarize, in full: how we measured, the raw medians, every coverage row with its theorem names, and each planted bug with the checker\u2019s own words.</p>
<h2 id="methods">How we measured</h2>
{METHODS.replace('GH/', GH + '/')}
<details><summary>The machine and every version, in full</summary><pre>{esc(env)}</pre></details>
<h2 id="pairs">Every comparison with libssz</h2>
<p>Our native structs, AVX-512 build. The ratio is the median over the rounds of our time over the faster of libssz\u2019s two builds in that round, so it can differ a little from the ratio of the two medians. The last column is our commit.</p>
<div class="scroll"><table class="t"><tr><th>Operation</th><th>Input</th><th class="n">rattle-ssz</th><th class="n">libssz</th><th class="n">Ratio</th><th>Version</th></tr>{pairs}</table></div>
<h2 id="raw">All libraries, median times</h2>
<p>Nanoseconds per operation, median of 10 samples, with the ratio to the fastest library in each case. Ours is commit f80370a. Each Rust library shows its faster build.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th>Operation</th><th>Library</th><th class="n">ns</th><th class="n">vs best</th></tr>{raws}</table></div>
<h2 id="checker">What the checker read</h2>
<p>One run of tools/check-spec.sh on commit {os.environ.get('EVIDENCE', 'c78a6d7')}: {ndecl:,} declarations in {nmods} modules and {nlibs} libraries, {nnot} rejected, with axioms {", ".join(axioms)}.</p>
<table class="t"><tr><th>Library</th><th class="n">Modules</th><th class="n">Declarations</th></tr>{libtab}</table>
<h2 id="premises">Which theorem reaches each operation, and under which premises</h2>
<p>A public function\u2019s contract states what it computes in our model, and Rattle proves the contract. A refinement theorem then ties that model function to EthLib under the premises listed. All of them hold for every Deneb, Electra, Fulu and Gloas block and state, for both presets: refine/Domain.antt and refine/WellFormed.antt prove that for each of those schemas.</p>
<div class="scroll"><table class="t">
<tr><th>Operation</th><th>Contract (model)</th><th>Refinement to EthLib</th><th>Premises</th></tr>
<tr><td><code>Schema::encode</code></td><td>write_value</td><td><code>writes_all</code>, <code>refuses_all</code> (refine/Codec)</td><td>Shared; the value has native widths and real bytes; for matching error kinds also Valid, NativeSchema and Legible</td></tr>
<tr><td><code>Schema::decode</code></td><td>read_value</td><td><code>accepts_all</code>, <code>refusals_all</code> (refine/Decode)</td><td>Shared, Valid, NativeSchema, input under 2^32 bytes</td></tr>
<tr><td><code>Schema::unpack</code></td><td>read_value, and the packed record re-encodes to the input</td><td><code>unpack_accepts</code>, <code>unpack_refusals</code> (refine/Packed)</td><td>Covered (Shared after progressive byte lists become lists of uint8), Valid, NativeSchema, under 2^32 bytes</td></tr>
<tr><td><code>Packed::encode</code></td><td>returns the bytes the record was unpacked from</td><td>through unpack, above</td><td>as for unpack</td></tr>
<tr><td><code>Packed::hash_tree_root</code></td><td>root of build_tree of the decoded value</td><td><code>roots_all</code> (refine/Merkle)</td><td>Shared, NativeSchema, Widths (SSZ integer widths), and our pair hash is SHA-256, which <code>pair_is_sha</code> proves</td></tr>
<tr><td><code>Schema::hash_tree_root</code></td><td>root of build_tree</td><td><code>roots_all</code></td><td>as above</td></tr>
<tr><td>Root binding</td><td>\u2014</td><td><code>hash_tree_root_binding</code> (refine/Statement)</td><td>Shared, Valid, NativeSchema, Widths; both values encodable at the same schema</td></tr>
<tr><td><code>Proof::verify</code>, <code>MultiProof::verify</code></td><td>Branch, Collect</td><td><code>branch_refines</code>, <code>multiproof_refines</code></td><td>32-byte nodes; soundness also needs the claimed indices to exist in the tree</td></tr>
<tr><td>Generalized-index functions</td><td>depth, parent, \u2026, helpers</td><td>refine/Gindex, equal at every input</td><td>none</td></tr>
<tr><td><code>default_value</code></td><td>IsDefault</td><td><code>default_refines</code>, <code>default_fits</code></td><td>Shared, Valid</td></tr>
<tr><td><code>to_json</code>, <code>from_json</code></td><td>json, read</td><td><code>maps</code>, <code>round_trip</code>, <code>reads</code> (refine/Json)</td><td>Shared, real bytes, and EthLib accepts the schema as well formed</td></tr>
</table></div>
<p>The native structs and the cached states promise the same model functions as <code>Schema::encode</code>, <code>decode</code> and <code>hash_tree_root</code>, at the schema of their type, so the same refinement theorems reach them. The error kinds our encoder reports collapse some of EthLib\u2019s distinctions, which <code>kind</code> in refine/Codec spells out.</p>

<h2 id="coverage">EthLib coverage, row by row</h2>
<div class="scroll"><table class="t"><tr><th>Property</th><th>EthLib proof</th><th>Status</th><th>Our theorems</th><th>Note</th></tr>{covrows}</table></div>
<h2 id="tamper">The planted bugs</h2>
{tam}
<h2 id="reproduce">Reproducing this</h2>
<p>You need a built Rattle checkout at commit 3237c14 (its README has the bootstrap, which takes a few hours), and the translated EthLib, which <code>tools/gen-ethlib.sh</code> produces from ethereum/EthLib 91199f4. Then:</p>
<pre>git clone https://github.com/parithosh/rattle-ssz && cd rattle-ssz
tools/check-spec.sh RATTLE ETHLIB_TREE                                  # the proof check, under a minute
bazel test --override_module=rattle=RATTLE --define=processor=avx512 \\
    //:ssz_test //bench:deneb                                           # every contract, and the tests
tools/check-forks.sh FIXTURES                                           # 17,826 consensus fixtures
REPO=$PWD RATTLE=RATTLE ETHLIB=ETHLIB_TREE CLIMB=WORKDIR \\
    python3 tools/evidence/tamper.py HEAD OUT                           # the planted bugs
# The benchmark: docs/bench-final/measure.sh on branch bench-final</pre>"""

def pages(t, libs, s):
    return {'index.html': ('Overview', index_page(t, libs, s)),
            'proofs.html': ('Proofs', proofs_page()),
            'adoption.html': ('Using it', adoption_page()),
            'appendix.html': ('Appendix', appendix_page(t, libs, s))}
