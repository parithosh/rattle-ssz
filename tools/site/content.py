"""Narrative pages for the rattle-ssz site: overview, proofs, adoption, appendix."""
import csv, json, math, os, re
from build import (REL, esc, CASES, OPS, CNAME, ONAME, US, DATA, VERSION, fmt_ns, lang, med, ROOT, raw, ratio, against_libssz, forkheat, tally, forest, hbars, panels)

EV = os.path.join(ROOT, 'docs/evidence/tamper-' + os.environ.get('EVIDENCE', '6274fa8'))
TAMPER = os.environ.get('TAMPER', os.environ.get('EVIDENCE', '6274fa8'))  # an older full run, while the newest is under way
TV = os.path.join(ROOT, 'docs/evidence/tamper-' + TAMPER)
GH = 'https://github.com/parithosh/rattle-ssz/blob/main'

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
            f'{"<div class=tx>" + esc(r["note"]) + "</div>" if r["note"] and r["status"] == "partial" else ""}</div>' for r in rs)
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

FILES = ['refine/Shipped.antt', 'specs/Lib.antt', 'refine/Decode.antt', 'refine/Merkle.antt', 'refine/Statement.antt', 'specs/Lib.antt', 'refine/Gindex.antt', 'src/cached.rt', 'src/sha256.rt']
THEOREMS = [
    ('Ethereum\u2019s own types: we do what EthLib does',
     'pub deneb_mainnet_state : Matches E.deneb_mainnet_state (deneb_BeaconState false)\npub gloas_mainnet_signed_block : Matches E.gloas_mainnet_signed_block (gloas_SignedBeaconBlock false)\n… 50 more, one for each block and state from phase0 to Gloas, mainnet and minimal',
     'Read this one first. On the left is EthLib\u2019s own description of its beacon state, field names and all. On the right is the schema our library builds. Matches is six statements: we write what EthLib writes, refuse to write what it refuses, read what it reads and get the same value, read nothing it wouldn\u2019t, refuse for the same reason, and compute the same root.'),
    ('Encoding and decoding agree, for every schema',
     'pub typed_round_trip : (s : Schema) → RoundTrip s\npub typed_canonical : (s : Schema) → Canonical s',
     'Decode what you encoded and you get the value back. Encode what the decoder accepted and you get the same bytes back, so there is exactly one encoding of each value. This holds for nested containers, lists, vectors, bitfields, progressive types and unions, not for a list of test cases.'),
    ('Our decoder says yes and no exactly where EthLib does',
     'pub accepts_all : (ν : Naming) (s : Schema) → Shared s → Valid s → NativeSchema s → (b : List ℕ) → Bytes b → length b < 2 ^ 32\n    → (w : V.Value) → deserialize (desc ν s) (bytes b) ≡ Except-ok-con w → (read_value s b).0 × (embed (read_value s b).1 ≡ w)\npub refusals_all : … → deserialize (desc ν s) (bytes b) ≡ Except-error-con e → decode_kind s b ≡ some (kind e)',
     'When EthLib\u2019s deserializer accepts a byte string, ours accepts it and produces the same value. When EthLib refuses, ours refuses with the same kind of error. The packed record is proved to give the same verdict, and the native structs to accept and refuse the same bytes.'),
    ('Our hash tree root is EthLib\u2019s hash tree root',
     'pub roots_all : PairIsSha → (ν : E.Naming) (s : S.Schema) → C.Shared s → S.NativeSchema s → Widths s → Roots ν s',
     'For every schema in the domain, the root our tree builder computes equals EthLib\u2019s hashTreeRoot of the same value. The hash planner that the native structs and the packed record use, AVX-512 kernels included, is proved to compute the tree builder\u2019s root. That is the code we benchmark.'),
    ('A root commits to its value',
     'pub hash_tree_root_binding : (s : Schema) → C.Shared s → Valid s → NativeSchema s → M.Widths s →\n    (v1 v2 : Value) → Encodable s v1 → Encodable s v2 →\n    hash_tree_root s v1 ≡ hash_tree_root s v2 → (v1 ≡ v2) ⊎ Sha256Collision',
     'Two values of one schema with the same root are the same value, or you have found two different 64-byte messages with one SHA-256 hash. It assumes nothing about SHA-256; the proof hands you the collision. We prove it twice, once by carrying EthLib\u2019s theorem over and once from our own model, and instantiate it for the Deneb, Electra, Fulu and Gloas beacon states.'),
    ('Merkle proofs cannot lie without a collision',
     'pub branch_sound : … → Branch i x ys (root t) → HasRoot (lookup t i) x ⊎ Collision\npub multiproof_sound : … → Collect [] is ls hs (root t) → Located t is ls ⊎ Collision',
     'Say a light client holds a trusted state root and gets a branch for an index. If our verifier accepts, and that index exists in the state\u2019s tree, the leaf is the one really at that index, or the proof exposes a SHA-256 collision. The verifier only sees hashes, so knowing that the index exists is the caller\u2019s job. EthLib\u2019s verifier has the same contract.'),
    ('Generalized indices are EthLib\u2019s, at every input',
     'refine/Gindex.antt: depth, parent, child, concat, sibling, path, branch, helpers\n    each equal to EthLib\u2019s gindexDepth, gindexParent, …, getHelperIndices',
     'Each of our functions equals EthLib\u2019s at every input, and the code returns an overflow error exactly when the true result does not fit in 64 bits.'),
    ('A cached state gives the root a fresh one would',
     'pub fn hash_tree_root(&mut self, …) -> Result<[u8; 32], Error>\n    ensures { value self.new ≡ value self.old × … the contract of the plain struct\u2019s root … }',
     'Our cached lists and beacon states carry the same contracts as the plain ones, so after any run of edits, clones and roots they give the root you would get from scratch.'),
    ('SHA-256 is SHA-256, down to the AVX-512 instructions',
     'pub(crate) asm fn digests16(rows: &[u8; 1024], sched: &mut [u32; 1024], start: &[u32; 128], pad: &[u32; 1024], tail: &[u32; 144], out: &mut [u8; 512])\n    requires { Wide.Tail specs.constants pad.now tail.now }\n    ensures { … (out.new ≡ Wide.digests (Wide.compressed (Wide.compressed start.now s specs.constants) pad.now specs.constants)) }\n    for "x86-64-v4+vbmi2+vnni+vpopcntdq" { machine_code [ … ] }',
     'Our pair hash follows FIPS 180-4 and is proved equal to EthLib\u2019s SHA-256. The AVX-512 kernel below hashes sixteen pairs at once. Rattle checks its machine code against its x86 model instruction by instruction, and specs/Wide.antt proves that every lane of its result is the pair hash. The portable build runs the same function\u2019s Rattle body, which meets the same contract.'),
]

def wheel():
    """The proof wheel: site/assets/wheel.js holds the graph (tools/site/wheel.py)."""
    d = json.loads(open(os.path.join(ROOT, 'site/assets/wheel.js')).read()[len('window.WHEEL='):-1])
    import sys; sys.path.insert(0, os.path.join(ROOT, 'tools')); import glob, theorems
    lemmas = sum(1 for f in glob.glob(os.path.join(ROOT, 'proofs/*.antt')) for _ in theorems.declarations(open(f).read()))
    n, links = len(d['names']), sum(map(len, d['edges']))
    dot = lambda c, t: f'<span><b style="background:{c}"></b>{t}</span>'
    return f"""<h2 id="wheel-title">Everything the code rests on, in one picture</h2>
<p>Each dot is a declaration the checker accepted. The red ones in the middle are the {len(d['fns']):,} public promises of our code: the contracts of its functions and the models of its types. Within a slice, the further out a dot is, the more steps it is from the code. Bigger dots are used by more of the others.</p>
<div class="legend">{dot('var(--signal)', 'our code’s contracts')}{dot('var(--accent)', 'our model of SSZ')}{dot('var(--highlight)', 'proofs that it is EthLib’s')}{dot('var(--info)', 'EthLib')}{dot('var(--line-strong)', 'base libraries')}<span><b style="background:#b98a2f;border-radius:0;transform:rotate(45deg)"></b>main theorems</span></div>
<div class="fig"><div class="wheel"><canvas id="wheel" role="img" aria-label="Wheel of {n:,} checked declarations around the code"></canvas><div id="wheel-tip" hidden></div></div>
<div id="wheel-heads" role="group" aria-label="Show what a theorem rests on"></div><p id="wheel-say" class="muted" aria-live="polite"></p>
<div class="cap">{n:,} dots and {links:,} links, from the checker’s own listing. The parts it derives from one declaration share a dot. Another {lemmas:,} lemmas tie the code to its contracts. They aren’t drawn, because Rattle checks them when it builds the code.</div></div>
<script src="assets/wheel.js"></script><script src="assets/wheel-view.js"></script>"""

def shipped():
    """refine/Shipped.antt as a grid: one cell for each type and preset, six squares for the six statements of Matches."""
    import re
    names = re.findall(r'^pub (\w+)_(mainnet|minimal)_(\w+) : Matches', open(os.path.join(ROOT, 'refine/Shipped.antt')).read(), re.M)
    kinds = [('block', 'Block'), ('signed_block', 'Signed block'), ('state', 'State'), ('envelope', 'Payload envelope'), ('signed_envelope', 'Signed envelope')]
    kinds = [k for k in kinds if any(n == k[0] for _, _, n in names)]
    known = {k for k, _ in kinds}
    assert all(n in known for _, _, n in names), sorted({n for _, _, n in names} - known)
    six = ('writes the same bytes', 'refuses to write the same values', 'reads the same value', 'reads all that EthLib reads', 'refuses to read for the same reason', 'the same root')
    head = '<tr><th></th>' + ''.join(f'<th>{b}</th>' for _, b in kinds) + '</tr>'
    body = ''
    for f in sorted({f for f, _, _ in names}, key='phase0 altair bellatrix capella deneb electra fulu gloas'.split().index):
        for p in ('mainnet', 'minimal'):
            body += f'<tr><th>{f.capitalize()} <span class="muted">{p}</span></th>' + ''.join('<td>' + (''.join(f'<i title="{s}"></i>' for s in six) if (f, p, k) in names else '') + '</td>' for k, _ in kinds) + '</tr>'
    return f"""<style>.shp td i{{display:inline-block;width:13px;height:13px;background:var(--accent);border-radius:2px;margin-right:3px}}.shp td,.shp th{{padding:6px 14px 6px 0;white-space:nowrap;text-align:left;font-size:14px}}.shp th{{font-weight:400}}</style>
<div class="fig scroll"><table class="shp">{head}{body}</table></div><p class="cap">Each square is a checked statement about one type: {', '.join(six)}. {len(names)} types, {6 * len(names)} statements. Payload envelopes are new in Gloas.</p>"""

def proofs_page():
    libs, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    chart, covered, counts, total = coverage_chart(coverage(None))
    breaks = [r for r in results if r['id'] not in CONTROL]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    eth, model, ref = libs['ml'], libs['Rattle'], libs['Refine']
    thms = ''.join(f'<div class="thm"><h3>{esc(t)}</h3><p>{esc(w)}</p><details{" open" if i == 0 else ""}><summary>The statement</summary><pre>{esc(s)}</pre></details><div class="muted" style="font-size:13px">In <a href="{GH}/{f}"><code>{f}</code></a></div></div>' for i, ((t, s, w), f) in enumerate(zip(THEOREMS, FILES)))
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
<p class="lede">A proof checker has compared rattle-ssz with EthLib, Ethereum’s SSZ specification in Lean. This page says what is proved, what isn’t, and how to check it yourself.</p>
<div class="keys">
 <div class="key"><div class="v num">{nnot} of {ndecl:,}</div><div class="d">declarations rejected by the checker, across {nmods} modules</div></div>
 <div class="key"><div class="v num">{covered} of {total - counts["not_applicable"]}</div><div class="d">EthLib proven-property groups that hold for our code in full; {counts["model"]} more for our model only{f", {counts["partial"]} in part" if counts["partial"] else ""}</div></div>
 <div class="key"><div class="v num">{caught} of {len(breaks)}</div><div class="d">planted bugs caught by the checks</div></div>
 <div class="key"><div class="v num">{len(axioms)}</div><div class="d">axioms, the standard base of classical math</div></div>
</div>

<h2>Three layers, each checked against the one above</h2>
<p>The proof runs from EthLib down to the code that Rattle builds. The checker reads every step, EthLib’s own proofs included. We left out two of its modules that we don’t use, its random-oracle bounds and its typed values. The rest of the count is base libraries.</p>
<div class="fig layers">
 <div class="layer"><div class="n">EthLib, Ethereum\u2019s SSZ specification</div><div class="c">{eth[1]:,} declarations</div><div class="w">ethereum/EthLib at 91199f4, translated from Lean and rechecked here. Its README calls it \u201ca foundation for a later implementation-refinement proof\u201d.</div></div>
 <div class="link">{ARROW}<div><b>{ref[1]:,} declarations of refinement</b> show our model agrees with EthLib: encoding, decoding and its errors, roots, Merkle proofs, indices, defaults and JSON.</div></div>
 <div class="layer"><div class="n">Our mathematical model of SSZ</div><div class="c">{model[1]:,} declarations</div><div class="w">What encode, decode and hash mean, written as math, with the lemmas about them.</div></div>
 <div class="link">{ARROW}<div><b>Contracts on {contracted:,} functions</b> say what each one computes in terms of the model, and Rattle proves every one. Most of the other {fns - contracted:,} fill in a trait, whose contract they must meet. Rattle proves memory safety and freedom from panics for all {fns:,}, and termination for {total_fns:,}.</div></div>
 <div class="layer"><div class="n">The Rust code that runs</div><div class="c">{fns:,} functions</div><div class="w">Including the generated structs, the cached states, the hash planner and {asm - 1} AVX-512 SHA-256 kernels proved at the level of machine instructions.</div></div>
</div>

<h2>Every beacon block and state, against EthLib’s own</h2>
<p>EthLib describes Ethereum’s containers itself. For each block and state we prove that our library does what EthLib does on its own description, with nothing left to assume about the type.</p>
{shipped()}

<h2>The theorems that matter</h2>
<p>These nine carry the weight. Open one to see it as the checker reads it, trimmed where it gets long.</p>
{thms}

<h2 id="coverage">How much of EthLib this reaches: {covered} of {total - counts["not_applicable"]} property groups hold for the code in full</h2>
<p>EthLib\u2019s README lists what its proofs establish, in {total} groups. For each one, we asked whether it holds for our code. \u201cInherited\u201d means a refinement theorem carries EthLib\u2019s own proof over to us. \u201cOur own proof\u201d means we prove the same property directly and tie it to the code. One group, how many hashes a tree takes, holds for our model only, because a contract speaks of a function\u2019s result and not of its steps. Our schemas have no field names, so some theorems name fields by a rule of ours. The appendix says where, row by row.</p>
<div class="fig">{chart}<div class="cap">The two typed-value groups are about EthLib\u2019s Lean type classes, which have no counterpart in a schema-driven library. Full theorem names are in the <a href="appendix.html#coverage">appendix</a>.</div></div>

<h2 id="tamper">We planted {len(breaks)} bugs, and the checks caught all {caught}</h2>
<p>To test the checks, we copied the published code, made one change at a time and ran them again. The unchanged copy passes, as a control.{hint} A bug counts as caught only if the check fails at the promise it breaks. We wrote that reason down before the run, except for two of the cached-state bugs and two about presets, where we read the log afterwards. One needs a caveat. The Fulu state that counts its slashings by the wrong name first broke a generated proof that mentions the name. With that corrected, <a href="{GH}/docs/evidence/presets/README.md">a shorter trial</a> still refused it for the right reason.</p>
<div class="scroll"><table class="t"><tr><th>What we broke</th><th>Caught by</th><th>Result</th></tr>{rows}</table></div>
<p class="muted">The exact diffs and the checker\u2019s error messages are in the <a href="appendix.html#tamper">appendix</a>.{stale}</p>

<h2 id="audit">You only have to read the statements</h2>
<p>The checker reads the proofs, so a reviewer reads what is claimed. Start with these three files.</p>
<div class="scroll"><table class="t"><tr><th>File</th><th>What it says</th></tr>
<tr><td><a href="{GH}/refine/Shipped.antt"><code>refine/Shipped.antt</code></a></td><td>For each beacon block and state, that we do what EthLib does</td></tr>
<tr><td><a href="{GH}/specs/Lib.antt"><code>specs/Lib.antt</code></a></td><td>What encoding, decoding and hashing mean, in a few hundred lines to compare with the SSZ specification</td></tr>
<tr><td><a href="{GH}/src/lib.rt"><code>src/lib.rt</code></a></td><td>What each public function promises, in those terms</td></tr></table></div>
<p>Then run two commands. <code>tools/check-spec.sh</code> checks the mathematics and must say that nothing was rejected. <code>bazel test</code> builds the code, which is when Rattle proves the contracts. A script, <code>tools/theorems.py</code>, compares every public promise of two commits word for word, so none can be weakened quietly.</p>
<p>An AI agent also read the public statements as a skeptic. It found three contracts that allowed wrong code, though ours was right. They are fixed, and its <a href="{GH}/docs/audit-2.md">whole report</a> is in the repository. It is no substitute for a person’s reading.</p>

<h2 id="trust">What the proofs don’t cover</h2>
<div class="board">
<div><h3>Outside the proof</h3><ul>
<li><b>Speed, memory and stack</b>We measure the first and test the others. A schema nested very deep, or too large an input, can still abort the process.</li>
<li><b>Always finishing</b>Proved for {total_fns:,} of {fns:,} functions. The other {fns - total_fns} are right whenever they return.</li>
<li><b>Legacy unions, and data of 4 GiB or more</b>Our own model covers them. EthLib has no legacy unions, and the theorems against it stop at 4 GiB.</li>
<li><b>The Cargo crate</b>rustc doesn’t check proofs. <a href="{GH}/docs/rustc-crate.md">What you trust there</a></li></ul></div>
<div><h3>What you trust</h3><ul>
<li><b>Rattle</b>Its checker with fast arithmetic built in, its front end, and its models of x86 and Linux.</li>
<li><b>The translation of EthLib</b>From Lean, by Rattle’s translator with our small patches. The checker proves the translated theorems. Nothing proves they mean what the Lean ones mean.</li>
<li><b>EthLib as the reading of the English specification</b>Two checks on that: 49,708 official test cases over 406 types, and every schema that the Python specification has, compared with it.</li>
<li><b>Three axioms</b>The usual ones of classical mathematics, used to tie our model to EthLib. Rattle’s authors expect its logic to be consistent with them, but nobody has proved it.</li></ul></div>
</div>"""

LIMITS = [
    ('Outsiders have only begun to test it.', 'The first reader who did reported eight problems, half of them about time or memory on hostile input. All eight are fixed. Our own search for more of the kind then found a dozen, mostly under unusual types, and the ones left are <a href="https://github.com/parithosh/rattle-ssz/blob/main/docs/what-is-proved.md#known-costs">in the docs</a>. <a href="https://github.com/parithosh/rattle-ssz/issues">The eight</a>'),
    ('No client ships it.', 'It is days old.'),
    ('You trust what checks it.', 'Rattle’s checker and its model of the CPU, the translator from Lean, and EthLib’s reading of the specification. <a href="proofs.html#trust">The full list</a>'),
    ('An ordinary Rust build isn’t a proved build.', 'rustc can’t check our proofs, and the crate picks its SHA-256 code at run time from code that is tested, not proved.'),
    ('libssz still wins some.', 'Mostly decoding small states. <a href="performance.html">Every loss is on the chart</a>'),
    ('dynamic-ssz checks Merkle proofs faster.', 'By 1.2 to 3.6 times, and it makes a multiproof 5.7 to 7.8 times faster. Building the tree and making a single proof are faster with us. <a href="dynamic.html#slower">The numbers</a>'),
    ('Silver updates a cached state faster.', 'Silver is Gattaca’s client. After a real block it needs 2.6 ms and we need 7.0. Lighthouse needs 79.'),
]

def index_page(t, libs, s):
    import network
    libsv, (nlibs, nmods, ndecl, nnot), axioms, results = evidence()
    g = against_libssz(); f, tie, slow = tally(g); n = f + tie + slow
    st = [med([r for _, r in rs]) for name, rows in g if name == 'Root' for lab, rs, _ in rows if 'states' in lab]  # the median of each fork's states
    bl = [med([r for _, r in rs]) for name, rows in g if name == 'Decode' for lab, rs, _ in rows if 'block' in lab]
    breaks = [r for r in results if r['id'] not in CONTROL]
    caught = sum(r['verdict'] == 'rejected' for r in breaks)
    live = network.headline(); net, blocks, plain, ours = live[0]; seen = sum(x[1] for x in live)
    limits = ''.join(f'<li><b>{esc(a)}</b>{b}</li>' for a, b in LIMITS)
    return f"""<h1>An SSZ library with a proof, fast enough to run a client</h1>
<p class="lede">rattle-ssz encodes, decodes and hashes Ethereum’s data. It is written in Rattle, a dialect of Rust whose compiler checks proofs, and is proved to do what EthLib says. EthLib is Ethereum’s SSZ specification in Lean. Lighthouse followed mainnet and a testnet on it for a night, and imported blocks faster than on its own code.</p>
<div class="keys">
 <div class="key"><div class="v num">{ndecl:,}</div><div class="d">declarations checked by machine, {nnot} rejected</div></div>
 <div class="key"><div class="v num">−{100 * (1 - ours / plain):.0f}%</div><div class="d">time to import a block in Lighthouse on {net.lower() if net == "Mainnet" else net}. No root differed over {seen:,} live blocks, testnet included</div></div>
 <div class="key"><div class="v num">{f + tie} of {n}</div><div class="d">comparisons where we match or beat libssz: {f} faster, {tie} level, {slow} slower</div></div>
 <div class="key"><div class="v num">49,708</div><div class="d">official test cases passed, on every fork from phase0 to Gloas</div></div>
</div>

{wheel()}

<h2>Three questions people ask first</h2>
<div class="readers">
 <div class="reader"><h3>Is the proof worth anything?</h3><p>It covers the code that Rattle builds, down to the AVX-512 instructions that compute SHA-256, and it is tied to a specification we didn’t write. We planted {len(breaks)} bugs, and the checks caught {caught}. An AI agent also read our public statements as a skeptic, which doesn’t replace a person’s reading, and <a href="https://github.com/parithosh/rattle-ssz/blob/main/docs/audit-2.md">what it found is public</a>. <a href="proofs.html">The proofs</a></p></div>
 <div class="reader"><h3>Can it do what dynamic-ssz does?</h3><p>Most of it: presets at run time, streaming, views, progressive types, unions, proofs. It can’t be called from Go. <a href="dynamic.html">Feature by feature</a></p></div>
 <div class="reader"><h3>Is it fast?</h3><p>It hashes states in {min(st):.2f} to {max(st):.2f} of libssz’s time, decodes blocks in {min(bl):.2f} to {max(bl):.2f} of it, and hashes blocks in about the same time. libssz decodes some small states a little faster. <a href="performance.html">Every number</a></p></div>
</div>

<h2>On a live network</h2>
<p>Two Lighthouse nodes followed {'mainnet' if net == 'Mainnet' else net + ', a public testnet'}, on one machine. Each dot is a block. rustc built our library here, so this isn’t the proved machine code. <a href="network.html">More about the run</a></p>
<div class="fig">{network.teaser()}</div>

<h2>Against libssz, the fastest rival</h2>
<div class="fig">{forkheat(g)}<div class="cap">How much faster or slower we are than libssz, by the median over that kind of input. Level is within 3%.</div></div>

<h2 id="new">New on 23 December</h2>
{new_section()}

<h2>What it isn’t yet</h2>
<div class="board"><ul style="grid-column:1/-1;max-width:760px">{limits}</ul></div>"""

def new_section():
    import performance
    return f'''<p><b>Small blocks decode about twice as fast, and real ones 1.25 to 1.56 times.</b> Our structs now read each field from its known place, and no longer build lists of offsets first. Every check on the input stayed, and no theorem changed.</p>
<div class="fig">{performance.newer()}<div class="cap">The proved build from the end of 23 December against the one from its start, medians of 12 paired rounds for blocks and 24 for states, or 60 for decoding the small states. Level is within 3%.</div></div>
<div class="readers">
 <div class="reader"><h3>Any network’s sizes</h3><p>Load a preset file, and the same native structs take its sizes. It is proved for every fork, and checked on 166,000 cases under a preset that shares no number with mainnet.</p></div>
 <div class="reader"><h3>Bigger states hash faster</h3><p>With a million validators, a state’s root takes 18% less time on one core than the day before. Eight cores make it up to {performance.eight()} times as fast as one. <a href="performance.html#threads">By thread count</a></p></div>
 <div class="reader"><h3>More fuzzing</h3><p>All of this has been fuzzed too, with no wrong answer and no crash. <a href="adoption.html#fuzzing">What we ran</a></p></div>
</div>'''

BLOCKERS = [
    ('Keep your own types', 'ok', 'Tested', 'Derive macros and traits with the names of ethereum_ssz and tree_hash. The code they generate isn’t proved, but it calls proved functions. On 1,040,584 inputs over all 307 of our structs, it matched the proved structs every time. You write each limit yourself.'),
    ('Every container', 'ok', 'Proved', 'All 387 that have official test vectors, each fork’s counted, from phase0 to Gloas, and the blinded and builder ones since Deneb.'),
    ('Networks with sizes of their own', 'ok', 'Proved', 'Native structs take a preset file at run time. Cached states and reading without decoding know mainnet and minimal only.'),
    ('A state that remembers its hashes', 'ok', 'Proved', 'Lists and whole beacon states that rehash only what changed.'),
    ('Reading without decoding', 'ok', 'Proved', 'Check a gossip message and read its fields before building anything.'),
    ('Stable Rust', 'ok', 'Done', 'Version 1.88 or later, 64-bit only.'),
    ('The fastest hashing each CPU has', 'ok', 'Tested', 'Picked at run time: AVX-512, SHA extensions or AVX2 on x86, SHA extensions on ARM.'),
    ('Errors that say where', 'part', 'Partly', 'They give the offset or the length that was wrong, not the name of the field.'),
    ('Published crates with versions', 'no', 'Not yet', 'You build the crates from this repository.'),
    ('Time in production', 'no', 'None', 'No client ships it yet.'),
]

def adoption_page():
    bl = ''.join(f'<tr><td>{esc(a)}</td><td><span class="pill {k}">{esc(p)}</span></td><td>{esc(b)}</td></tr>' for a, k, p, b in BLOCKERS)
    ms = lambda v: f'{v:g} ms'
    lh = panels([
        ('State root after the block', '', hbars([('Lighthouse', 33.5), ('with ours', 4.9)], us=('with ours',), fmt=ms)),
        ('Applying the block', 'reads and writes of the state', hbars([('Lighthouse', 26.9), ('with ours', 15.1)], us=('with ours',), fmt=ms)),
        ('Whole block, signatures too', 'what an operator notices', hbars([('Lighthouse', 87.6), ('with ours', 45.9)], us=('with ours',), fmt=ms)),
        ('Root, nothing changed', '', hbars([('Lighthouse', 0.33), ('with ours', 0.21)], us=('with ours',), fmt=ms)),
        ('Root after 75,000 writes', 'validators all over the list', hbars([('Lighthouse', 449), ('with ours', 239)], us=('with ours',), fmt=ms)),
        ('32 empty slots and an epoch', '', hbars([('Lighthouse', 1240), ('with ours', 640)], us=('with ours',), fmt=lambda v: f'{v / 1000:.2f} s'))], 280)
    return f"""<h1>Lighthouse runs on it, and one real block took about half the time</h1>
<p class="lede">Lighthouse keeps its own types and derives our traits for them. Its state holds our cached lists.</p>

<h2 id="lighthouse">One real mainnet block through Lighthouse</h2>
<div class="fig">{lh}<div class="cap">Lighthouse v8.3.3 and mainnet’s state with 2.4 million validators, both versions in one session, built by ordinary rustc. Blocks on two cores, medians of fourteen. The 75,000 writes compare the two list types on their own, measured once.</div></div>
<p>One thing is slower. A walk that writes to every validator takes 289 ns each, against 175.</p>
<p>The state after the block is byte for byte the same. Lighthouse’s type and store tests pass, and so do its consensus spec tests, on mainnet with real signatures too. On 181,040 test vectors and damaged inputs, both versions gave the same verdict and digest.</p>
<p>An earlier build of the swap also passes Lighthouse’s network tests, and <a href="network.html">followed two live networks</a>. One beacon_chain test fails with it, because it expects writes to a list to wait before they apply, and ours apply at once.</p>
<p>A second client builds on it too. Ream needed four lines in its Cargo.toml, and passes the same spec tests as before. A third, SSV’s Anchor, builds with five changed lines and passes all 1,030 of its tests. The <a href="{GH}/docs/client-swap.md">full report</a> has every number and what we didn’t run.</p>

<h2 id="blockers">It has most of what a client asks for</h2>
<div class="scroll"><table class="t"><tr><th></th><th></th><th></th></tr>{bl}</table></div>

<h2>Where it already makes sense</h2>
<h3>As a referee for other libraries</h3>
<p>Fuzz your library against ours. Where the two disagree, look at your side first. <a href="proofs.html#trust">The list of what we trust</a> says what else it could be. You don’t have to switch anything.</p>
<h3>Where a wrong answer is expensive</h3>
<p>Light clients and bridges that verify Merkle proofs, and anything that decodes bytes from strangers.</p>

<h2 id="fuzzing">Fuzzing found no wrong answers</h2>
<p>Proofs don’t cover speed, memory or stack use, so that is where we aimed the fuzzers. They found seven problems and no wrong answer. All were about speed, memory or stack use: a streamed block with 65,536 empty transactions took 4.3 seconds and now takes 15 ms, and hashing 262,144 tiny transactions took over 600 MB and now takes 60 to 90 MB. Six are fixed. The seventh, a crash on a schema nested tens of thousands of levels deep, is documented.</p>
<p>On 23 and 24 December we fuzzed the newest parts: presets, hashing on several threads, the older forks and the faster block code. That took over eight million runs on our own machines and nearly nine hours on a fuzzing service, with no wrong answer and no crash. On about 7,000 damaged inputs, the new code gives the same errors as the old.</p>
<p>To test the fuzzers, we planted about 90 bugs. They still miss two that we made to be hard. One gives a wrong hash only when eight bytes equal one chosen number. The other refuses a list only when its five offsets stand in one exact relation. The proof doesn’t depend on luck like that.</p>"""

METHODS = """<p>Everything ran on one Amp orb: an Intel Xeon (Ice Lake) at 2.6 GHz with AVX-512, 2 virtual CPUs and 4 GB of memory. Each timed process had one CPU to itself. It is a cloud machine, so its speed drifts by up to 10% between runs. The comparison with Silver and the roots of run-time schemas are from an earlier build, 33277dc.</p>
<p><strong>Against libssz, dynamic-ssz and Silver</strong> we ran paired rounds: every contestant once per round, in rotating order, for 8 to 12 rounds. A ratio is taken within each round, so drift hits both sides alike. libssz was built twice, for the native CPU and without AVX, and the faster build of each round counts. For roots only the build without AVX ran, because it is over 30 times faster here. The dynamic-ssz rounds ran on 28 December, our f7a950d against its v1.5.0, on a larger machine with the same CPU. Its tree, proof and stream rows are of our 173f3b3, run on 1 January.</p>
<p><strong>Against all libraries</strong> each one ran on its own, 10 samples of at least a second per case, on the same machine. Ours ran on 24 December, and the others two days before. Don\u2019t read anything into differences under 10% there.</p>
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
                row = d[(c, op)]; ours = next(k for k in (REL + '-structs', '33277dc-structs', '0ebda3d-structs', 'ours-structs', 'structs') if k in row)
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
<p>Nanoseconds per operation, median of 10 samples, with the ratio to the fastest library in each case. Ours is commit {REL}. Each Rust library shows its faster build.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th>Operation</th><th>Library</th><th class="n">ns</th><th class="n">vs best</th></tr>{raws}</table></div>
<h2 id="checker">What the checker read</h2>
<p>One run of tools/check-spec.sh on commit {os.environ.get('EVIDENCE', '6274fa8')}: {ndecl:,} declarations in {nmods} modules and {nlibs} libraries, {nnot} rejected, with axioms {", ".join(axioms)}.</p>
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
tools/check-forks.sh FIXTURES                                           # 49,708 consensus fixtures
REPO=$PWD RATTLE=RATTLE ETHLIB=ETHLIB_TREE CLIMB=WORKDIR \\
    python3 tools/evidence/tamper.py HEAD OUT                           # the planted bugs
# The benchmark: docs/bench-final/measure.sh on branch bench-final</pre>"""

def pages(t, libs, s):
    return {'index.html': ('Overview', index_page(t, libs, s)),
            'proofs.html': ('Proofs', proofs_page()),
            'adoption.html': ('Using it', adoption_page()),
            'appendix.html': ('Appendix', appendix_page(t, libs, s))}
