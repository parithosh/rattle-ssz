"""The performance page: who is faster at what, from the raw rounds."""
import csv, os
from collections import defaultdict
from build import (NEW, REL, US, CASES, OPS, CNAME, ONAME, DATA, LIBSSZ, esc, med, fmt_ns, lang, raw, ratio, time_of, against_libssz, forkheat, tally,
                   forest, hbars, panels, small_multiples, heat, stacked, grouped, svg_line, load_samples)

OURS, REST, OTHER = 'var(--signal)', 'var(--line-strong)', 'var(--accent)'

def section(id, title, body): return f'<h2 id="{id}">{title}</h2>\n{body}\n'

O = '33277dc-structs'

def silver_section():
    r = raw('final-silver'); items = []
    for case, name, theirs in (('fulu-block-live', 'Live Fulu block, 105 KB', 'AcceptRoot'), ('gloas-block-4', 'Gloas test block', 'AcceptRoot'),
                               ('fulu-state-100k', 'Fulu state, 100,000 validators', 'LoadRoot'), ('gloas-state-100k', 'Gloas state, 100,000 validators', 'LoadRoot')):
        tot = lambda *v: time_of(r[(case, 'HashTreeRoot')], *v) + time_of(r[(case, 'Unmarshal')], *v)
        items.append((name, 'received bytes to root', hbars([(US, tot(O)), ('libssz', time_of(r[(case, 'HashTreeRoot')], 'libssz-noavx') + time_of(r[(case, 'Unmarshal')], *LIBSSZ)), ('Silver', time_of(r[(case, theirs)], 'silver'))])))
    check = panels([(f'{kb} KB block', 'check only', hbars([('rattle-ssz', a), ('Silver', s)])) for kb, a, s in ((35, 185, 180), (107, 245, 245), (263, 406, 455), (625, 491, 541))], 230)
    return section('silver', 'Against Gattaca’s Silver, we get from received bytes to a root faster',
        f"""<p>Silver is a client, not a library. It never decodes a block: it checks the bytes and reads fields where they lie. So the fair race starts at received bytes and ends at a root. We decode and then hash, and are ahead of Silver on all four.</p>
<div class="fig">{panels(items, 280)}<div class="cap">On a state, Silver’s load also builds its indexes and hash trees, which later roots reuse. Our build here is an earlier one, 33277dc, which decoded blocks more slowly.</div></div>
<h3>Checking bytes without decoding them</h3>
<p>We can do that too, and it is proved for every container. It is less work than decoding, so it has its own chart.</p>
<div class="fig">{check}<div class="cap">Real mainnet Fulu blocks. Silver’s times include one more offset compare, for the signature around the block.</div></div>""")

def cached_section():
    ms = lambda v: f'{v:g} ms'; us = lambda v: f'{v:,.0f} µs'; by = lambda v: f'{v:.0f} bytes'
    items = [
        ('A real block', 'its writes to a mainnet state, then the root', hbars([(US, 7.0), ('Silver', 2.6), ('Lighthouse', 79)], fmt=ms)),
        ('Nothing changed', 'ask for the same root again', hbars([(US, 11), ('Silver', 30), ('Lighthouse', 304)], fmt=us)),
        ('75,000 validators changed', 'all over the list, then the root', hbars([(US, 226), ('Lighthouse', 497)], fmt=ms)),
        ('One slot', 'Fulu, 100,000 validators', hbars([(US, 915), ('Silver', 551)], fmt=us)),
        ('Memory', 'per validator, state and hashes', hbars([(US, 223), ('Lighthouse', 389)], fmt=by)),
    ]
    return section('cached', 'A cached state follows a real block in 7 ms: Silver needs 3, Lighthouse 79',
        f"""<p>A client doesn’t hash its whole state on every block. It keeps the tree’s hashes and redoes what changed. We have proved lists and beacon states that do this from Deneb to Gloas. The test is mainnet’s state at slot 15,925,280, with 2,425,626 validators, and the writes of the block after it.</p>
<div class="fig">{panels(items, 250)}<div class="cap">One core, our proved AVX-512 build at f6f16b8, Lighthouse v8.3.3, Silver 81d5b27, taking turns for five rounds. Lighthouse here is its own state type, timed outside the client. “One slot” is our build ddab128, on another machine of the same kind. We didn’t measure Silver’s memory or its 75,000 writes. Its times include the commit that makes a version readable.</div></div>
<p><strong>Silver’s lead is in the writes.</strong> Ours take 3.0 ms and Silver’s 0.1, because a write to a state that shares its pages with an older one copies the page. Sharing costs memory too. Each further state takes 11.0 MB a block later, where Lighthouse’s takes 4.4.</p>""")

HISTORY = '5a547b8 087f27a a696062 3057dac cdf29cb 41011f6 47594ad 000d5d5 cce7b00 89935d8 0744c7e 49e2648 a460880 226cb8a bc0539e 94def69 5e893fe f80370a aafe555 bba4519 bc903aa 0ebda3d'.split() + [REL]
TRIED = [
    ('3057dac', 'An automated search: many short-lived agents, each keeping a change only if the proofs held and the benchmark improved. Gains found on other machines didn’t hold up on the reference one.'),
    ('000d5d5', 'A hand redesign after profiling, with the allocator as the main cost.'),
    ('cce7b00', 'AVX-512 SHA-256 kernels in Rattle’s verified assembly. It has no rotate instruction, so each rotate costs three.'),
    ('a460880', 'Native structs next to the packed record, and one flat list of hashes for the whole value in place of a pass per tree level.'),
    ('bc903aa', 'Long lists hashed in parts that fit the CPU’s cache, straight from the structs.'),
]

def newer():
    """The proved build after the small-block change against the one before it, docs/evidence/small-decode/proved.csv."""
    from build import times, verdict
    d = defaultdict(dict)
    for r in csv.DictReader(open(os.path.join(os.path.dirname(__file__), '../../docs/evidence/small-decode/proved.csv'))): d[(r['case'], r['op'], r['variant'])][r['round']] = float(r['ns'])
    again = defaultdict(dict)  # the small states' decode, timed again in more rounds
    for r in csv.DictReader(open(os.path.join(os.path.dirname(__file__), '../../docs/evidence/small-decode/small-states.csv'))): again[(r['case'], r['op'], r['variant'])][(r['round'], r['cpu'])] = float(r['ns'])
    d.update(again)
    one = lambda c, o: med([d[(c, o, 'proved')][i] / x for i, x in d[(c, o, 'base')].items() if i in d[(c, o, 'proved')]])
    cols = [('Deneb mainnet block', ['block-mainnet']), ('Fulu live block', ['fulu-block-live']), ('Electra test blocks', [f'electra-block-{i}' for i in range(5)]), ('Gloas test blocks', [f'gloas-block-{i}' for i in range(5)]), ('Deneb mainnet state', ['state-mainnet']), ('Small states', ['electra-state-0', 'gloas-state-0'])]
    out = '<tr><th></th>' + ''.join(f'<th style="white-space:normal">{c}</th>' for c, _ in cols) + '</tr>'
    for o, name in (('decode', 'Decode'), ('encode', 'Encode')):
        cells = ''
        for _, cs in cols:
            r = med([one(c, o) for c in cs]); v = verdict(r)
            c, a = ('var(--accent)', min(92, 110 * (1 - r) + 25)) if v == 'f' else ('var(--highlight)', min(80, 300 * (r - 1) + 10)) if v == 's' else ('var(--line)', 70)
            cells += f'<td style="background:color-mix(in srgb,{c} {a:.0f}%,var(--bg));color:{"var(--on-accent)" if a > 64 and v == "f" else "var(--fg)"}">{times(r)}</td>'
        out += f'<tr><th>{name}</th>{cells}</tr>'
    return f'<div class="scroll"><table class="hm fork">{out}</table></div>'

def thread_times():
    d = defaultdict(list)
    for r in csv.DictReader(open(os.path.join(os.path.dirname(__file__), '../../docs/evidence/threads/state-roots.csv'))): d[(int(r['threads']), r['case'])].append(float(r['sample_ns']))
    return d

def eight():
    d = thread_times()
    return f"{max(med(v) / med(d[(8, c)]) for (k, c), v in list(d.items()) if k == 1 and (8, c) in d):.1f}"

def threads_section():
    d = defaultdict(list)
    for r in csv.DictReader(open(os.path.join(os.path.dirname(__file__), '../../docs/evidence/threads/state-roots.csv'))): d[(int(r['threads']), r['case'])].append(float(r['sample_ns']))
    items = []
    for f in ('fulu', 'gloas'):
        for n, name in (('1000000', 'a million validators'), ('100000', '100,000 validators')):
            v = {k: med(d[(k, f'{f} state of {n} validators')]) for k in (1, 2, 4, 8)}
            items.append((f'{f.capitalize()}, {name}', f'{v[1] / v[8]:.1f} times faster on 8 threads', hbars([(f'{k} thread' + ('s' if k > 1 else ''), x) for k, x in v.items()], us=(), fmt=lambda x: f'{x / 1e6:.0f} ms')))
    return section('threads', 'A big state’s root is up to 6.2 times faster on eight threads',
        f"""<p>The caller says how many threads to use. The root is proved to be the same for any number of them, in whatever order they finish, whenever it returns.</p><div class="fig">{panels(items, 280)}<div class="cap">The full root of a decoded state, nothing cached, on a machine with 8 cores. Timed at commit efa9af7. The code that shares out the work hasn’t changed since.</div></div>""")

def history_section(s):
    d = {'packed': load_samples(os.path.join(DATA, 'rattle-history.csv')), 'structs': load_samples(os.path.join(DATA, 'rattle-history-structs.csv'))}
    lib = {c: min(med(v) for (l, _, cc, o), v in s.items() if l == 'libssz' and cc == c and o == 'HashTreeRoot') for c in ('state-mainnet', 'block-mainnet')}
    def at(kind, sha, c):
        """The commit's fastest build over libssz, from one run on one machine."""
        name = US + ('' if kind == 'structs' else '-packed')
        vs = [med(v) for (l, b, cc, o), v in {**d[kind], **{(l, 'avx512@' + REL, cc, o): v for (l, b, cc, o), v in s.items() if b == 'avx512'}}.items() if l == name and b.endswith('@' + sha) and cc == c and o == 'HashTreeRoot']
        return min(vs) / lib[c] if vs else None
    shas = HISTORY
    series = [('Mainnet state, run-time schema', [at('packed', h, 'state-mainnet') for h in shas], 'var(--fg-muted)'),
              ('Mainnet block, run-time schema', [at('packed', h, 'block-mainnet') for h in shas], 'var(--line-strong)'),
              ('Mainnet state, native structs', [at('structs', h, 'state-mainnet') for h in shas], 'var(--accent)'),
              ('Mainnet block, native structs', [at('structs', h, 'block-mainnet') for h in shas], OURS)]
    notes = [(shas.index(a) + 0.5, i) for i, (a, _) in enumerate(TRIED, 1)]
    chart = svg_line(series, shas, notes, height=390, ylabel='our root time over libssz’s', yfmt=lambda v: f'{v:g}×', ref=1)
    legend = ''.join(f'<span><i style="background:{c}"></i>{esc(n)}</span>' for n, _, c in series)
    items = ''.join(f'<li><span class="num" style="color:var(--highlight)">{i}</span> {esc(t)}</li>' for i, (_, t) in enumerate(TRIED, 1))
    a, z = series[0][1][0], series[2][1][-1]
    return section('history', f'In four days, hashing a mainnet state went from {a:.1f} times libssz’s time to {z:.2f} of it',
        f"""<p>Each point is a commit, rebuilt and timed in one run on one machine. The last was timed in a later run there. Lower is better, and the solid line is libssz. Dashed lines mark what we tried. Every commit passed every proof it had at the time.</p>
<div class="fig"><div class="legend">{legend}</div>{chart}<ol class="cap" style="list-style:none;padding:0">{items}</ol><div class="cap">Steps under 5% are noise, and so is the block’s high point at a460880, whose five samples differ by 40%. The bump at aafe555 and bba4519 is real: those versions asked the system for fresh memory on every large root, and we fixed it. There is no AVX-512 code before 89935d8.</div></div>""")

def forks_section():
    f = raw('new'); O = REL + '-structs'
    row = lambda name, note, d, c: (name, note, [time_of(d[(c, 'HashTreeRoot')], O), time_of(d[(c, 'HashTreeRoot')], 'libssz-noavx')])
    big = grouped([row('Deneb', 'mainnet fixture', f, 'state-mainnet'), row('Fulu', '100,000 validators', f, 'fulu-state-100k'), row('Gloas', '17 MB', f, 'gloas-state-big')], [(US, OURS), ('libssz', REST)], label='Large state roots by fork')
    return section('forks', 'The root of a big state takes about 0.7 of libssz’s time', f"""<p>The full root of a decoded state, with nothing cached. The number of validators drives the cost.</p><div class="fig">{big}<div class="cap">The three states hold different data, so compare the bars within a fork.</div></div>""")

def packed_section():
    fin = raw('final')
    pick = lambda p: (fin, '33277dc')
    rows = [(n, [(c, ratio(pick(p)[0][(c, o)], pick(p)[1])) for c, o in sorted(pick(p)[0]) if c.startswith(p) and o == 'HashTreeRoot']) for n, p in
            (('Deneb block', 'block-mainnet'), ('Electra blocks', 'electra-block'), ('Gloas blocks', 'gloas-block'),
             ('Deneb states', 'state-'), ('Electra states', 'electra-state'), ('Gloas states', 'gloas-state'))]
    return section('packed', 'For schemas chosen at run time, states are fast, Electra blocks tie and Gloas blocks trail',
        f"""<p>Everything above uses native structs, generated ahead of time for each container. Our other path, the packed record, takes any schema at run time, as dynamic-ssz’s reflection does. It checks the bytes and keeps them, so it has no named fields, and we don’t compare its unpacking with anyone’s decoding. Its roots can be compared.</p>
<div class="fig">{forest([('Root from the packed record', rows)])}<div class="cap">Our build here is 33277dc.</div></div>
""")

def portable_section(s):
    t = {(v, c, o): med(x) for (l, v, c, o), x in s.items() if l == US}
    lib = {(c, o): min(med(x) for (l, _, cc, oo), x in s.items() if l == 'libssz' and (cc, oo) == (c, o)) for c in CASES for o in OPS}
    ser = [('with AVX-512', OURS), ('without', 'var(--highlight)'), ('libssz', REST)]
    st = grouped([(CNAME[c], '', [t[('avx512', c, 'HashTreeRoot')], t[('portable', c, 'HashTreeRoot')], lib[(c, 'HashTreeRoot')]]) for c in ('state-mainnet', 'state-minimal')], ser, label='State roots with and without AVX-512')
    b = {v: t[(v, 'block-mainnet', 'HashTreeRoot')] / lib[('block-mainnet', 'HashTreeRoot')] for v in ('avx512', 'portable')}
    r = [t[('portable', c, 'HashTreeRoot')] / lib[(c, 'HashTreeRoot')] for c in ('state-mainnet', 'state-minimal')]
    return section('builds', 'Without AVX-512, libssz hashes faster',
        f"""<p>libssz uses the CPU’s SHA instructions. Rattle’s verified assembly has none, so we hash many blocks side by side instead, and that needs wide registers. On a CPU without AVX-512 a mainnet block’s root takes {b['portable']:.1f} times libssz’s time, and a state’s {min(r):.1f} to {max(r):.1f} times. Decoding and encoding don’t change. The Cargo crate can use the SHA instructions, but there that code is tested, not proved.</p>
<div class="fig">{st}<div class="cap">Proved builds run on x86-64 Linux only, the one target Rattle has. The same source passes its tests on ARM64 and RISC-V when ordinary rustc compiles it, but then rustc is trusted.</div></div>""")

def page(t, libs, s):
    fin, rel = (raw('after'), REL) if NEW and os.path.exists(os.path.join(DATA, f'pairs-afterroot-{REL}.csv')) else (raw('final'), '33277dc')
    def after(op):
        rs = sorted(ratio(fin[(c, op + 'AfterRoot')], rel + '-structs', ('libssz-native-codec', 'libssz-noavx')) for c in ('state-mainnet', 'gloas-state-big'))
        return f'{rs[0]:.2f} to {rs[1]:.2f}'
    g = against_libssz(); f, tie, sl = tally(g)
    slow = [f'the {name.lower()} of {lab} ({med([r for _, r in rs]):.2f} of libssz’s time)' for name, rows in g for lab, rs, _ in rows if med([r for _, r in rs]) > 1.03]
    lost = [(c, r) for name, rows in g for lab, rs, _ in rows for c, r in rs if r > 1.03]
    small = [r for c, r in lost if 'state' in c]; live = dict(lost).get('fulu-block-live')
    one = f'Dot by dot, {len(small)} of the {len(lost)} losses are small states, where libssz decodes {100 * (min(small) - 1):.0f} to {100 * (max(small) - 1):.0f}% faster.' + (f' The other is encoding a live Fulu block, at {live:.2f} of its time.' if live and len(lost) == len(small) + 1 else '')
    best = {(c, o): min((t[(l, c, o)], l) for l in libs if l != US and (l, c, o) in t) for c in CASES for o in OPS}
    n = lambda o: sum(t[(US, c, o)] < best[(c, o)][0] for c in CASES)
    return f"""<h1>We match or beat libssz in {f + tie} of {f + tie + sl} comparisons</h1>
<p class="lede">libssz is the fastest rival in nearly everything we measured. Every dot is one block or state. Left of the gray band we are faster, right of it libssz is. That makes {f} faster, {tie} level and {sl} slower. Both sides build or read a full native value, on a CPU with AVX-512.</p>
<div class="fig">{forest(g)}<div class="cap">Median of the alternating rounds of an input, our time over the faster of libssz’s two builds in that round. We call anything within 3% level. By a rule that asks whether the middle half of the rounds agrees, it is 70 faster, 14 level and 6 slower. All 90 ran on one machine. Blocks and states come from the benchmark’s fixtures, the consensus test vectors and mainnet. </div></div>
<p>{'By the medians, we still trail on ' + '; '.join(slow) + '. ' if slow else ''}{one}</p>
<p><strong>Large states, right after a root.</strong> These loops repeat one operation, so the CPU’s caches are warm. A client often takes a root first, which slows both libraries down. We stay ahead there too, with {after('Unmarshal')} of libssz’s time to decode and {after('Marshal')} to encode, on the mainnet state and a 17 MB Gloas state.</p>

{section('all', 'Against every library, on the Deneb benchmark', f'''<p>The public <a href="https://pk910.github.io/ssz-benchmark/">SSZ benchmark</a>, with {len(libs)} libraries on one core of one machine: {sum(lang(l) == "Go" for l in libs)} in Go and {sum(lang(l) == "Rust" for l in libs)} in Rust. Our median is the lowest in {n("Unmarshal") + n("HashTreeRoot") + n("Marshal")} of 9. On encoding the block and the small state, libssz is 1 to 2% ahead, which is noise here.</p>
<p>Each cell is a library’s time over the best time in its column. 1.00 marks the winner, and darker is better.</p><div class="fig">{heat(t, libs)}</div>
<h3>The same numbers as times</h3><p>Bars past six times ours are cut and marked with an arrow.</p><div class="fig">{small_multiples(t, libs)}</div>
<h3>Decode, hash, encode</h3><p>What it costs to take a value in, root it and write it out again. Hashing dominates.</p><div class="fig">{stacked(t, libs)}</div>
<div class="cap">Each library ran on its own here, so differences under 10% mean little; the paired runs above settle the close ones. Every Rust library was built twice, with and without AVX, and the faster build counts: built with AVX, the SHA instructions that several libraries use ran over 100 times slower on this machine. Ours don’t use them. The benchmark’s fourth fixture, a minimal-preset block, follows an older limit that our types no longer have, so it is left out. dynamic-ssz appears twice, as generated code and as reflection.</div>''')}
{forks_section()}
{threads_section()}
{cached_section()}
{silver_section()}
{history_section(s)}
{packed_section()}
{portable_section(s)}
<p class="muted">Methods, machine and raw medians are in the <a href="appendix.html#methods">appendix</a>.</p>"""
