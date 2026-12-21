"""Narrative pages for the rattle-ssz site: overview, proofs, adoption, appendix."""
import csv, json, math, os, re
from build import verdicts, esc, CASES, OPS, CNAME, ONAME, US, fmt_ns, lang, med, ROOT

EV = os.path.join(ROOT, 'docs/evidence/tamper-' + os.environ.get('EVIDENCE', '13e87f5'))
GH = 'https://github.com/parithosh/rattle-ssz/blob/' + os.environ.get('SITE_COMMIT', 'main')

def src_stats():
    import glob
    fns = contracted = total = asm = 0
    for f in glob.glob(os.path.join(ROOT, 'src/*.rt')) + glob.glob(os.path.join(ROOT, 'src/packed/*.rt')):
        lines = open(f).read().splitlines()
        for i, l in enumerate(lines):
            if re.match(r'\s*(pub(\(crate\))? )?(asm )?fn \w', l):
                fns += 1; asm += ' asm fn ' in f' {l.strip()} '
                j, hdr = i, []
                while j < len(lines) and not lines[j].rstrip().endswith('{') and not lines[j].strip().startswith('{'):
                    hdr.append(lines[j]); j += 1
                hdr.append(lines[j] if j < len(lines) else '')
                contracted += bool(re.search(r'\b(ensures|requires)\b', ' '.join(hdr)))
                k = i - 1
                while k >= 0 and lines[k].strip().startswith(('#[', '//')):
                    total += '#[total]' in lines[k]; k -= 1
    return fns, contracted, total, asm

def excerpt(r):
    """The checker's own words, from the log of that run."""
    txt = open(os.path.join(EV, r['id'] + '.log')).read()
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
    results = [json.loads(l) for l in open(os.path.join(EV, 'results.jsonl'))]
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

FILES = ['specs/Lib.antt', 'specs/Lib.antt', 'refine/Decode.antt', 'refine/Merkle.antt', 'refine/Statement.antt', 'specs/Lib.antt', 'refine/Gindex.antt', 'src/sha256.rt']
THEOREMS = [
    ('Integers decode exactly, and wrong lengths are refused',
     'pub round_trip : (width n : ℕ) → n < 256 ^ width → decode width (little_endian width n) ≡ some n\npub rejects : (width : ℕ) (bytes : List ℕ) → (decode width bytes ≡ none) ↔ (length bytes ≢ width)',
     'The simplest example of the method, and the first thing we proved. Every unsigned integer from uint8 to uint128 round-trips through little-endian bytes, and the decoder refuses an input exactly when its length is wrong. The Rust decoder carries a contract that says the same thing, and Rattle proves the code meets it.'),
    ('Encoding and decoding agree, for every schema',
     'pub typed_round_trip : (s : Schema) → RoundTrip s\npub typed_canonical : (s : Schema) → Canonical s',
     'Decode what you encoded and you get the value back. Encode what the decoder accepted and you get the same bytes back, so there is exactly one encoding of each value. This holds for nested containers, lists, vectors, bitfields, progressive types and unions, not for a list of test cases.'),
    ('Our decoder says yes and no exactly where EthLib does',
     'pub accepts_all : (ν : Naming) (s : Schema) → Shared s → Valid s → NativeSchema s → (b : List ℕ) → Bytes b → length b < 2 ^ 32\n    → (w : V.Value) → deserialize (desc ν s) (bytes b) ≡ Except-ok-con w → (read_value s b).0 × (embed (read_value s b).1 ≡ w)\npub refusals_all : … → deserialize (desc ν s) (bytes b) ≡ Except-error-con e → decode_kind s b ≡ some (kind e)',
     'This is the bridge to Ethereum\u2019s own spec. When EthLib\u2019s deserializer accepts a byte string, ours accepts it and produces the same value. When EthLib refuses, ours refuses with the same kind of error. The fast packed decoder that the benchmark uses has the same verdict (unpack_accepts and unpack_refusals).'),
    ('Our hash tree root is EthLib\u2019s hash tree root',
     'pub roots_all : PairIsSha → (ν : E.Naming) (s : S.Schema) → C.Shared s → S.NativeSchema s → Widths s → Roots ν s',
     'For every schema in the domain, the root our tree builder computes equals EthLib\u2019s hashTreeRoot of the same value. The packed hasher, including the AVX-512 kernels, is proved to compute the tree builder\u2019s root, so the chain reaches the code the benchmark runs.'),
    ('A root commits to its value',
     'pub hash_tree_root_binding : (s : Schema) → C.Shared s → Valid s → NativeSchema s → M.Widths s →\n    (v1 v2 : Value) → Encodable s v1 → Encodable s v2 →\n    hash_tree_root s v1 ≡ hash_tree_root s v2 → (v1 ≡ v2) ⊎ Sha256Collision',
     'Two values of one schema with the same root are the same value, or you have found two different 64-byte messages with one SHA-256 hash. It assumes nothing about SHA-256: a collision is something the proof hands you, not something it rules out. We prove it twice, once by carrying EthLib\u2019s theorem over and once from our own model, and instantiate it for the Deneb, Electra, Fulu and Gloas beacon states.'),
    ('Merkle proofs cannot lie without a collision',
     'pub branch_sound : … → Branch i x ys (root t) → HasRoot (lookup t i) x ⊎ Collision\npub multiproof_sound : … → Collect [] is ls hs (root t) → Located t is ls ⊎ Collision',
     'Say a light client holds a trusted state root and gets a branch for an index. If our verifier accepts, and that index exists in the state\u2019s tree, the leaf is the one really at that index, or the proof exposes a SHA-256 collision. The verifier only sees hashes, so knowing that the index exists, and that it names the field you want, is the caller\u2019s job: compute it from the schema with our generalized-index functions (equal to EthLib\u2019s, below), and for a list element also check the list length, which sits in the tree too. EthLib\u2019s verifier has the same contract, and both refuse the root index itself.'),
    ('Generalized indices are EthLib\u2019s, at every input',
     'refine/Gindex.antt: depth, parent, child, concat, sibling, path, branch, helpers\n    each equal to EthLib\u2019s gindexDepth, gindexParent, …, getHelperIndices',
     'Index arithmetic is where off-by-one bugs live. Each of our functions equals EthLib\u2019s at every input, and the code returns an overflow error exactly when the true result does not fit in 64 bits.'),
    ('SHA-256 is SHA-256, down to the AVX-512 instructions',
     'pub(crate) asm fn digests16(rows: &[u8; 1024], sched: &mut [u32; 1024], start: &[u32; 128], pad: &[u32; 1024], tail: &[u32; 144], out: &mut [u8; 512])\n    requires { Wide.Tail specs.constants pad.now tail.now }\n    ensures { … (out.new ≡ Wide.digests (Wide.compressed (Wide.compressed start.now s specs.constants) pad.now specs.constants)) }\n    for "x86-64-v4+vbmi2+vnni+vpopcntdq" { machine_code [ … ] }',
     'Our pair hash follows FIPS 180-4 and is proved equal to EthLib\u2019s SHA-256. The AVX-512 kernel above hashes sixteen pairs at once. Rattle checks its machine code against its x86 model instruction by instruction, and specs/Wide.antt proves that every lane of its result is the pair hash. The portable build runs the same function\u2019s Rattle body, which meets the same contract.'),
]

def proofs_page(data):
    libs, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    chart, covered, counts, total = coverage_chart(coverage(data))
    breaks = [r for r in results if not r['id'].endswith('0')]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    eth, model, ref = libs['ml'], libs['Rattle'], libs['Refine']
    thms = ''.join(f'<div class="thm"><h3>{esc(t)}</h3><p>{esc(w)}</p><pre>{esc(s)}</pre><div class="muted" style="font-size:13px">In <a href="{GH}/{f}"><code>{f}</code></a></div></div>' for (t, s, w), f in zip(THEOREMS, FILES))
    fns, contracted, total_fns, asm = src_stats()
    rows = ''
    for r in sorted(results, key=lambda r: ({'spec': 0, 'contract': 1, 'guard': 2}[r['layer']], r['id'])):
        ctl = r['id'].endswith('0')
        ok = (r['verdict'] == 'passed') if ctl else (r['verdict'] == 'rejected')
        v = ('Passes' if ctl else 'Caught') if ok else ('Fails' if ctl else 'Missed')
        who = {'spec': 'Proof checker', 'contract': 'Rattle build', 'guard': 'Statement guard'}[r['layer']]
        rows += f'<tr><td>{esc(r["what"].replace(" (the first milestone\'s exact-length rule)", ""))}</td><td>{who}</td><td><span class="pill {"ok" if ok else "no"}">{v}</span></td></tr>'
    return f"""{LAYER_CSS}
<h1>What we proved, and how you can check it</h1>
<p class="lede">rattle-ssz is checked by machine against EthLib, Ethereum\u2019s own SSZ specification written in Lean. Below: the three layers the proof connects, the eight theorems that carry it, how much of EthLib they reach, the bugs we planted to test the checker, and what the proof leaves to trust.</p>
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
 <div class="link">{ARROW}<div><b>Contracts on {contracted} of {fns} functions</b> say what each one computes in terms of the model, and Rattle proves every one. The other {fns - contracted} are destructors and two small helpers. Rattle proves memory safety and freedom from panics for all {fns}, and termination for the {total_fns} marked total.</div></div>
 <div class="layer"><div class="n">The Rust code that runs</div><div class="c">{fns} functions</div><div class="w">Including the packed decoder and hasher the benchmark times, and {asm} AVX-512 SHA-256 kernels proved at the level of machine instructions.</div></div>
</div>

<h2>The theorems that matter</h2>
<p>There are thousands of declarations, but most are plumbing. These eight carry the weight. Each comes with its statement as the checker reads it, trimmed where it gets long.</p>
{thms}

<h2 id="coverage">How much of EthLib this reaches: {covered} of {total - counts["not_applicable"]} property groups hold for the code in full</h2>
<p>EthLib\u2019s README lists what its proofs establish, in {total} groups. For each one, we asked whether it holds for our code. \u201cInherited\u201d means a refinement theorem carries EthLib\u2019s own proof over to us. \u201cOur own proof\u201d means we prove the same property directly and tie it to the code. Two groups are statements about the math, a hash count and an index layout, that we carry over for our model but that no function in the library computes. The partial ones hold on part of the domain or miss one clause, and the tiles say which.</p>
<div class="fig">{chart}<div class="cap">The two typed-value groups are about EthLib\u2019s Lean type classes, which have no counterpart in a schema-driven library. Full theorem names are in the <a href="appendix.html#coverage">appendix</a>.</div></div>

<h2 id="tamper">We planted {len(breaks)} bugs, and the checks caught all {caught}</h2>
<p>A checker that accepts everything proves nothing. So we copied the published code, made one change at a time and reran the checks. Each change is a mistake someone could really make, from a wrong byte order to one wrong instruction in the assembly. The unchanged copy passes, as a control. A break only counts as caught if the checker fails for the right reason: each one has an expected diagnostic, such as the name of the theorem that should stop holding, and the run is scored against it. The assembly break changes one byte of the fused kernel the benchmark actually runs.</p>
<div class="scroll"><table class="t"><tr><th>What we broke</th><th>Caught by</th><th>Result</th></tr>{rows}</table></div>
<p class="muted">The exact diffs and the checker\u2019s error messages are in the <a href="appendix.html#tamper">appendix</a>.</p>

<h2 id="audit">How to check this without reading 27,000 declarations</h2>
<p>The checker reads everything, so a reviewer only has to read the statements. Three files hold what matters. <a href="{GH}/refine/Statement.antt"><code>refine/Statement.antt</code></a> states the root-binding theorem using only our model\u2019s definitions and EthLib\u2019s SHA-256. <a href="{GH}/specs/Lib.antt"><code>specs/Lib.antt</code></a> defines the model, write_value, read_value and build_tree, in a few hundred lines you can compare with the SSZ spec. The contracts in <a href="{GH}/src/lib.rt"><code>src/lib.rt</code></a> say which model function each public function computes. Then run two checks. <code>tools/check-spec.sh</code> checks the math, our model, the refinement and EthLib, and must report 0 rejected and the same three axioms. <code>bazel test</code> builds the code, which is when Rattle proves every contract; check-spec alone doesn\u2019t look at the code. The <a href="appendix.html#premises">appendix</a> lists, for each public operation, which theorem reaches it and under which premises.</p>

<h2>What the proofs don\u2019t cover</h2>
<p>The domain has edges. The refinement theorems cover every schema without legacy unions, which EthLib doesn\u2019t implement, and inputs under 4 GiB. Every beacon block and state from Deneb to Gloas is inside, for both presets; we haven\u2019t written constructors for Phase0 to Capella. Gloas is as of consensus-specs v1.6.0-beta.0, before its move to progressive containers.</p>
<p>EthLib is the reference, and the English spec isn\u2019t. EthLib\u2019s authors list agreement with the prose spec as a review obligation, and we inherit that. The 384 ssz-specs vectors and 768 consensus fixtures we pass are a separate check on it.</p>
<p>Totality has limits. {total_fns} of {fns} functions are proved to always terminate; the rest, mostly the hash planner in <code>src/packed/hash.rt</code>, are proved correct whenever they return. No proof bounds stack depth or memory: a deep enough schema or a large enough input can run out of either, and the process then aborts, which Rattle\u2019s model allows.</p>
<p>Speed isn\u2019t proved. The benchmark harness and its numbers are ordinary code and measurements, and we claim nothing about constant time.</p>
<p>Some things are trusted. Rattle\u2019s checker and its x86 and Linux models; the Lean-to-AnTT translator, with our small patches in <code>tools/translator-patches/</code>; the checker\u2019s native arithmetic extension, which it uses to evaluate about 20,000 kernel terms; and the Python extractors that turn consensus-specs into our Deneb to Gloas constructors (the fork fixtures check their output).</p>"""

def perf_summary(t, libs):
    cols = [(c, o) for o in OPS for c in CASES]
    best = {k: min((t[(l, *k)], l) for l in libs if l != US and (l, *k) in t) for k in cols}
    return verdicts(t, best), best

def index_page(t, libs, data):
    libsv, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    _, covered, counts, total = coverage_chart(coverage(data))
    (wins, ties), best = perf_summary(t, libs)
    breaks = [r for r in results if not r['id'].endswith('0')]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    worst = min(best[k][0] / t[(US, *k)] for k in best)
    return f"""<h1>A formally verified SSZ library that keeps up with the fastest ones</h1>
<p class="lede">rattle-ssz implements Ethereum\u2019s Simple Serialize in Rattle, a dialect of Rust whose compiler proves code against a specification. Its encoder, decoder and hasher are proved to agree with EthLib, Ethereum\u2019s own SSZ spec in Lean. On pk910\u2019s SSZ benchmark, its fast path beats every other Go and Rust library in 10 of the 12 cases. On the other two, hashing a block, it is level with libssz. That speed comes from a path that validates the bytes and keeps them, not from decoding into native structs; when we decode into full values we are 9 to 52 times slower than libssz. And on blocks it is tuned to the benchmark\u2019s data: on Electra blocks it never saw, libssz decodes two to three times faster. The <a href="performance.html">performance page</a> starts with all three.</p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} of {ndecl:,}</div><div class="d">declarations rejected when the checker reads the whole proof, EthLib included</div></div>
 <div class="key"><div class="v num">{covered} of {total - counts["not_applicable"]}</div><div class="d">of EthLib\u2019s proven-property groups hold for our code in full; {counts["model"]} more for our model, {counts["partial"]} in part</div></div>
 <div class="key"><div class="v num">{caught} of {len(breaks)}</div><div class="d">planted bugs caught by the checks</div></div>
 <div class="key"><div class="v num">{wins} of 12</div><div class="d">benchmark cases won. On block hashing we are level with libssz: 2% behind to 6% ahead, depending on the machine</div></div>
</div>

<h2>What\u2019s here</h2>
<div class="readers">
 <div class="reader"><h3><a href="proofs.html">The proofs</a></h3><p>The eight theorems that carry the proof, in plain words with their statements. A chart of how much of EthLib they reach. Ten bugs we planted to test the checker, and what the proof leaves to trust.</p></div>
 <div class="reader"><h3><a href="performance.html">The benchmark</a></h3><p>Every case against eleven Go and Rust libraries, a day of commits on one chart, fork by fork state roots, and the two places we are slow: the typed path, and hashing without AVX-512.</p></div>
 <div class="reader"><h3><a href="adoption.html">Using it</a></h3><p>A feature-by-feature comparison with dynamic-ssz, where it could stand in today, what\u2019s missing, and a use that needs no switch at all: a proved oracle for differential fuzzing.</p></div>
</div>

<h2>How this was made</h2>
<p>We wrote the library over a few days with AI coding agents, and the proofs are what made that safe. Every change had to pass the checker, all 471 tests and the 768 consensus fixtures, and a guard refused any edit that deleted or weakened a theorem. Agents proposed hundreds of optimizations, and one was kept only if every proof still held and the benchmark got faster.</p>"""

def adoption_page():
    rows = [
        ('Schemas chosen at run time, per preset', 'Yes: a Schema is a value you build from the preset', 'Yes: struct tags with spec expressions resolved at run time'),
        ('Ethereum types', 'Constructors for Deneb, Electra, Fulu and Gloas blocks and states, both presets, generated from consensus-specs', 'Any Go struct; go-eth2-client types'),
        ('Native structs', 'Yes for every Deneb, Electra, Fulu and Gloas container: generated Rust structs whose decode, encode and root are proved. Your own containers use Value or Packed until the generator takes arbitrary schemas', 'Yes, your own Go types'),
        ('Code generation', 'tools/structs.py writes the structs together with their proofs, so a generated type needs no hand proof. It covers the consensus containers today', 'dynssz-gen, 2 to 3 times faster than reflection, for any Go package'),
        ('Progressive types (EIP-7916, EIP-7495)', 'Yes, proved, unbounded limits included', 'Yes'),
        ('Unions', 'Legacy unions (proved against our model) and compatible unions (EIP-8016, proved against EthLib)', 'Union[T] and CompatibleUnion[T]'),
        ('Merkle proofs and multiproofs', 'Yes, generation and verification, both proved sound', 'Yes, GetTree and treeproof'),
        ('Generalized indices', 'Yes, equal to EthLib\u2019s at every input', 'Yes'),
        ('JSON', 'Yes, proved round trip, refined to EthLib\u2019s mapping', 'Through Go\u2019s encoding/json on your types'),
        ('Streaming', 'Yes: a streaming encoder and decoder for every type that hold one frame per schema level, never the whole serialized object, proved to produce the same bytes and values', 'True streaming to io.Reader and io.Writer'),
        ('Pluggable hash', 'Yes, per call: roots, proofs, multiproofs and their verification take any pair hash, proved against the same tree', 'Yes, per call, type or instance'),
        ('Extended types (signed, floats, big.Int)', 'Yes, opt-in: signed integers, floats as bits, big integers and optionals, checked against dynamic-ssz\u2019s known answers', 'Opt-in'),
        ('Views (several schemas over one value)', 'Yes: project and reencode between schemas by field name, with strict variants', 'Yes, SSZ views'),
        ('Spec values and presets', 'Yes: spec expressions, plus loading preset and config files', 'Yes: dynssz-max and dynssz-size expressions'),
        ('Callable from Go', 'Not yet: it needs a C binding we haven\u2019t built', 'Native'),
        ('Allocation reporting', 'Not measured; specs/Alloc.antt bounds what decode and encode allocate', 'B/op and allocs/op in Go benchmarks'),
        ('Production use', 'None yet', 'Used across Ethereum tooling'),
    ]
    tr = ''.join(f'<tr><td>{esc(a)}</td><td>{esc(b)}</td><td>{esc(c)}</td></tr>' for a, b, c in rows)
    return f"""<h1>Using it: where rattle-ssz can stand in for your SSZ library, and where it can\u2019t yet</h1>
<p class="lede">rattle-ssz follows dynamic-ssz\u2019s idea that a schema is decided at run time, so one build serves mainnet, minimal and any devnet. Where dynamic-ssz uses reflection and generated Go code, we use a schema value and generated Rust structs, each with a proof that the encoder, decoder and hasher follow EthLib.</p>

<h2>Side by side with dynamic-ssz</h2>
<div class="scroll"><table class="t"><tr><th>Feature</th><th>rattle-ssz</th><th>dynamic-ssz</th></tr>{tr}</table></div>

<h2>Where it makes sense today</h2>
<h3>As a test oracle, without switching anything</h3>
<p>This needs nothing from you but a harness. dynamic-ssz already fuzzes its reflection path against its generated code. Add rattle-ssz as a third implementation, and when ours disagrees with yours on an input in the proved domain, the bug is not in ours, or EthLib itself is wrong. Until there is a C binding, the simplest harness is a small command-line program that reads a schema name and bytes and prints the verdict and root. We haven\u2019t written it yet, and we\u2019d build it with you.</p>
<h3>Where wrong answers are expensive</h3>
<p>Merkle proof verification in light clients and bridges, and decoding untrusted input at a network boundary. Here a proved verifier and a decoder whose errors match the spec matter more than integration cost.</p>
<h3>In Rust clients and tools</h3>
<p>rattle-ssz is Rust underneath. With its contracts stripped, the same code builds with ordinary rustc, which is how our host tests run. To get the proved build into a normal Cargo project, someone still has to package Rattle\u2019s output as a crate, which is a few days of plumbing. A Go consumer would need the C binding below.</p>

<h2>What it would take for more</h2>
<p>The struct generator is wired to the consensus containers. Pointing it at any schema, the way dynssz-gen takes any Go package, is the largest remaining gap.</p>
<p>A C binding would let Go and other languages call it. We haven\u2019t built one, and the binding itself would sit outside the proofs.</p>
<p>And it has years of production use. Proofs rule out whole classes of bugs, but they don\u2019t replace that.</p>"""

def md(text):
    """Just enough Markdown for METHODS.md: headings, lists, tables, paragraphs, code spans."""
    out, para, lst, tab = [], [], [], []
    inline = lambda x: re.sub(r'\[([^\]]+)\]\(([^)]+)\)', r'\1', re.sub(r'`([^`]+)`', r'<code>\1</code>', esc(x)))
    def flush():
        if para: out.append('<p>' + inline(' '.join(para)) + '</p>'); para.clear()
        if lst: out.append('<ul>' + ''.join(f'<li>{inline(i)}</li>' for i in lst) + '</ul>'); lst.clear()
        if tab:
            rows = [[c.strip() for c in r.strip('|').split('|')] for r in tab if not re.match(r'^\|[\s:|-]+\|$', r)]
            out.append('<div class="scroll"><table class="t">' + ''.join('<tr>' + ''.join(f'<td>{inline(c)}</td>' for c in r) + '</tr>' for r in rows) + '</table></div>'); tab.clear()
    for line in text.splitlines():
        if line.startswith('#'):
            flush(); n = len(line) - len(line.lstrip('#'))
            if n > 1: out.append(f'<h3>{inline(line.lstrip("# "))}</h3>')
        elif line.startswith('|'): tab.append(line)
        elif re.match(r'^\s*[-*] ', line): lst.append(re.sub(r'^\s*[-*] ', '', line))
        elif line.startswith('  ') and lst: lst[-1] += ' ' + line.strip()
        elif not line.strip(): flush()
        else:
            if lst or tab: flush()
            para.append(line.strip())
    flush(); return ''.join(out)

def appendix_page(t, libs, data):
    libsv, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    cov = coverage(data)
    methods = open(os.path.join(data, 'METHODS.md')).read() if os.path.exists(os.path.join(data, 'METHODS.md')) else ''
    env = open(os.path.join(data, 'env.txt')).read() if os.path.exists(os.path.join(data, 'env.txt')) else ''
    raw = ''
    for o in OPS:
        for c in CASES:
            rs = sorted((t[(l, c, o)], l) for l in libs if (l, c, o) in t)
            raw += ''.join(f'<tr><td>{CNAME[c]}</td><td>{ONAME[o]}</td><td{" class=us" if l == US else ""}>{esc(l)}</td><td class="n">{v:,.0f}</td><td class="n">{v / rs[0][0]:.2f}</td></tr>' for v, l in rs)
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
{md(methods)}
{"<h3>Machine</h3><pre>" + esc(env) + "</pre>" if env else ""}
<h2 id="raw">Median times</h2>
<p>Nanoseconds per operation, median of 10 samples, with the ratio to the fastest library in each case. For the Rust rivals this is their fastest flag set.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th>Operation</th><th>Library</th><th class="n">ns</th><th class="n">vs best</th></tr>{raw}</table></div>
<h2 id="checker">What the checker read</h2>
<p>One run of tools/check-spec.sh on commit {os.environ.get('EVIDENCE', '13e87f5')}: {ndecl:,} declarations in {nmods} modules and {nlibs} libraries, {nnot} rejected, with axioms {", ".join(axioms)}.</p>
<table class="t"><tr><th>Library</th><th class="n">Modules</th><th class="n">Declarations</th></tr>{libtab}</table>
<h2 id="premises">Which theorem reaches each operation, and under which premises</h2>
<p>A public function\u2019s contract states what it computes in our model, and Rattle proves the contract. A refinement theorem then ties that model function to EthLib under the premises listed. All of them hold for every Deneb, Electra, Fulu and Gloas block and state, for both presets: refine/Domain.antt and refine/WellFormed.antt prove that for each of those schemas.</p>
<div class="scroll"><table class="t">
<tr><th>Operation</th><th>Contract (model)</th><th>Refinement to EthLib</th><th>Premises</th></tr>
<tr><td><code>Schema::encode</code></td><td>write_value</td><td><code>writes_all</code>, <code>refuses_all</code> (refine/Codec)</td><td>Shared; the value has native widths and real bytes; for matching error kinds also Valid, NativeSchema and Legible</td></tr>
<tr><td><code>Schema::decode</code></td><td>read_value</td><td><code>accepts_all</code>, <code>refusals_all</code> (refine/Decode)</td><td>Shared, Valid, NativeSchema, input under 2^32 bytes</td></tr>
<tr><td><code>Schema::unpack</code> (benchmarked)</td><td>read_value, and the packed record re-encodes to the input</td><td><code>unpack_accepts</code>, <code>unpack_refusals</code> (refine/Packed)</td><td>Covered (Shared after progressive byte lists become lists of uint8), Valid, NativeSchema, under 2^32 bytes</td></tr>
<tr><td><code>Packed::encode</code> (benchmarked)</td><td>returns the bytes the record was unpacked from</td><td>through unpack, above</td><td>as for unpack</td></tr>
<tr><td><code>Packed::hash_tree_root</code> (benchmarked)</td><td>root of build_tree of the decoded value</td><td><code>roots_all</code> (refine/Merkle)</td><td>Shared, NativeSchema, Widths (SSZ integer widths), and our pair hash is SHA-256, which <code>pair_is_sha</code> proves</td></tr>
<tr><td><code>Schema::hash_tree_root</code></td><td>root of build_tree</td><td><code>roots_all</code></td><td>as above</td></tr>
<tr><td>Root binding</td><td>\u2014</td><td><code>hash_tree_root_binding</code> (refine/Statement)</td><td>Shared, Valid, NativeSchema, Widths; both values encodable at the same schema</td></tr>
<tr><td><code>Proof::verify</code>, <code>MultiProof::verify</code></td><td>Branch, Collect</td><td><code>branch_refines</code>, <code>multiproof_refines</code></td><td>32-byte nodes; soundness also needs the claimed indices to exist in the tree</td></tr>
<tr><td>Generalized-index functions</td><td>depth, parent, \u2026, helpers</td><td>refine/Gindex, equal at every input</td><td>none</td></tr>
<tr><td><code>default_value</code></td><td>IsDefault</td><td><code>default_refines</code>, <code>default_fits</code></td><td>Shared, Valid</td></tr>
<tr><td><code>to_json</code>, <code>from_json</code></td><td>json, read</td><td><code>maps</code>, <code>round_trip</code>, <code>reads</code> (refine/Json)</td><td>Shared, real bytes, and EthLib accepts the schema as well formed</td></tr>
</table></div>
<p>Two notes on the benchmark\u2019s own path. For blocks, the benchmark roots the block\u2019s message, which our bench reads as <code>variable(0)</code> of the signed block; the bench checks that root against the fixture\u2019s expected root before timing, but we haven\u2019t written a theorem that names variable(0) as the message. And the refinement theorems compare against EthLib; the error kinds our encoder reports collapse some of EthLib\u2019s distinctions, which <code>kind</code> in refine/Codec spells out.</p>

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
tools/check-forks.sh FIXTURES                                           # 768 consensus fixtures
REPO=$PWD RATTLE=RATTLE ETHLIB=ETHLIB_TREE CLIMB=WORKDIR \\
    python3 tools/evidence/tamper.py HEAD OUT                           # the planted bugs
# The benchmark: build our bench binaries (AVX-512 and portable) and the Rust harness from the
# rust-competitors branch twice (target-native, target-noavx); see docs/bench-clean/METHODS.md.
BINS=DIR RC=HARNESS RES=SSZ_BENCHMARK/res SSZ_BENCH=SSZ_BENCHMARK \\
    bash docs/bench-clean/measure.sh                                    # all phases; exits non-zero
                                                                        # if any sample failed its checks</pre>"""

def pages(t, libs, data):
    return {'index.html': ('Overview', index_page(t, libs, data)),
            'proofs.html': ('What we proved', proofs_page(data)),
            'adoption.html': ('Using it', adoption_page()),
            'appendix.html': ('Appendix', appendix_page(t, libs, data))}
