"""The page next to dynamic-ssz: what each can do, how fast, and how far each proof reaches."""
from build import REL, SRC, US, CASES, OPS, CNAME, ONAME, LIBSSZ, esc, raw, ratio, time_of, hbars, panels, fmt_ns, css_vars

O = REL + '-structs'
# (what, ours, how ours works, theirs, how theirs works); ours: proved | tested | no, theirs: yes | part | no
FEATURES = [
    ('Types', [
        ('Every SSZ type, progressive ones too', 'proved', '', 'yes', ''),
        ('Legacy and compatible unions', 'proved', 'refuses incompatible options', 'yes', 'compatibility is yours to check'),
        ('Types that contain themselves', 'proved', 'you give the depth limit', 'yes', ''),
        ('Signed integers, floats, big integers, optionals', 'proved', 'opt-in, not inside progressive types or unions', 'yes', 'opt-in, anywhere'),
        ('Your own native types', 'tested', 'derive macros over proved functions', 'yes', 'any Go struct, or generated code'),
        ('Ethereum’s types, ready to use', 'proved', 'every container from phase0 to Gloas', 'no', 'you bring the structs'),
    ]),
    ('Presets', [
        ('One type for mainnet and minimal', 'proved', 'native structs and run-time schemas', 'yes', ''),
        ('Any custom preset, at run time', 'proved', 'the same structs, or run-time schemas; not views or cached states', 'yes', 'the same Go types'),
        ('Size expressions in tags', 'proved', 'its rules as we read them, for numbers below 2^128, with two rare exceptions in the docs', 'yes', ''),
        ('Preset files', 'proved', '', 'part', 'you load the file'),
        ('Several schemas over one value', 'proved', 'on run-time values', 'yes', ''),
    ]),
    ('Reading and writing', [
        ('Streaming in and out', 'proved', 'on run-time values', 'yes', ''),
        ('Read fields without decoding', 'proved', '', 'no', ''),
        ('JSON as the specification maps it', 'proved', 'participation flags before Gloas are hex, as in EthLib, unless you ask for numbers', 'no', ''),
        ('Decode into a value you already have', 'no', '', 'yes', 'reuses its memory'),
        ('Errors that name the field', 'no', '', 'yes', ''),
    ]),
    ('Merkle trees', [
        ('Proofs and multiproofs, overlapping ones too', 'proved', '', 'yes', ''),
        ('A field’s generalized index from its path', 'proved', '', 'no', ''),
        ('Choose the hash function', 'proved', 'per call, on run-time values', 'yes', 'per call on main; v1.4.0 needs your own hasher'),
        ('A hash for one type only', 'no', '', 'part', 'on main, not released'),
        ('Cached states that rehash what changed', 'proved', '', 'part', 'a type can supply its own cached root'),
        ('Hash on several cores', 'proved', 'states, right whenever it returns', 'yes', ''),
    ]),
    ('Around it', [
        ('Call it from Go', 'no', '', 'yes', ''),
        ('In production', 'no', '', 'yes', 'across Ethereum tooling'),
    ]),
]
LOOK = {'proved': ('Proved', 'background:var(--accent);color:var(--on-accent)'), 'tested': ('Tested', 'background:color-mix(in srgb,var(--accent) 28%,var(--bg));color:var(--fg)'),
        'yes': ('Yes', 'background:var(--line-strong);color:var(--fg)'), 'part': ('Partly', 'background:var(--sunken);color:var(--fg)'), 'no': ('No', 'border:1px dashed var(--line-strong);color:var(--fg-muted)')}
CSS = """<style>.ft{display:grid;grid-template-columns:minmax(0,1.5fr) minmax(0,1fr) minmax(0,1fr);gap:3px 6px;font-size:14px;align-items:stretch}
.ft .h{font-weight:600;padding:0 0 4px}.ft .g{grid-column:1/-1;margin:18px 0 2px}.ft .w{padding:7px 0}.ft .c{padding:7px 10px;border-radius:3px;line-height:1.35}.ft .c small{display:block;font-size:12px;opacity:.85}
.ch{display:grid;grid-template-columns:minmax(110px,190px) repeat(3,minmax(0,1fr));gap:6px;font-size:14px}.ch>div{padding:10px 12px;border-radius:3px;line-height:1.35}.ch .r{padding-left:0;font-weight:600}.ch small{display:block;font-size:12px;opacity:.85}
@media(max-width:640px){.ch{grid-template-columns:repeat(3,minmax(0,1fr))}.ch>div:nth-child(4n+1){grid-column:1/-1;padding:6px 0 0}.ft,.ch{font-size:12px}.ft .c,.ch>div:not(:nth-child(4n+1)){padding:6px;overflow-wrap:anywhere}.ch small{font-size:11px}}</style>"""

def matrix():
    cell = lambda k, note: f'<div class="c" style="{LOOK[k][1]}">{LOOK[k][0]}{f"<small>{esc(note)}</small>" if note else ""}</div>'
    out = f'<div class="h"></div><div class="h us">rattle-ssz</div><div class="h">dynamic-ssz</div>'
    for g, rows in FEATURES:
        out += f'<div class="g caps">{esc(g)}</div>' + ''.join(f'<div class="w">{esc(a)}</div>{cell(b, c)}{cell(d, e)}' for a, b, c, d, e in rows)
    return f'<div class="ft">{out}</div>'

def chain():
    P, T, N = LOOK['proved'][1], LOOK['tested'][1], LOOK['no'][1]
    c = lambda st, t, n='': f'<div style="{st}">{t}{f"<small>{n}</small>" if n else ""}</div>'
    return ('<div class="ch"><div></div><div class="r">Model is EthLib’s</div><div class="r">Code is the model</div><div class="r">Machine code is the code</div>'
            '<div class="r us">rattle-ssz</div>' + c(P, 'Proved', 'every SSZ schema but legacy unions') + c(P, 'Proved', 'every function in Rattle. Code from our derive macros is tested') + c(P, 'Proved', 'by Rattle’s compiler. In the crate, rustc and some hashing code are trusted instead') +
            '<div class="r">dynamic-ssz <small style="font-weight:400">draft PR #272</small></div>' + c(P, 'Proved', 'per type, and the hasher') + c(T, 'Tested', 'millions of comparisons, and planted bugs') + c(N, 'Trusted', 'the Go compiler') + '</div>')

def counts():
    f = [r for _, rows in FEATURES for r in rows]
    theirs = [r for r in f if r[3] != 'no']
    return len(f), len(theirs), [r[0] for r in theirs if r[1] == 'no']

def slower():
    """Everything beside decode, encode and root, from docs/evidence/parity/summary.csv: our time over its generated code."""
    import csv, os
    rs = {(r['op'], r['case']): r for r in csv.DictReader(open(os.path.join(os.path.dirname(__file__), '../../docs/evidence/parity/summary.csv'))) if r['library'] == 'rattle-ssz' and r['against'] == 'generated@v1.4.0'}
    ops = [('Prove', 'Make one proof, tree at hand'), ('VerifyMany', 'Check a multiproof of three'), ('Tree', 'Build the tree for proofs'), ('Verify', 'Check one proof'), ('ProveMany', 'Make a multiproof of three'), ('UnmarshalReader', 'Decode from a stream'), ('MarshalWriter', 'Encode to a stream')]
    cols = [('Deneb block', ('block-mainnet',)), ('Gloas block', ('gloas-block-1',)), ('Deneb state', ('state-mainnet', 'state-minimal'))]
    out = '<tr><th></th>' + ''.join(f'<th colspan="2">{c}</th>' for c, _ in cols) + '</tr>'
    for op, name in ops:
        cells = ''
        for _, cs in cols:
            r = next(rs[(op, c)] for c in cs if (op, c) in rs); v = float(r['ratio_median'])
            c, a = ('var(--accent)', 80) if v < 0.97 else ('var(--highlight)', min(85, 25 + 22 * v ** 0.5))
            cells += f'<td style="background:color-mix(in srgb,{c} {a:.0f}%,var(--bg));color:{"var(--on-accent)" if a > 58 else "var(--fg)"}">{f"{v:.0f}" if v >= 10 else f"{v:.2g}"}×</td><td class="n">{fmt_ns(float(r["median_ns"]))}</td>'
        out += f'<tr><th>{esc(name)}</th>{cells}</tr>'
    return f'<div class="scroll"><table class="hm wide">{out}</table></div>'

def page(t):
    from content import GH
    g = raw(SRC[0])
    rs = [ratio(g[k], O, ('dynamic-ssz',)) for k in g if 'dynamic-ssz' in g[k]]
    by = {o: [ratio(g[k], O, ('dynamic-ssz',)) for k in g if 'dynamic-ssz' in g[k] and k[1] == o] for o in OPS}
    items = []
    for name, case in (('block', 'gloas-block-1'), ('17 MB state', 'gloas-state-big')):
        for o in OPS:
            items.append((f'{ONAME[o]}: Gloas {name}', '', hbars([(US, time_of(g[(case, o)], O)), ('dynamic-ssz', time_of(g[(case, o)], 'dynamic-ssz'))])))
    den = [(f'{ONAME[o]}: {CNAME[c].lower()}', '', hbars([(US, t[(US, c, o)]), ('generated code', t[('dynamicssz-codegen', c, o)]), ('reflection', t[('dynamicssz-reflection', c, o)])])) for c in ('block-mainnet', 'state-mainnet') for o in OPS]
    n, nt, missing = counts()
    band = lambda o: f'{min(by[o]):.2f} to {max(by[o]):.2f}'
    return f"""{CSS}<h1>We do most of what dynamic-ssz does, and prove it</h1>
<p class="lede">dynamic-ssz takes any type and any preset at run time, and is the most complete SSZ library we know. We used it as the list of what to build. It has {nt} of the {n} features below, some in part. We have {nt - len(missing)} of those {nt}, and {n - nt} more.</p>
<div class="fig">{matrix()}<div class="cap">“Proved” means that a theorem ties the code to our model. The library features that EthLib doesn’t define, such as views and streaming, are proved against our own definitions. “Tested” code isn’t proved, but calls code that is.</div></div>

<h2 id="agree">On 14.3 million inputs, the two libraries never disagreed</h2>
<p>We drew 27,300 random schemas and gave both libraries the same values and damaged bytes, through its generated code, its reflection and both of its stream readers. Verdict, value, bytes and root were the same each time. Neither crashed. <a href="{GH}/docs/evidence/parity/README.md">How it was run</a>.</p>

<h2 id="speed">On one core we take {min(rs):.2f} to {max(rs):.2f} of its time on Gloas</h2>
<p>Decoding takes {band('Unmarshal')} of its time, encoding {band('Marshal')} and roots {band('HashTreeRoot')}. These are the ranges over all {len(rs)} comparisons, against its generated code, the faster of its two paths. Go collects garbage and Rust doesn’t, so part of this is the language.</p>
<div class="fig">{panels(items, 280)}</div>
<h3>Its own benchmark, on Deneb</h3>
<div class="fig">{panels(den, 280)}<div class="cap">Its reflection path needs no generated code and takes any struct.</div></div>

<h2 id="slower">It is faster at making and checking proofs, and at streaming</h2>
<p>Each cell is our time over dynamic-ssz’s, with our own time beside it. Below 1 we are faster. Our proved code hashes a single pair in about 0.47 µs, against 0.13, because it can’t use the CPU’s SHA instructions. That makes checking a proof slow. Our streams go through a tree of run-time values, and its streams work on structs.</p>
<div class="fig">{slower()}<div class="cap">Against its generated code, v1.4.0, on one core. Our build here is feb643e, a few merges before the release.</div></div>

<h2 id="proofs">It proves models of its code, and we prove the code</h2>
<p>dynamic-ssz’s author has a <a href="https://github.com/pk910/dynamic-ssz/pull/272">draft pull request</a> that proves Lean models of its codecs and its hasher right, against the same EthLib. Go has no verifier that could read the code, so tests hold the code to the models. Ours is written in a language with a proof checker, so the code itself is what is proved.</p>
<div class="fig">{chain()}</div>"""
