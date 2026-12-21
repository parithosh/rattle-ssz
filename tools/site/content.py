"""Narrative pages for the rattle-ssz site: overview, proofs, adoption, appendix."""
import csv, json, math, os, re
from build import verdicts, esc, CASES, OPS, CNAME, ONAME, US, fmt_ns, lang, med, ROOT

EV = os.path.join(ROOT, 'docs/evidence/tamper-49e2648')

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

THEOREMS = [
    ('Integers decode exactly, and wrong lengths are refused',
     'pub round_trip : (width n : ℕ) → n < 256 ^ width → decode width (little_endian width n) ≡ some n\npub rejects : (width : ℕ) (bytes : List ℕ) → (decode width bytes ≡ none) ↔ (length bytes ≢ width)',
     'The first thing we proved, and still the simplest example of the method. Every unsigned integer from uint8 to uint128 round-trips through little-endian bytes, and the decoder refuses an input exactly when its length is wrong. The Rust decoder carries a contract that says the same thing, and Rattle proves the code meets it.'),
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
     'A branch or multiproof that our verifier accepts against a root opens the leaves that really sit at those positions in the tree, or it exposes a SHA-256 collision. This is what a light client relies on.'),
    ('Generalized indices are EthLib\u2019s, at every input',
     'refine/Gindex.antt: depth, parent, child, concat, sibling, path, branch, helpers\n    each equal to EthLib\u2019s gindexDepth, gindexParent, …, getHelperIndices',
     'Index arithmetic is where off-by-one bugs live. Each of our functions equals EthLib\u2019s at every input, and the code returns an overflow error exactly when the true result does not fit in 64 bits.'),
    ('SHA-256 is SHA-256, down to the AVX-512 instructions',
     'pub lanes_are_sha256 : (left right batch : List (List ℕ)) → ((j : ℕ) → j < 8 → digest (column batch j) 8 ≡ pair (row left j) (row right j)) → …',
     'Our pair hash follows FIPS 180-4 and is proved equal to EthLib\u2019s SHA-256. The eight-lane SIMD version and the three AVX-512 assembly kernels are each proved to compute it in every lane. For the assembly, Rattle checks the machine code itself against its x86 model, instruction by instruction.'),
]

def proofs_page(data):
    libs, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    chart, covered, counts, total = coverage_chart(coverage(data))
    breaks = [r for r in results if not r['id'].endswith('0')]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    eth, model, ref = libs['ml'], libs['Rattle'], libs['Refine']
    thms = ''.join(f'<div class="thm"><h3>{esc(t)}</h3><p>{esc(w)}</p><pre>{esc(s)}</pre></div>' for t, s, w in THEOREMS)
    rows = ''
    for r in sorted(results, key=lambda r: ({'spec': 0, 'contract': 1, 'guard': 2}[r['layer']], r['id'])):
        ctl = r['id'].endswith('0')
        ok = (r['verdict'] == 'passed') if ctl else (r['verdict'] == 'rejected')
        v = ('Passes' if ctl else 'Caught') if ok else ('Fails' if ctl else 'Missed')
        who = {'spec': 'Proof checker', 'contract': 'Rattle build', 'guard': 'Statement guard'}[r['layer']]
        rows += f'<tr><td>{esc(r["what"])}</td><td>{who}</td><td><span class="pill {"ok" if ok else "no"}">{v}</span></td></tr>'
    return f"""{LAYER_CSS}
<h1>What we proved, and how you can check it</h1>
<p class="lede">rattle-ssz is checked by machine against EthLib, Ethereum\u2019s own SSZ specification written in Lean. This page goes through what that means, which theorems matter, how much of EthLib they reach, and what we did to make sure the checker would catch us if we were wrong.</p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} of {ndecl:,}</div><div class="d">declarations rejected by the checker, across {nmods} modules</div></div>
 <div class="key"><div class="v num">{covered} of {total - counts["not_applicable"]}</div><div class="d">EthLib proven-property groups that hold for our code in full</div></div>
 <div class="key"><div class="v num">{caught} of {len(breaks)}</div><div class="d">bugs we planted on purpose that the checks caught</div></div>
 <div class="key"><div class="v num">{len(axioms)}</div><div class="d">axioms, the standard base of classical math, and nothing else</div></div>
</div>

<h2>Three layers, each checked against the one above</h2>
<p>A proof is only as good as what it proves things about. Ours runs from Ethereum\u2019s specification down to the code that ships, and the checker reads every step of it, including all of EthLib. We don\u2019t take EthLib\u2019s Lean proofs on trust: they are translated and checked again alongside ours.</p>
<div class="fig layers">
 <div class="layer"><div class="n">EthLib, Ethereum\u2019s SSZ specification</div><div class="c">{eth[1]:,} declarations</div><div class="w">ethereum/EthLib at 91199f4, translated from Lean and rechecked here. Its own README calls it \u201ca foundation for a later implementation-refinement proof\u201d. This is that proof.</div></div>
 <div class="link">{ARROW}<div><b>{ref[1]:,} declarations of refinement</b> show our model agrees with EthLib: encoding, decoding and its errors, roots, Merkle proofs, indices, defaults and JSON.</div></div>
 <div class="layer"><div class="n">Our mathematical model of SSZ</div><div class="c">{model[1]:,} declarations</div><div class="w">What encode, decode and hash mean, written as math, with the lemmas about them.</div></div>
 <div class="link">{ARROW}<div><b>Contracts on 365 of 374 functions</b> say what each one computes in terms of the model. Rattle proves every one, and proves memory safety for all of them. The other nine are seven destructors and two small helpers, still checked for safety.</div></div>
 <div class="layer"><div class="n">The Rust code that runs</div><div class="c">374 functions</div><div class="w">Including the packed decoder and hasher the benchmark times, and three AVX-512 SHA-256 kernels proved at the level of machine instructions.</div></div>
</div>

<h2>The theorems that matter</h2>
<p>There are thousands of declarations, but most are plumbing. These eight carry the weight. Each comes with its statement as the checker reads it, trimmed where it gets long.</p>
{thms}

<h2 id="coverage">How much of EthLib this reaches: {covered} of {total - counts["not_applicable"]} property groups in full</h2>
<p>EthLib\u2019s README lists what its proofs establish, in {total} groups. For each one, we asked whether it holds for our code. \u201cInherited\u201d means a refinement theorem carries EthLib\u2019s own proof over to us. \u201cOur own proof\u201d means we prove the same property directly and tie it to the code. The partial ones hold on part of the domain or miss one clause, and the tiles say which.</p>
<div class="fig">{chart}<div class="cap">The two typed-value groups are about EthLib\u2019s Lean type classes, which have no counterpart in a schema-driven library. Full theorem names are in the <a href="appendix.html#coverage">appendix</a>.</div></div>

<h2 id="tamper">We broke it on purpose, {caught} times out of {len(breaks)}</h2>
<p>A checker that accepts everything proves nothing, so we planted bugs one at a time in a copy of the published code and reran the checks. Each break is the kind of mistake that could actually happen, from a wrong byte order to a single flipped instruction in the assembly. The unchanged code passes, as a control.</p>
<div class="scroll"><table class="t"><tr><th>What we broke</th><th>Caught by</th><th>Result</th></tr>{rows}</table></div>
<p class="muted">The exact diffs and the checker\u2019s error messages are in the <a href="appendix.html#tamper">appendix</a>.</p>

<h2>What the proofs don\u2019t cover</h2>
<ul>
 <li><b>The domain has edges.</b> The refinement theorems cover every schema without legacy unions, which EthLib doesn\u2019t implement, and inputs under 4 GiB. Every beacon block and state from Deneb to Gloas is inside, and we prove that for both presets.</li>
 <li><b>EthLib is the reference, not the English spec.</b> EthLib\u2019s authors list agreement with the prose spec as a review obligation. We inherit that. The 384 ssz-specs vectors and 768 consensus fixtures we pass are a separate check on it.</li>
 <li><b>Speed and timing aren\u2019t proved.</b> The benchmark harness and the timing numbers are ordinary code and measurements. Constant-time behaviour isn\u2019t claimed.</li>
 <li><b>We trust the tools.</b> Rattle\u2019s checker, its x86 and Linux models and the Lean translator are trusted, as they are for any Rattle project.</li>
</ul>"""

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
<p class="lede">rattle-ssz implements Ethereum\u2019s Simple Serialize in Rattle, a dialect of Rust whose compiler proves code against a specification. Its encoder, decoder and hasher are proved to agree with EthLib, Ethereum\u2019s own SSZ spec in Lean. On pk910\u2019s SSZ benchmark it beats the {len(libs) - 1} other Go and Rust libraries in {wins} of 12 cases and ties the fastest, libssz, in the other {ties}, with two catches the performance page spells out.</p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} of {ndecl:,}</div><div class="d">declarations rejected when the checker reads the whole proof, EthLib included</div></div>
 <div class="key"><div class="v num">{covered} of {total - counts["not_applicable"]}</div><div class="d">of EthLib\u2019s proven-property groups hold for our code in full; {counts["partial"]} more in part</div></div>
 <div class="key"><div class="v num">{caught} of {len(breaks)}</div><div class="d">deliberately planted bugs caught by the checks</div></div>
 <div class="key"><div class="v num">{wins} + {ties} of 12</div><div class="d">benchmark cases won, and tied within 3% (block hash tree root, with AVX-512)</div></div>
</div>

<h2>Where to start, depending on who you are</h2>
<div class="readers">
 <div class="reader"><h3>You doubt formal verification pays off</h3><p>Fair. Start with <a href="proofs.html">what we proved</a>: the eight theorems that matter, in plain words, a chart of how much of EthLib they reach, and the bugs we planted to show the checker isn\u2019t a rubber stamp. It also says what isn\u2019t covered.</p></div>
 <div class="reader"><h3>You maintain an SSZ library</h3><p><a href="adoption.html">Using it</a> compares rattle-ssz with dynamic-ssz feature by feature: where it could stand in for yours today, where it can\u2019t yet, and where it is useful even if you never switch, as a proved oracle for differential fuzzing.</p></div>
 <div class="reader"><h3>You build one of the libraries we compare against</h3><p><a href="performance.html">Performance</a> has every number, and the <a href="appendix.html">appendix</a> has the method, flags and versions. We gave each Rust library its fastest flags. Our fast path keeps a validated copy of the bytes rather than native structs, our typed path is far slower than yours, and our hash wins need AVX-512. The page says so up front.</p></div>
</div>

<h2>How this was made</h2>
<p>We wrote the library over a few days with AI coding agents. The proofs stopped anything wrong from getting in: every change had to pass the checker, all 471 tests and 768 consensus fixtures, and a guard that refuses any edit which deletes or weakens a theorem. That is what let us optimize aggressively. A swarm of agents proposed hundreds of changes, and a change survived only if every proof still held and the benchmark got faster.</p>"""

def adoption_page():
    rows = [
        ('Schemas chosen at run time, per preset', 'Yes: a Schema is a value you build from the preset', 'Yes: struct tags with spec expressions resolved at run time'),
        ('Ethereum types', 'Constructors for Deneb, Electra, Fulu and Gloas blocks and states, both presets, generated from consensus-specs', 'Any Go struct; go-eth2-client types'),
        ('Native structs', 'No. Values are a generic tree (Value) or a validated byte record (Packed)', 'Yes, your own Go types'),
        ('Code generation', 'Not needed: the schema-driven path is the fast path', 'dynssz-gen, 2 to 3 times faster than reflection'),
        ('Progressive types (EIP-7916, EIP-7495)', 'Yes, proved, unbounded limits included', 'Yes'),
        ('Unions', 'Legacy unions (proved against our model) and compatible unions (EIP-8016, proved against EthLib)', 'Union[T] and CompatibleUnion[T]'),
        ('Merkle proofs and multiproofs', 'Yes, generation and verification, both proved sound', 'Yes, GetTree and treeproof'),
        ('Generalized indices', 'Yes, equal to EthLib\u2019s at every input', 'Yes'),
        ('JSON', 'Yes, proved round trip, refined to EthLib\u2019s mapping', 'Through Go\u2019s encoding/json on your types'),
        ('Streaming', 'Chunked I/O with the same result as the whole buffer, but the decoder buffers', 'True streaming to io.Reader and io.Writer'),
        ('Pluggable hash', 'No, SHA-256 only', 'Yes, per call, type or instance'),
        ('Extended types (signed, floats, big.Int)', 'No', 'Opt-in'),
        ('Callable from Go', 'Not yet: it needs a C ABI binding we haven\u2019t built', 'Native'),
        ('Production use', 'None yet', 'Used across Ethereum tooling'),
    ]
    tr = ''.join(f'<tr><td>{esc(a)}</td><td>{esc(b)}</td><td>{esc(c)}</td></tr>' for a, b, c in rows)
    return f"""<h1>Using it: where rattle-ssz can stand in for your SSZ library, and where it can\u2019t yet</h1>
<p class="lede">rattle-ssz follows dynamic-ssz\u2019s idea that a schema is decided at run time, so one build serves mainnet, minimal and any devnet. It goes the other way on everything else. There are no Go structs, no code generation and no reflection, just a schema value and a proof that the encoder, decoder and hasher follow EthLib.</p>

<h2>Side by side with dynamic-ssz</h2>
<div class="scroll"><table class="t"><tr><th>Feature</th><th>rattle-ssz</th><th>dynamic-ssz</th></tr>{tr}</table></div>

<h2>Where it makes sense today</h2>
<h3>As a test oracle, without switching anything</h3>
<p>This is the cheapest win and needs nothing from you but a harness. dynamic-ssz already fuzzes its reflection path against its generated code. Adding rattle-ssz as a third implementation means every disagreement is a bug in someone else\u2019s code, or a hole in EthLib, because ours is proved to match EthLib on the same inputs. We\u2019d build the harness with you.</p>
<h3>Where wrong answers are expensive</h3>
<p>Merkle proof verification in light clients and bridges, and decoding untrusted input at a network boundary. Here a proved verifier and a decoder whose errors match the spec matter more than integration cost.</p>
<h3>In Rust clients and tools</h3>
<p>rattle-ssz is Rust underneath. With its contracts stripped, the same code builds with ordinary rustc, which is how our host tests run. To get the proved build into a normal Cargo project, someone still has to package Rattle\u2019s output as a crate. That\u2019s a few days of work, not a research problem. A Go consumer would need the C binding below.</p>

<h2>What it would take for more</h2>
<ul>
 <li><b>Bindings.</b> A C ABI would let Go and other languages call it. We haven\u2019t built one, and it would sit outside the proofs.</li>
 <li><b>Typed structs.</b> Decoding into native structs would need a code generator that produces Rattle with contracts, so the generated code is proved too. It\u2019s the largest missing piece.</li>
 <li><b>Constant-memory streaming</b> and <b>pluggable hashes</b>, which dynamic-ssz has and we don\u2019t.</li>
 <li><b>Time in production.</b> Proofs remove whole classes of bugs. They don\u2019t replace the years of use dynamic-ssz has had.</li>
</ul>"""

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
        tam += f'<pre>{esc(r["excerpt"][:1500])}</pre>'
    libtab = ''.join(f'<tr><td>{esc(k)}</td><td class="n">{v[0]}</td><td class="n">{v[1]:,}</td></tr>' for k, v in libsv.items())
    return f"""<h1>Appendix</h1>
<p class="lede">Everything the other pages summarize, in full: how we measured, the raw medians, every coverage row with its theorem names, and each planted bug with the checker\u2019s own words.</p>
<h2 id="methods">How we measured</h2>
{"<pre>" + esc(methods) + "</pre>" if methods else "<p>Method notes arrive with the clean benchmark run.</p>"}
{"<h3>Machine</h3><pre>" + esc(env) + "</pre>" if env else ""}
<h2 id="raw">Median times</h2>
<p>Nanoseconds per operation, median of 10 samples, with the ratio to the fastest library in each case. For the Rust rivals this is their fastest flag set.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th>Operation</th><th>Library</th><th class="n">ns</th><th class="n">vs best</th></tr>{raw}</table></div>
<h2 id="checker">What the checker read</h2>
<p>One run of tools/check-spec.sh on the published commit: {ndecl:,} declarations in {nmods} modules and {nlibs} libraries, {nnot} rejected, with axioms {", ".join(axioms)}.</p>
<table class="t"><tr><th>Library</th><th class="n">Modules</th><th class="n">Declarations</th></tr>{libtab}</table>
<h2 id="coverage">EthLib coverage, row by row</h2>
<div class="scroll"><table class="t"><tr><th>Property</th><th>EthLib proof</th><th>Status</th><th>Our theorems</th><th>Note</th></tr>{covrows}</table></div>
<h2 id="tamper">The planted bugs</h2>
{tam}
<h2 id="reproduce">Reproducing this</h2>
<pre>git clone https://github.com/parithosh/rattle-ssz && cd rattle-ssz
tools/check-spec.sh RATTLE ETHLIB_TREE        # the proof check, about 30 s
bazel test --define=processor=avx512 //:ssz_test //bench:deneb
tools/check-forks.sh FIXTURES                 # 768 consensus fixtures
python3 tools/evidence/tamper.py HEAD OUT     # the planted bugs
docs/bench-clean/                             # raw benchmark samples</pre>"""

def pages(t, libs, data):
    return {'index.html': ('Overview', index_page(t, libs, data)),
            'proofs.html': ('What we proved', proofs_page(data)),
            'adoption.html': ('Using it', adoption_page()),
            'appendix.html': ('Appendix', appendix_page(t, libs, data))}
