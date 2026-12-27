#!/usr/bin/env python3
"""Build the rattle-ssz results site into site/ from the benchmark's raw rounds and the evidence logs.

Usage: tools/site/build.py DATA_DIR
DATA_DIR is flat. It holds the *.raw rounds (version,case,op,round,ns), go.csv, rust.csv, rattle.csv,
and env.txt of branch bench-final (docs/bench-final and its second-machine/), and
old-history.csv, old-samples.csv and old-typed.csv: the clean run of 21 December, for the comparison
with then. Pages are static HTML in the Stone theme.
"""
import csv, html, json, math, os, re, shutil, statistics, sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SITE = os.path.join(ROOT, 'site')
DATA = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'docs/bench-clean')
esc = html.escape
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

CASES = ['block-mainnet', 'state-mainnet', 'state-minimal']  # block-minimal's fixture has an older limit than our types
OPS = ['Unmarshal', 'Marshal', 'HashTreeRoot']
CNAME = {'block-mainnet': 'Block, mainnet', 'block-minimal': 'Block, minimal',
         'state-mainnet': 'State, mainnet', 'state-minimal': 'State, minimal'}
ONAME = {'HashTreeRoot': 'Root', 'Marshal': 'Encode', 'Unmarshal': 'Decode'}
US = 'rattle-ssz'

PAGES = [('index.html', 'Overview'), ('proofs.html', 'Proofs'), ('performance.html', 'Performance'),
         ('network.html', 'Live networks'), ('dynamic.html', 'Next to dynamic-ssz'), ('adoption.html', 'Using it'), ('appendix.html', 'Appendix')]

CSS = """
html{background:var(--bg);color:var(--fg)}
body{margin:0;font-family:var(--font-body,"Outfit",system-ui,sans-serif);font-weight:400;font-size:16px;line-height:1.6}
.page{max-width:1080px;margin:0 auto;padding:0 5vw 96px}
header.site{display:flex;flex-wrap:wrap;align-items:center;gap:8px 28px;padding:28px 0 20px;border-bottom:var(--rule-thin,1px) solid var(--line)}
header.site .mark img{display:block}
header.site .mark{display:inline-flex;align-items:center;gap:10px;font-weight:600;font-size:18px;letter-spacing:-.01em;color:var(--fg);text-decoration:none}
nav a{white-space:nowrap;display:inline-block;color:var(--fg-muted);text-decoration:none;font-weight:300;text-transform:uppercase;letter-spacing:var(--tracking-caps,.1em);font-size:12px;margin-right:18px}
nav a[aria-current]{color:var(--fg)} nav a:hover{color:var(--accent)}
h1{font-weight:600;font-size:clamp(28px,4.2vw,42px);line-height:1.12;letter-spacing:-.015em;margin:56px 0 16px;max-width:22ch;text-wrap:balance}
h2{font-weight:600;font-size:24px;line-height:1.25;margin:64px 0 12px;text-wrap:balance}
h3{font-weight:600;font-size:18px;margin:36px 0 8px}
p,li{max-width:68ch;text-wrap:pretty} p.lede{font-size:19px;color:var(--fg);max-width:60ch}
.muted{color:var(--fg-muted)} .num{font-variant-numeric:tabular-nums}
.caps{font-weight:300;text-transform:uppercase;letter-spacing:var(--tracking-caps,.1em);font-size:12px;color:var(--fg-muted)}
a{color:var(--accent)} code,.mono{font-family:var(--font-mono,"Commit Mono",ui-monospace,monospace);font-size:.86em}
pre{font-family:var(--font-mono,"Commit Mono",ui-monospace,monospace);font-size:13px;line-height:1.5;background:var(--sunken);padding:14px 16px;border-radius:var(--radius-md,6px);overflow-x:auto;max-width:100%}
hr{border:0;border-top:1px solid var(--line);margin:48px 0}
.fig{margin:24px 0 8px}.cap{font-size:13px;color:var(--fg-muted);margin-top:10px;max-width:72ch}
.figtitle{font-weight:600;font-size:16px;margin:0 0 2px}.figsub{font-size:13px;color:var(--fg-muted);margin:0 0 14px}
.keys{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:24px;margin:28px 0}
.key .v{font-weight:600;font-size:32px;line-height:1.1;letter-spacing:-.01em}.key .d{font-size:14px;color:var(--fg-muted);margin-top:6px}
.readers{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:0 32px;margin:24px 0}
.reader{border-top:1px solid var(--fg);padding-top:14px}.reader h3{margin-top:0}
table.t{border-collapse:collapse;width:100%;font-size:14px;margin:12px 0}
table.t th{font-weight:300;text-transform:uppercase;letter-spacing:.08em;font-size:11px;color:var(--fg-muted);text-align:left;padding:6px 8px;border-bottom:1px solid var(--line-strong)}
table.t td{padding:7px 8px;border-bottom:1px solid var(--line);vertical-align:top} table.t td.n,table.t th.n{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
.scroll{overflow-x:auto}
.legend{display:flex;flex-wrap:wrap;gap:4px 18px;font-size:13px;color:var(--fg-muted);margin:0 0 10px}
.legend i{display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:6px;vertical-align:-1px}
.us{color:var(--signal)} .sw-us{background:var(--signal)} .sw-other{background:var(--line-strong)}
.pill{display:inline-block;font-size:12px;padding:1px 8px;border-radius:var(--radius-sm,3px);border:1px solid var(--line-strong);white-space:nowrap}
.pill.ok{border-color:var(--success);color:var(--success)} .pill.part{border-color:var(--warning);color:var(--warning)} .pill.no{color:var(--fg-muted)}
footer{margin-top:80px;padding-top:16px;border-top:1px solid var(--line);font-size:13px;color:var(--fg-muted)}
/* small multiples */
.sm{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(250px,100%),1fr));gap:28px 28px}
.panel .pt{font-weight:600;font-size:14px}.panel .ps{font-size:12px;color:var(--fg-muted);margin-bottom:6px}
.hb{display:grid;grid-template-columns:118px minmax(0,1fr);align-items:center;gap:0 8px;font-size:12px;line-height:18px}
.hb .l{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:var(--fg-muted)} .hb.u .l{color:var(--signal);font-weight:600}
.hb .b{position:relative;height:12px} .hb .b i{position:absolute;left:0;top:1px;bottom:1px;background:var(--line-strong);border-radius:1px}
.hb.u .b i{background:var(--signal)} .hb .b span{position:absolute;top:-3px;font-size:11px;color:var(--fg-muted);white-space:nowrap;padding-left:4px}.hb .b span.in{padding:0 4px 0 0;color:var(--fg)}.hb.u .b span.in{color:var(--on-accent)}
/* heatmap */
.hm{border-collapse:separate;border-spacing:2px;font-size:12px}
.hm th{font-weight:300;font-size:11px;color:var(--fg-muted);text-align:left;padding:2px 6px;white-space:nowrap}
.hm th.col{writing-mode:vertical-rl;transform:rotate(180deg);height:165px;text-align:left;vertical-align:bottom}
.hm td{width:44px;height:30px;text-align:center;font-variant-numeric:tabular-nums;border-radius:2px}
.hm td.na{color:var(--fg-muted);background:transparent}
.hm tr.u th{color:var(--signal);font-weight:600}
.hm.fork{width:100%;max-width:900px;table-layout:fixed}.hm.fork td{width:auto;height:54px;font-size:16px}.hm.fork th{text-align:center}.hm.fork tr>th:first-child{width:64px;text-align:left;font-size:14px;color:var(--fg)}
.hm.fork td small{display:block;font-size:11px;line-height:1.2}@media(max-width:640px){.hm.fork td{font-size:11px;padding:1px 0}.hm.fork td small{font-size:9px}}
.hm.wide td{width:auto;min-width:52px;padding:0 8px}.hm.wide td.n{text-align:left;white-space:nowrap;color:var(--fg-muted)}.hm.wide tr>th:first-child{font-size:14px;color:var(--fg);font-weight:400}
/* stacked */
.st{display:grid;grid-template-columns:118px minmax(0,1fr) 84px;align-items:center;gap:0 10px;font-size:12px;line-height:20px}
.st .l{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:var(--fg-muted)} .st.u .l{color:var(--signal);font-weight:600}
.st .b{display:flex;height:14px} .st .b i{display:block;height:100%} .st .v{text-align:right;font-variant-numeric:tabular-nums;color:var(--fg-muted)}
.seg-u{background:var(--accent)} .seg-h{background:var(--highlight)} .seg-m{background:var(--line-strong)}
svg text{font-family:inherit}
/* forest: one dot per input */
.fo{display:grid;grid-template-columns:minmax(110px,170px) minmax(0,1fr) 64px;gap:0 12px;align-items:center;font-size:14px}
.fo .g{grid-column:1/-1;font-weight:600;margin:16px 0 4px}.fo .l{color:var(--fg)}.fo .m{text-align:right;font-variant-numeric:tabular-nums}
.fo .x{position:relative;height:26px;border-bottom:1px solid var(--line)}
.fo .x .tie{position:absolute;top:0;bottom:0;background:var(--line)}
.fo .x b{position:absolute;top:8px;width:10px;height:10px;margin-left:-5px;border-radius:50%;opacity:.85}
.fo .ax{position:relative;height:22px;font-size:12px;color:var(--fg-muted)}.fo .ax span{position:absolute;transform:translateX(-50%);white-space:nowrap}
.d-f{background:var(--accent)}.d-t{background:var(--fg-muted)}.d-s{background:var(--highlight)}
.c-f{color:var(--accent)}.c-t{color:var(--fg-muted)}.c-s{color:var(--highlight)}
.legend b{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:6px;vertical-align:-1px}
/* proof wheel */
.wheel{position:relative;max-width:1000px;margin:0 auto}.wheel canvas{display:block;cursor:crosshair}
#wheel-tip{position:absolute;pointer-events:none;background:var(--surface);border:1px solid var(--line-strong);border-radius:var(--radius-md,6px);padding:8px 10px;font-size:13px;line-height:1.35;max-width:250px;overflow-wrap:anywhere}
#wheel-tip b{display:block;font-weight:600}#wheel-tip span{color:var(--fg-muted)}
#wheel-heads{display:flex;flex-wrap:wrap;gap:8px;margin:14px 0}#wheel-heads button{font:inherit;font-size:13px;color:var(--fg);background:transparent;border:1px solid var(--line-strong);border-radius:var(--radius-sm,3px);padding:5px 11px;cursor:pointer}
#wheel-heads button:hover{border-color:var(--accent)}#wheel-heads button[aria-pressed=true]{background:var(--accent);border-color:var(--accent);color:var(--on-accent)}
#wheel-heads button:focus-visible{outline:2px solid var(--accent);outline-offset:2px}#wheel-say{min-height:1.6em}
/* status board */
.board{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:28px 32px;margin:20px 0}
.board h3{margin:0 0 4px;padding-bottom:8px;border-bottom:2px solid var(--line-strong);font-size:16px}
.board .done h3{border-color:var(--success)}.board .now h3{border-color:var(--highlight)}
.board ul{list-style:none;margin:0;padding:0}.board li{padding:9px 0;border-bottom:1px solid var(--line);font-size:14px;line-height:1.45}
.board li b{font-weight:600;display:block;font-size:15px}
.topic{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:2px 16px;border-top:1px solid var(--line-strong);padding:16px 0}
.topic h3{margin:0}.topic p{margin:4px 0 0;grid-column:1/-1}.topic .next{color:var(--fg-muted);font-size:14px}
.meter{display:grid;grid-template-columns:minmax(150px,230px) minmax(0,1fr);gap:8px 14px;font-size:14px;align-items:center;margin:16px 0}
.meter .b{height:14px;background:var(--sunken);border-radius:2px}.meter .b i{display:block;height:100%;background:var(--accent);border-radius:2px}
@media (max-width:640px){.fo{grid-template-columns:92px minmax(0,1fr) 44px;font-size:13px;gap:0 8px}.meter{grid-template-columns:1fr;gap:2px}}
@media (max-width:640px){body{font-size:15px}.hb,.st{grid-template-columns:96px minmax(0,1fr)}.st .v{display:none}}
"""

def page(fname, title, body, lede=''):
    nav = ''.join(f'<a href="{f}"{" aria-current=page" if f == fname else ""}>{esc(n)}</a>' for f, n in PAGES)
    return f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{esc(title)} · rattle-ssz</title><link rel="icon" type="image/png" href="assets/favicon.png"><link rel="stylesheet" href="assets/stone.css"><style>{CSS}</style></head>
<body><div class="page"><header class="site"><a class="mark" href="index.html"><img src="assets/logo.png" width="44" height="44" alt="">rattle-ssz</a><nav>{nav}</nav></header>
{body}
<footer>rattle-ssz is a formally verified SSZ library written in Rattle. Code: <a href="https://github.com/parithosh/rattle-ssz">github.com/parithosh/rattle-ssz</a>. Apache 2.0. Benchmarks and proof counts are from commit {esc(COMMIT)}.</footer>
</div></body></html>"""

# ---------------------------------------------------------------- data
def med(v): return statistics.median(v)

def load_samples(path):
    s = defaultdict(list)
    for r in csv.DictReader(open(path)):
        if r['op'] in OPS and r['case'] in CASES:
            s[(r['library'], r['variant'], r['case'], r['op'])].append(float(r['sample_ns']))
    return s

def best_variant(samples):
    """One time per library, case and op: the library's fastest variant there (rivals get their best flags)."""
    t, var = {}, {}
    for (lib, v, c, o), xs in samples.items():
        m = med(xs)
        if (lib, c, o) not in t or m < t[(lib, c, o)]:
            t[(lib, c, o)], var[(lib, c, o)] = m, v
    return t, var

def fmt_ns(ns):
    if ns >= 1e6: return f'{ns / 1e6:.1f} ms' if ns < 1e8 else f'{ns / 1e6:.0f} ms'
    if ns >= 1e3: return f'{ns / 1e3:.1f} µs'
    return f'{ns:.0f} ns'

COMMIT = os.environ.get('SITE_COMMIT', 'unknown')

def raw(name):
    """{(case, op): {version: {round: ns}}} of one *.raw file."""
    d = defaultdict(dict)
    if name in ('new', 'after'):  # the release's rounds, each case on one of two like machines
        for f in ('deneb', 'heldout', 'gloas', 'fulu') if name == 'new' else ('afterroot',):
            for r in csv.DictReader(open(os.path.join(DATA, f'pairs-{f}-{REL}.csv'))):
                v = {US: r['variant'] + '-structs', US + '-packed': r['variant']}.get(r['library'], r['library'] + ('' if r['variant'] == '-' else '-' + r['variant']))
                d[(r['case'], r['op'])].setdefault(v, {})[int(r['round'])] = float(r['sample_ns'])
        return d
    if name.startswith('final'):  # the final run's paired rounds; Silver's phase repeats three Gloas blocks, so it stays apart
        for f in ('deneb', 'heldout', 'afterroot', 'gloas') if name == 'final' else ('silver',):
            for r in csv.DictReader(open(os.path.join(DATA, f'pairs-{f}.csv'))):
                v = {US: r['variant'] + '-structs', US + '-packed': r['variant']}.get(r['library'], r['library'] + ('' if r['variant'] == '-' else '-' + r['variant']))
                d[(r['case'], r['op'])].setdefault(v, {})[int(r['round'])] = float(r['sample_ns'])
        return d
    for line in open(os.path.join(DATA, name + '.raw')):
        f = line.strip().split(',')
        if len(f) == 5: d[(f[1], f[2])].setdefault(f[0], {})[int(f[3])] = float(f[4])
    return d

LIBSSZ = ('libssz-native', 'libssz-noavx')
def ratio(rows, ours, rivals=LIBSSZ):
    """Median over the rounds of our time over the rival's faster build in that round."""
    rs = [ns / min(rows[r][i] for r in rivals if i in rows.get(r, {})) for i, ns in rows[ours].items()
          if any(i in rows.get(r, {}) for r in rivals)]
    return med(rs)

def time_of(rows, *names):
    return min(med(list(rows[n].values())) for n in names if n in rows)

# Where each fork's newest paired rounds against libssz are: (group, op) -> (file, case prefix, our version's name)
REL = os.environ.get('REL', 'ddab128')  # the release that was timed against libssz last
NEW = os.path.exists(os.path.join(DATA, f'pairs-deneb-{REL}.csv'))
if not NEW: REL = '33277dc'
SRC = ('new', 'new') if NEW else ('final', 'final-silver')
KINDS = [('Deneb block', 0, 'block-mainnet'), ('Electra blocks', 0, 'electra-block'), ('Fulu blocks', 1, 'fulu-block'), ('Gloas blocks', 0, 'gloas-block'),
         ('Deneb states', 0, 'state-'), ('Electra states', 0, 'electra-state'), ('Fulu states', 1, 'fulu-state'), ('Gloas states', 0, 'gloas-state')]
HEAD = [(name, op, [(k, SRC[f], prefix, REL + '-structs') for k, f, prefix in KINDS]) for name, op in (('Decode', 'Unmarshal'), ('Encode', 'Marshal'), ('Root', 'HashTreeRoot'))]
VERSION = {'new': REL, 'final': '33277dc', 'final-silver': '33277dc', 'close': 'bba4519', 'gloas': 'bba4519', 'silver-blocks': 'bc903aa', 'silver-states': 'bc903aa', 'lean-codec': '0ebda3d',
           'lean-roots': '0ebda3d', 'silver-roots': '0ebda3d'}

def against_libssz():
    """[(op, [(label, [(case, ratio)], file)])]: our structs over libssz, every input."""
    out = []
    for name, op, rows in HEAD:
        got = []
        for label, f, prefix, ours in rows:
            d = raw(f)
            cs = sorted(c for c, o in d if o == op and c.startswith(prefix) and ours in d[(c, o)])
            got.append((label, [(c, ratio(d[(c, op)], ours)) for c in cs], f))
        out.append((name, got))
    return out

def verdict(r): return 'f' if r < 0.97 else 't' if r <= 1.03 else 's'
def tally(groups): 
    v = [verdict(r) for _, rows in groups for _, rs, _ in rows for _, r in rs]
    return v.count('f'), v.count('t'), v.count('s')

# ---------------------------------------------------------------- charts
LANG = {k: 'Rust' for k in ('rattle-ssz', 'libssz', 'grandine', 'lighthouse', 'ssz-rs')}
def lang(lib): return LANG.get(lib, 'Go')

def forest(groups, lo=0.38, hi=1.25, versus='libssz'):
    """One row per kind of input, one dot per input, on a log scale around 1."""
    X = lambda r: 100 * (math.log(min(max(r, lo), hi)) - math.log(lo)) / (math.log(hi) - math.log(lo))
    ticks = [t for t in (0.4, 0.5, 0.6, 0.8, 1, 1.2) if lo <= t <= hi]
    lab = {1: 'level'}
    ax = ''.join(f'<span style="left:{X(t):.1f}%">{lab.get(t, f"{t:g}")}</span>' for t in ticks)
    out = f'<div class="l"></div><div class="ax">{ax}</div><div class="m muted" style="font-size:12px">median</div>'
    for name, rows in groups:
        out += f'<div class="g">{esc(name)}</div>'
        for label, rs, *_ in rows:
            m = med([r for _, r in rs])
            dots = ''.join(f'<b class="d-{verdict(r)}" style="left:{X(r):.1f}%" title="{esc(c)}: {r:.2f} of {versus}\u2019s time"></b>' for c, r in rs)
            out += (f'<div class="l">{esc(label)}</div><div class="x"><span class="tie" style="left:{X(0.97):.1f}%;width:{X(1.03) - X(0.97):.1f}%"></span>{dots}</div>'
                    f'<div class="m c-{verdict(m)}">{m:.2f}</div>')
    legend = (f'<div class="legend"><span><b class="d-f"></b>we are faster</span><span><b class="d-t"></b>level, within 3%</span>'
              f'<span><b class="d-s"></b>{versus} is faster</span></div>')
    return legend + f'<div class="fo">{out}</div>'

def times(r):
    """A ratio of our time to theirs, in words."""
    k = max(r, 1 / r)
    return '<small>level</small>' if verdict(r) == 't' else f'{k:.2f}×<small>{"faster" if r < 1 else "slower"}</small>'

def forkheat(groups):
    """Our median ratio by fork, block or state, and operation."""
    kinds = [(f, k) for k in ('block', 'state') for f in ('Deneb', 'Electra', 'Fulu', 'Gloas')]
    head = '<tr><th></th>' + ''.join(f'<th colspan="4">{k.title()}s</th>' for k in ('block', 'state')) + '</tr><tr><th></th>' + ''.join(f'<th>{f}</th>' for f, _ in kinds) + '</tr>'
    out = ''
    for name, rows in groups:
        cells = ''
        for f, k in kinds:
            rs = next((rs for lab, rs, _ in rows if lab.startswith(f'{f} {k}')), [])
            if not rs: cells += '<td class="na">·</td>'; continue
            r = med([x for _, x in rs]); c = 'var(--accent)' if r < 0.97 else 'var(--highlight)' if r > 1.03 else 'var(--line)'
            a = min(92, 240 * (1 - r) + 14) if r < 0.97 else min(80, 300 * (r - 1) + 10) if r > 1.03 else 70
            cells += f'<td title="{len(rs)} inputs, {min(x for _, x in rs):.2f} to {max(x for _, x in rs):.2f}" style="background:color-mix(in srgb,{c} {a:.0f}%,var(--bg));color:{"var(--on-accent)" if a > 64 and c != "var(--line)" else "var(--fg)"}">{times(r)}</td>'
        out += f'<tr><th>{name}</th>{cells}</tr>'
    return f'<div class="scroll"><table class="hm fork">{head}{out}</table></div>'

def hbars(rows, us=(US,), fmt=None, cap=None):
    """[(name, value)] as horizontal bars, best first; bars past cap times the best are cut."""
    fmt = fmt or fmt_ns
    rows = sorted(rows, key=lambda r: r[1]); mx = rows[-1][1]
    if cap: mx = min(mx, rows[0][1] * cap)
    out = ''
    for l, v in rows:
        w = min(v, mx) / mx * 100; lab = fmt(v) + (' \u2192' if v > mx else '')
        pos = f'<span style="left:{w:.1f}%">{esc(lab)}</span>' if w < 60 else f'<span class="in" style="right:{100 - w:.1f}%">{esc(lab)}</span>'
        out += f'<div class="hb{" u" if l in us else ""}"><div class="l" title="{esc(l)}">{esc(l)}</div><div class="b"><i style="width:{w:.1f}%"></i>{pos}</div></div>'
    return out

def panels(items, width=300):
    """[(title, subtitle, bars)] as small multiples."""
    return (f'<div class="sm" style="grid-template-columns:repeat(auto-fill,minmax(min({width}px,100%),1fr))">' +
            ''.join(f'<div class="panel"><div class="pt">{esc(t)}</div><div class="ps">{esc(p)}</div>{b}</div>' for t, p, b in items) + '</div>')

def small_multiples(t, libs):
    items = []
    for o in OPS:
        for c in CASES:
            rows = [(l, t[(l, c, o)]) for l in libs if (l, c, o) in t]
            rank = [l for l, _ in sorted(rows, key=lambda r: r[1])].index(US) + 1
            items.append((f'{ONAME[o]}: {CNAME[c].lower()}', f'rattle-ssz is #{rank} of {len(rows)}', hbars(rows, cap=6 * t[(US, c, o)] / min(v for _, v in rows))))
    return panels(items, 250)

def heat(t, libs):
    cols = [(c, o) for o in OPS for c in CASES]
    best = {k: min(t[(l, *k)] for l in libs if (l, *k) in t) for k in cols}
    def gm(l):
        rs = [t[(l, *k)] / best[k] for k in cols if (l, *k) in t]
        return math.exp(sum(map(math.log, rs)) / len(rs)), len(rs)
    order = sorted(libs, key=lambda l: gm(l)[0])
    head = '<tr><th></th>' + ''.join(f'<th class="col">{CNAME[c]} · {ONAME[o].lower()}</th>' for c, o in cols) + '<th class="col">Geometric mean</th></tr>'
    body = ''
    for l in order:
        cells = ''
        for k in cols + [None]:
            r = gm(l)[0] if k is None else (t[(l, *k)] / best[k] if (l, *k) in t else None)
            if r is None: cells += '<td class="na">·</td>'; continue
            a = max(6, 92 - 86 * math.log10(r))   # 1.0 -> 92% accent, 2x -> 66%, 4x -> 40%, 10x and up -> 6%
            fg = 'var(--on-accent)' if a > 58 else 'var(--fg)'
            cells += f'<td style="background:color-mix(in srgb,var(--accent) {a:.0f}%,var(--bg));color:{fg}" title="{esc(l)}: {r:.2f}× the best">{r:.2f}</td>'
        body += f'<tr class="{"u" if l == US else ""}"><th>{esc(l)} <span class="muted">{lang(l)}</span></th>{cells}</tr>'
    return f'<div class="scroll"><table class="hm">{head}{body}</table></div>'

def stacked(t, libs):
    out = ''
    for c in CASES:
        rows = []
        for l in libs:
            if all((l, c, o) in t for o in OPS):
                u, h, m = (t[(l, c, 'Unmarshal')], t[(l, c, 'HashTreeRoot')], t[(l, c, 'Marshal')])
                rows.append((u + h + m, l, u, h, m))
        rows.sort(); mx = min(rows[-1][0], rows[0][0] * 6)
        lines = ''.join(
            f'<div class="st{" u" if l == US else ""}"><div class="l">{esc(l)}</div><div class="b">'
            f'<i class="seg-u" style="width:{min(u, mx) / mx * 100:.2f}%" title="decode {fmt_ns(u)}"></i>'
            f'<i class="seg-h" style="width:{min(h, max(0, mx - u)) / mx * 100:.2f}%" title="root {fmt_ns(h)}"></i>'
            f'<i class="seg-m" style="width:{min(m, max(0, mx - u - h)) / mx * 100:.2f}%" title="encode {fmt_ns(m)}"></i></div>'
            f'<div class="v">{fmt_ns(tot)}{" →" if tot > mx else ""}</div></div>' for tot, l, u, h, m in rows)
        out += f'<div class="panel"><div class="pt">{CNAME[c]}</div><div class="ps">decode, hash and re-encode one object; bars past six times the fastest are cut and marked →</div>{lines}</div>'
    legend = ('<div class="legend"><span><i class="seg-u"></i>Decode</span><span><i class="seg-h"></i>Root</span>'
              '<span><i class="seg-m"></i>Encode</span></div>')
    return legend + '<div class="sm" style="grid-template-columns:repeat(auto-fill,minmax(min(420px,100%),1fr))">' + out + '</div>'


def grouped(groups, series, unit=1e6, suffix=' ms', height=300, label=''):
    """Grouped bars. groups: [(name, note, [value or None per series])]; series: [(name, colour)]."""
    W, H, L, T, B = 900, height, 60, 22, 56
    mx = max(v for _, _, vs in groups for v in vs if v) * 1.1
    step = next(x for x in (1, 2, 5, 10, 20, 25, 50, 100) if mx / unit / x <= 5)
    Y = lambda v: T + (H - T - B) * (1 - v / mx)
    g = ''
    for i in range(int(mx / unit / step) + 1):
        y = Y(i * step * unit)
        g += f'<line x1="{L}" x2="{W}" y1="{y:.1f}" y2="{y:.1f}" stroke="var(--line)" stroke-dasharray="{"0" if i == 0 else "2 4"}"/>'
        g += f'<text x="{L - 8}" y="{y + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{i * step}{suffix}</text>'
    slot = (W - L) / len(groups); bw = min(70, slot * 0.8 / len(series))
    for i, (name, note, vs) in enumerate(groups):
        cx = L + slot * (i + 0.5); x0 = cx - bw * len(series) / 2
        for j, v in enumerate(vs):
            if v is None: continue
            x = x0 + j * bw
            g += f'<rect x="{x + 2:.1f}" y="{Y(v):.1f}" width="{bw - 4:.1f}" height="{Y(0) - Y(v):.1f}" fill="{series[j][1]}"/>'
            g += f'<text x="{x + bw / 2:.1f}" y="{Y(v) - 6:.1f}" text-anchor="middle" font-size="13" fill="var(--fg)">{v / unit:.1f}</text>'
        g += f'<text x="{cx:.1f}" y="{H - B + 22}" text-anchor="middle" font-size="15" font-weight="600" fill="var(--fg)">{esc(name)}</text>'
        g += f'<text x="{cx:.1f}" y="{H - B + 41}" text-anchor="middle" font-size="13" fill="var(--fg-muted)">{esc(note)}</text>'
    legend = ''.join(f'<span><i style="background:{c}"></i>{esc(n)}</span>' for n, c in series)
    return f'<div class="legend">{legend}</div><svg viewBox="0 0 {W} {H}" width="100%" role="img" aria-label="{esc(label)}">{css_vars(g)}</svg>'

def svg_line(series, xlabels, notes=(), height=300, yfmt=lambda v: f'{v:.2f}', ylabel='', ref=None):
    """series: [(name, [y or None...], highlight)], log y. notes: [(x_between_index_float, number)] dashed rules."""
    W, H, L, R, T, B = 960, height, 56, 24, 30, 64
    ys = [y for _, v, _ in series for y in v if y]
    lo, hi = min(ys + ([ref] if ref else [])) * 0.9, max(ys + ([ref] if ref else [])) * 1.1
    X = lambda i: L + (W - L - R) * (i / max(1, len(xlabels) - 1))
    Y = lambda v: T + (H - T - B) * (1 - (math.log(v) - math.log(lo)) / (math.log(hi) - math.log(lo)))
    g = ''
    ticks = [x for x in (0.7, 1, 1.5, 2, 4, 8) if lo <= x <= hi]
    for v in ticks:
        g += f'<line x1="{L}" x2="{W - R}" y1="{Y(v):.1f}" y2="{Y(v):.1f}" stroke="var(--line)" stroke-dasharray="{"0" if v == ref else "2 4"}" {"stroke-width=1.4" if v == ref else ""}/>'
        g += f'<text x="{L - 8}" y="{Y(v) + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{yfmt(v)}</text>'
    if ref: g += f'<text x="{L + 6}" y="{Y(ref) - 6:.1f}" font-size="12" fill="var(--fg-muted)">level with libssz</text>'
    for xi, n in notes:
        x = X(xi)
        g += f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{T}" y2="{H - B}" stroke="var(--highlight)" stroke-dasharray="3 4"/>'
        g += f'<circle cx="{x:.1f}" cy="{T + 9}" r="9" fill="var(--bg)" stroke="var(--highlight)"/><text x="{x:.1f}" y="{T + 13}" text-anchor="middle" font-size="12" fill="var(--highlight)">{n}</text>'
    for i, lab in enumerate(xlabels):
        g += f'<text x="{X(i):.1f}" y="{H - B + 20}" text-anchor="end" transform="rotate(-35 {X(i):.1f} {H - B + 20})" font-size="12" fill="var(--fg-muted)" font-family="var(--font-mono)">{esc(lab)}</text>'
    for name, vals, hl in series:
        pts = [(X(i), Y(v)) for i, v in enumerate(vals) if v]
        if not pts: continue
        col = hl or 'var(--line-strong)'
        g += f'<polyline points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in pts)}" fill="none" stroke="{col}" stroke-width="{2.4 if hl else 1.6}" />'
        g += ''.join(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{3.2 if hl else 2.2}" fill="{col}"/>' for x, y in pts)

    return f'<svg viewBox="0 0 {W} {H}" width="100%" role="img" aria-label="{esc(ylabel)}">{css_vars(g)}</svg>'

def css_vars(svg):
    """SVG presentation attributes ignore var(); move those into style."""
    def fix(m):
        tag, attrs = m.group(1), m.group(2)
        styles = [f'{k}:{v}' for k, v in re.findall(r'\s(stroke|fill|font-family)="(var\([^"]*\))"', attrs)]
        if not styles: return m.group(0)
        attrs = re.sub(r'\s(stroke|fill|font-family)="var\([^"]*\)"', '', attrs)
        end = '/' if attrs.rstrip().endswith('/') else ''
        attrs = attrs.rstrip().rstrip('/')
        return f'<{tag}{attrs} style="{";".join(styles)}"{end}>'
    return re.sub(r'<(\w+)((?:\s[^<>]*)?)>', fix, svg)

def main():
    s = {}
    for f in ('go.csv', 'rust.csv', 'rattle.csv') + ((f'rattle-{REL}.csv',) if NEW else ()): s.update(load_samples(os.path.join(DATA, f)))
    t, _ = best_variant({k: v for k, v in s.items() if not k[0].startswith('rattle') or k[:2] == (US, 'avx512')})
    libs = sorted({l for (l, c, o) in t if all((l, cc, oo) in t for cc in ('block-mainnet', 'state-mainnet') for oo in OPS)})
    import content, dynamic, network, performance
    os.makedirs(SITE, exist_ok=True)
    pages = content.pages(t, libs, s)
    pages['network.html'] = ('Live networks', network.page())
    pages['performance.html'] = ('Performance', performance.page(t, libs, s))
    pages['dynamic.html'] = ('Next to dynamic-ssz', dynamic.page(t))
    shutil.copy(os.path.join(ROOT, 'tools/site/js/wheel-view.js'), os.path.join(SITE, 'assets'))
    for f, (title, body) in pages.items():
        open(os.path.join(SITE, f), 'w').write(page(f, title, body))
        print('wrote', f)

if __name__ == '__main__':
    sys.modules['build'] = sys.modules['__main__']
    main()
