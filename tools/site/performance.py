"""The performance page: who is faster at what, from the raw rounds."""
import csv, os
from collections import defaultdict
from build import (US, CASES, OPS, CNAME, ONAME, DATA, LIBSSZ, esc, med, fmt_ns, lang, raw, ratio, time_of, against_libssz, tally,
                   forest, hbars, panels, small_multiples, heat, stacked, grouped, svg_line, load_samples)

OURS, REST, OTHER = 'var(--signal)', 'var(--line-strong)', 'var(--accent)'

def section(id, title, body): return f'<h2 id="{id}">{title}</h2>\n{body}\n'

def gloas_section():
    g, r = raw('gloas'), raw('lean-roots')
    items = []
    for name, case in (('block', 'gloas-block-1'), ('state, 17 MB', 'gloas-state-big')):
        for o in OPS:
            root = o == 'HashTreeRoot'
            ours = time_of(r[(case, o)], '0ebda3d-structs') if root else time_of(g[(case, o)], 'ours-structs')
            lib = time_of(r[(case, o)] if root else g[(case, o)], *LIBSSZ)
            items.append((f'{ONAME[o]}: {name}', '', hbars([(US, ours), ('libssz', lib), ('dynamic-ssz', time_of(g[(case, o)], 'dynamic-ssz'))])))
    rs = [ratio(g[(c, o)], 'ours-structs', ('dynamic-ssz',)) for c, o in g if o != 'HashTreeRoot']
    return section('gloas', f'Against dynamic-ssz on Gloas, we take {min(rs):.2f} to {max(rs):.2f} of its time to encode and decode',
        f'<p>dynamic-ssz v1.4.0 is the only Go library here that we could run on the current Gloas types. This is its generated code, not reflection. Its hashing is good, and the gap there is smaller than for decoding.</p><div class="fig">{panels(items, 280)}'
        '<div class="cap">A block from the consensus test vectors, and a large state. Alternating rounds on one machine.</div></div>')

def silver_section():
    r, b = raw('silver-roots'), raw('silver-blocks')
    items = []
    def total(case, ours, op='Unmarshal', src=r): return time_of(r[(case, 'HashTreeRoot')], ours) + time_of(src[(case, op)], ours)
    for case, name in (('fulu-block-live', 'Live Fulu block, 105 KB'), ('gloas-block-4', 'Gloas test block')):
        dec = b[(case, 'Unmarshal')]
        items.append((name, 'received bytes to root', hbars([
            (US, time_of(r[(case, 'HashTreeRoot')], '0ebda3d-structs') + time_of(dec, 'structs')),
            ('libssz', time_of(r[(case, 'HashTreeRoot')], 'libssz-noavx') + time_of(dec, *LIBSSZ)),
            ('Silver', time_of(r[(case, 'Root')], 'silver'))])))
    for case, name in (('fulu-state-100k', 'Fulu state, 100,000 validators'), ('gloas-state-100k', 'Gloas state, 100,000 validators')):
        items.append((name, 'received bytes to root', hbars([
            (US, total(case, '0ebda3d-structs')), ('libssz', total(case, 'libssz-noavx')), ('Silver', time_of(r[(case, 'LoadRoot')], 'silver'))])))
    check = panels([(f'{kb} KB block', 'check only', hbars([('rattle-ssz', a), ('Silver', s)]))
                    for kb, a, s in ((35, 185, 180), (107, 245, 245), (263, 406, 455), (625, 491, 541))], 230)
    return section('silver', 'Against Gattaca’s Silver, we hash faster from received bytes, and Silver updates its cached state faster',
        f"""<p>Silver is a client, not a library. It never decodes a block. It checks the offsets in the bytes it received and reads fields where they lie. So a fair race starts at received bytes and ends at a root: we decode and hash, Silver hashes in place, and we still finish first.</p>
<div class="fig">{panels(items, 280)}</div>
<h3>Checking bytes without decoding them</h3>
<p>This is a different job from decoding, so it gets its own chart and never counts as a decode win. Silver’s accept of a live block takes under half a microsecond because it builds nothing. It does check the SSZ structure; it doesn’t give you values. We now have the same thing, proved for every Deneb to Gloas container.</p>
<div class="fig">{check}<div class="cap">Real mainnet Fulu blocks. Silver’s times include one more offset compare, for the signature around the block.</div></div>""")

def cached_section():
    ms = lambda v: f'{v:g} ms'; us = lambda v: f'{v:,.0f} µs'; by = lambda v: f'{v:.0f} bytes'
    items = [
        ('A real block', 'its writes to a mainnet state, then the root', hbars([(US, 6.9), ('Silver', 2.7), ('Lighthouse', 81)], fmt=ms)),
        ('Nothing changed', 'ask for the same root again', hbars([(US, 12), ('Silver', 32), ('Lighthouse', 326)], fmt=us)),
        ('One slot', 'Fulu, 100,000 validators', hbars([(US, 890), ('Silver', 523)], fmt=us)),
        ('Memory', 'per validator, state and hashes', hbars([(US, 204), ('Lighthouse', 389)], fmt=by)),
    ]
    return section('cached', 'A cached state takes 7 ms to follow a real block: Lighthouse needs 81, Silver 3',
        f"""<p>A client doesn’t hash its whole state on every block. It keeps the tree’s hashes and redoes what changed. We now have proved lists and beacon states that do this for all four forks. The test is a real one: mainnet’s state at slot 15,925,280, with 2,425,626 validators, and the writes of the block after it.</p>
<div class="fig">{panels(items, 250)}<div class="cap">One core, our AVX-512 build of commit c9f4b1d, Lighthouse v8.3.3, Silver 81d5b27. Lighthouse here is its own state type, timed outside the client. Silver’s memory wasn’t measured. Its times include the commit that makes a version readable.</div></div>
<p>Silver keeps its hashes in flat pages. We took that idea into our tree, proved it, and went from 8.8 ms to 6.9 in the same session. The rest of the gap is mostly in the writes: ours take 2.9 ms and Silver’s 0.1, because a write to a state that shares its pages with an older one copies the page. That sharing also has a price in memory. Each further state costs 10.6 MB a block later, where Lighthouse’s costs 4.4.</p>""")

HISTORY = '5a547b8 087f27a a696062 3057dac cdf29cb 41011f6 47594ad 000d5d5 cce7b00 89935d8 49e2648 f80370a bba4519 0ebda3d 33277dc'.split()
TRIED = [
    ('3057dac', 'An automated search: many short-lived agents, each keeping a change only if the proofs held and the benchmark improved. Gains found on other machines didn’t hold up on the reference one.'),
    ('000d5d5', 'A hand redesign after profiling, with the allocator as the main cost.'),
    ('cce7b00', 'AVX-512 SHA-256 kernels in Rattle’s verified assembly. It has no rotate instruction, so each rotate costs three.'),
    ('49e2648', 'Native structs next to the packed record, and one flat list of hashes for the whole value in place of a pass per tree level.'),
    ('bba4519', 'Long lists hashed in parts that fit the CPU’s cache, straight from the structs.'),
]

def history_section(s):
    old = defaultdict(list)
    for r in csv.DictReader(open(os.path.join(DATA, 'old-history.csv'))):
        if r['op'] == 'HashTreeRoot': old[(r['commit'], r['case'], r['variant'])].append(float(r['sample_ns']))
    then = load_samples(os.path.join(DATA, 'old-samples.csv'))
    lib = lambda src, c: min(med(v) for (l, _, cc, o), v in src.items() if l == 'libssz' and cc == c and o == 'HashTreeRoot')
    lean, ver, close = raw('lean-roots'), raw('versions'), raw('close')
    fin = raw('final')
    def packed(sha, c):
        if sha == '33277dc': return ratio(fin[(c, 'HashTreeRoot')], sha)
        for v in ('avx512', 'portable'):
            if (sha, c, v) in old: return med(old[(sha, c, v)]) / lib(then, c)
        if sha == '0ebda3d': return ratio(lean[(c, 'HashTreeRoot')], sha)
        if c == 'state-mainnet': return ratio(ver[(c, 'HashTreeRoot')], sha)
        if sha == 'bba4519': return ratio(close[(c, 'HashTreeRoot')], 'ours')
        return med(s[('rattle-ssz-packed', 'avx512', c, 'HashTreeRoot')]) / lib(s, c)
    def structs(sha, c):
        if sha == '33277dc': return ratio(fin[(c, 'HashTreeRoot')], sha + '-structs')
        if sha == '0ebda3d': return ratio(lean[(c, 'HashTreeRoot')], sha + '-structs')
        if sha == 'bba4519': return ratio(close[(c, 'HashTreeRoot')], 'ours-structs') if c.startswith('block') else ratio(ver[(c, 'HashTreeRoot')], sha + '-structs')
        if sha == 'f80370a': return med(s[(US, 'avx512', c, 'HashTreeRoot')]) / lib(s, c)
    shas = HISTORY
    series = [('Mainnet state, packed record', [packed(h, 'state-mainnet') for h in shas], 'var(--fg-muted)'),
              ('Mainnet block, packed record', [packed(h, 'block-mainnet') for h in shas], 'var(--line-strong)'),
              ('Mainnet state, native structs', [structs(h, 'state-mainnet') for h in shas], 'var(--accent)'),
              ('Mainnet block, native structs', [structs(h, 'block-mainnet') for h in shas], OURS)]
    notes = [(shas.index(a) + 0.5, i) for i, (a, _) in enumerate(TRIED, 1)]
    chart = svg_line(series, shas, notes, height=390, ylabel='our root time over libssz’s', yfmt=lambda v: f'{v:g}×', ref=1)
    legend = ''.join(f'<span><i style="background:{c}"></i>{esc(n)}</span>' for n, _, c in series)
    items = ''.join(f'<li><span class="num" style="color:var(--highlight)">{i}</span> {esc(t)}</li>' for i, (_, t) in enumerate(TRIED, 1))
    a, z = series[0][1][0], series[2][1][-1]
    return section('history', f'In three days, hashing a mainnet state went from {a:.1f} times libssz’s time to {z:.2f} of it',
        f"""<p>Each point is a commit, rebuilt and timed on Ethereum’s Deneb fixtures. Lower is better, and the solid line is libssz. Dashed lines mark what we tried between two commits. Every commit on the chart passed every proof it had at the time.</p>
<div class="fig"><div class="legend">{legend}</div>{chart}<ol class="cap" style="list-style:none;padding:0">{items}</ol><div class="cap">Points up to 49e2648 come from the first campaign, the rest from the current one, each against libssz on the same machine. Steps under 5% are noise. The state bump at bba4519 is real: that version asked the system for fresh memory on every large root, and we fixed it soon after. The builds before 89935d8 had no AVX-512 code.</div></div>""")

def forks_section():
    l, r = raw('lean-roots'), raw('silver-roots')
    row = lambda name, note, d, c: (name, note, [time_of(d[(c, 'HashTreeRoot')], '0ebda3d-structs'), time_of(d[(c, 'HashTreeRoot')], 'libssz-noavx')])
    ser = [(US, OURS), ('libssz', REST)]
    big = grouped([row('Deneb', '16.8 MB', l, 'state-mainnet'), row('Fulu', '100,000 validators', r, 'fulu-state-100k'), row('Gloas', '100,000 validators', r, 'gloas-state-100k')], ser, label='Large state roots by fork')
    small = grouped([row('Electra', 'test vector', l, 'electra-state-0'), row('Fulu', 'test vector', r, 'fulu-state-sanity'), row('Gloas', 'test vector', l, 'gloas-state-0')], ser, label='Small state roots by fork')
    return section('forks', 'Fork by fork, the state root costs about the same, and we lead on every one',
        f"""<p>The full root of a decoded state, with nothing cached. What drives the cost is how many validators the state holds, not which fork it belongs to.</p>
<h3>States with about 100,000 validators</h3><div class="fig">{big}</div><h3>The small states of the consensus test vectors</h3><div class="fig">{small}</div>
<div class="cap">The states hold different data, so compare the two bars of a fork, not one fork with another. We have no large Electra state.</div>""")

def packed_section():
    l, fin = raw('lean-roots'), raw('final')
    pick = lambda p: (l, '0ebda3d') if p.startswith('gloas') else (fin, '33277dc')
    rows = [(n, [(c, ratio(pick(p)[0][(c, o)], pick(p)[1])) for c, o in sorted(pick(p)[0]) if c.startswith(p) and o == 'HashTreeRoot']) for n, p in
            (('Deneb block', 'block-mainnet'), ('Electra blocks', 'electra-block'), ('Gloas blocks', 'gloas-block'),
             ('Deneb states', 'state-'), ('Electra states', 'electra-state'), ('Gloas states', 'gloas-state'))]
    return section('packed', 'For schemas chosen at run time, states are fast, Electra blocks tie and Gloas blocks trail',
        f"""<p>Everything above uses native structs, generated ahead of time for each container. Our other path, the packed record, takes any schema at run time, as dynamic-ssz’s reflection does. It checks the bytes and keeps them, so it has no named fields, and we don’t compare its unpacking with anyone’s decoding. Its roots can be compared.</p>
<div class="fig">{forest([('Root from the packed record', rows)])}</div>
<p>The Gloas rows are from before the latest change to this path, which brought Gloas blocks to between 1.03 and 1.10 in our own test. The final run will confirm it.</p>""")

def portable_section(s):
    t = {(v, c, o): med(x) for (l, v, c, o), x in s.items() if l == US}
    lib = {(c, o): min(med(x) for (l, _, cc, oo), x in s.items() if l == 'libssz' and (cc, oo) == (c, o)) for c in CASES for o in OPS}
    ser = [('with AVX-512', OURS), ('without', 'var(--highlight)'), ('libssz', REST)]
    st = grouped([(CNAME[c], '', [t[('avx512', c, 'HashTreeRoot')], t[('portable', c, 'HashTreeRoot')], lib[(c, 'HashTreeRoot')]]) for c in ('state-mainnet', 'state-minimal')], ser, label='State roots with and without AVX-512')
    b = {v: t[(v, 'block-mainnet', 'HashTreeRoot')] / lib[('block-mainnet', 'HashTreeRoot')] for v in ('avx512', 'portable')}
    r = [t[('portable', c, 'HashTreeRoot')] / lib[(c, 'HashTreeRoot')] for c in ('state-mainnet', 'state-minimal')]
    return section('builds', 'Without AVX-512, libssz hashes faster',
        f"""<p>This is the weak spot. libssz uses the CPU’s SHA instructions. Rattle’s verified assembly has none, so we hash many blocks side by side instead, and that needs wide registers. On a CPU without AVX-512 a mainnet block’s root takes {b['portable']:.1f} times libssz’s time, and a state’s {min(r):.1f} to {max(r):.1f} times. Decoding and encoding don’t change. You decided we don’t modify Rattle, so this stays.</p>
<div class="fig">{st}<div class="cap">Both of our builds at commit f80370a. Proved builds run on x86-64 Linux only, the one target Rattle has. The same source passes its tests on ARM64 and RISC-V when ordinary rustc compiles it, but then rustc is trusted.</div></div>""")

def page(t, libs, s):
    fin = raw('final')
    def after(op):
        rs = sorted(ratio(fin[(c, op + 'AfterRoot')], '33277dc-structs', ('libssz-native-codec', 'libssz-noavx')) for c in ('state-mainnet', 'gloas-state-big'))
        return f'{rs[0]:.2f} to {rs[1]:.2f}'
    g = against_libssz(); f, tie, sl = tally(g)
    slow = [f'{lab} ({name.lower()}, {med([r for _, r in rs]):.2f})' for name, rows in g for lab, rs, _ in rows if med([r for _, r in rs]) > 1.03]
    best = {(c, o): min((t[(l, c, o)], l) for l in libs if l != US and (l, c, o) in t) for c in CASES for o in OPS}
    n = lambda o: sum(t[(US, c, o)] < best[(c, o)][0] for c in CASES)
    return f"""<h1>We match or beat libssz in {f + tie} of {f + tie + sl} comparisons</h1>
<p class="lede">libssz is the fastest rival in nearly everything we measured, so the page starts there. Every dot is one block or state. Left of the gray band we are faster, right of it libssz is. That makes {f} faster, {tie} level and {sl} slower. Both sides build or read a full native value, on a CPU with AVX-512.</p>
<div class="fig">{forest(g)}<div class="cap">Median of the alternating rounds of an input, our time over the faster of libssz’s two builds. Blocks and states come from the benchmark’s fixtures, the consensus test vectors and mainnet. Deneb and Electra come from the final run, on the released code. Fulu and Gloas are from versions of a few hours earlier, until the final run reaches them.</div></div>
<p>{'Where we still trail: ' + '; '.join(slow) + '. ' if slow else ''}In these cases both libraries mostly copy bytes. We are testing whether part of the difference comes from how the runs warm up.</p>
<p><strong>Large states, right after a root.</strong> These loops repeat one operation, so the CPU’s caches are warm. A client often takes a root first, which slows both libraries down. We stay ahead there too, with {after('Unmarshal')} of libssz’s time to decode and {after('Marshal')} to encode, on the mainnet state and a 17 MB Gloas state.</p>

{section('all', 'Against every library, on the Deneb benchmark', f'''<p>pk910’s SSZ benchmark, with {len(libs)} libraries on one core of one machine: {sum(lang(l) == "Go" for l in libs)} in Go and {sum(lang(l) == "Rust" for l in libs)} in Rust. We are fastest in {n("Unmarshal")} of 3 decodes, {n("HashTreeRoot")} of 3 roots and {n("Marshal")} of 3 encodes. <strong>Our row is commit f80370a, from before the latest hashing work.</strong> The final run will replace it.</p>
<p>Each cell is a library’s time over the best time in its column. 1.00 marks the winner, and darker is better.</p><div class="fig">{heat(t, libs)}</div>
<h3>The same numbers as times</h3><p>Bars past six times ours are cut and marked with an arrow.</p><div class="fig">{small_multiples(t, libs)}</div>
<h3>Decode, hash, encode</h3><p>What it costs to take a value in, root it and write it out again. Hashing dominates.</p><div class="fig">{stacked(t, libs)}</div>
<div class="cap">Every Rust library was built twice, with and without AVX, and the faster build counts: on this cloud machine, SHA code built with AVX ran over 100 times slower. The benchmark’s fourth fixture, a minimal-preset block, follows an older limit that our types no longer have, so it is left out. dynamic-ssz appears twice, as generated code and as reflection.</div>''')}
{gloas_section()}
{forks_section()}
{cached_section()}
{silver_section()}
{history_section(s)}
{packed_section()}
{portable_section(s)}
<p class="muted">Methods, machine and raw medians are in the <a href="appendix.html#methods">appendix</a>.</p>"""
