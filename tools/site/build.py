#!/usr/bin/env python3
"""Build the rattle-ssz results site into site/ from the clean benchmark CSVs and the evidence logs.

Usage: tools/site/build.py DATA_DIR
DATA_DIR holds samples.csv (library,variant,case,op,sample_ns), and optionally history.csv
(commit,variant,case,op,sample_ns), forks.csv (fork,op,sample_ns,bytes), typed.csv
(variant,case,op,sample_ns) and env.txt. Pages are static HTML in the Stone theme.
"""
import csv, html, json, math, os, re, statistics, sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SITE = os.path.join(ROOT, 'site')
DATA = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'docs/bench-clean')
esc = html.escape
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

CASES = ['block-mainnet', 'block-minimal', 'state-mainnet', 'state-minimal']
OPS = ['HashTreeRoot', 'Marshal', 'Unmarshal']
CNAME = {'block-mainnet': 'Block, mainnet', 'block-minimal': 'Block, minimal',
         'state-mainnet': 'State, mainnet', 'state-minimal': 'State, minimal'}
ONAME = {'HashTreeRoot': 'Hash tree root', 'Marshal': 'Marshal', 'Unmarshal': 'Unmarshal'}
US = 'rattle-ssz'

PAGES = [('index.html', 'Overview'), ('proofs.html', 'What we proved'), ('performance.html', 'Performance'),
         ('adoption.html', 'Using it'), ('appendix.html', 'Appendix')]

CSS = """
html{background:var(--bg);color:var(--fg)}
body{margin:0;font-family:var(--font-body,"Outfit",system-ui,sans-serif);font-weight:400;font-size:16px;line-height:1.6}
.page{max-width:1080px;margin:0 auto;padding:0 5vw 96px}
header.site{display:flex;flex-wrap:wrap;align-items:baseline;gap:8px 28px;padding:28px 0 20px;border-bottom:var(--rule-thin,1px) solid var(--line)}
header.site .mark{font-weight:600;font-size:18px;letter-spacing:-.01em;color:var(--fg);text-decoration:none}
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
.fig{margin:24px 0 8px}.fig .cap{font-size:13px;color:var(--fg-muted);margin-top:10px;max-width:72ch}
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
.hb.u .b i{background:var(--signal)} .hb .b span{position:absolute;top:-3px;font-size:11px;color:var(--fg-muted);white-space:nowrap;padding-left:4px}.hb .b span.in{padding:0 4px 0 0;color:var(--fg)}
/* heatmap */
.hm{border-collapse:separate;border-spacing:2px;font-size:12px}
.hm th{font-weight:300;font-size:11px;color:var(--fg-muted);text-align:left;padding:2px 6px;white-space:nowrap}
.hm th.col{writing-mode:vertical-rl;transform:rotate(180deg);height:165px;text-align:left;vertical-align:bottom}
.hm td{width:44px;height:30px;text-align:center;font-variant-numeric:tabular-nums;border-radius:2px}
.hm td.na{color:var(--fg-muted);background:transparent}
.hm tr.u th{color:var(--signal);font-weight:600}
/* stacked */
.st{display:grid;grid-template-columns:118px minmax(0,1fr) 84px;align-items:center;gap:0 10px;font-size:12px;line-height:20px}
.st .l{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:var(--fg-muted)} .st.u .l{color:var(--signal);font-weight:600}
.st .b{display:flex;height:14px} .st .b i{display:block;height:100%} .st .v{text-align:right;font-variant-numeric:tabular-nums;color:var(--fg-muted)}
.seg-u{background:var(--accent)} .seg-h{background:var(--highlight)} .seg-m{background:var(--line-strong)}
svg text{font-family:inherit}
@media (max-width:640px){body{font-size:15px}.hb,.st{grid-template-columns:96px minmax(0,1fr)}.st .v{display:none}}
"""

def page(fname, title, body, lede=''):
    nav = ''.join(f'<a href="{f}"{" aria-current=page" if f == fname else ""}>{esc(n)}</a>' for f, n in PAGES)
    return f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{esc(title)} · rattle-ssz</title><link rel="stylesheet" href="assets/stone.css"><style>{CSS}</style></head>
<body><div class="page"><header class="site"><a class="mark" href="index.html">rattle-ssz</a><nav>{nav}</nav></header>
{body}
<footer>rattle-ssz is a formally verified SSZ library written in Rattle. Code and raw data: <a href="https://github.com/parithosh/rattle-ssz">github.com/parithosh/rattle-ssz</a>. Built from commit {esc(COMMIT)}.</footer>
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

# ---------------------------------------------------------------- charts
LANG = {'rattle-ssz': 'Rust', 'libssz': 'Rust', 'grandine': 'Rust', 'lighthouse': 'Rust', 'ssz-rs': 'Rust',
        'libssz-latest': 'Rust'}
def lang(lib): return LANG.get(lib, 'Go')

def small_multiples(t, libs):
    out = []
    for o in OPS:
        for c in CASES:
            rows = sorted(((t[(l, c, o)], l) for l in libs if (l, c, o) in t))
            ours = t[(US, c, o)]; cap = ours * 6
            bars = ''
            for v, l in rows:
                w = min(v, cap) / cap * 100
                lab = fmt_ns(v) + (f'  ({v / ours:.1f}×)' if l != US else '') + (' →' if v > cap else '')
                bars += (f'<div class="hb{" u" if l == US else ""}"><div class="l" title="{esc(l)}">{esc(l)}</div>' +
                         (f'<div class="b"><i style="width:{w:.1f}%"></i><span style="left:{w:.1f}%">{esc(lab)}</span></div></div>' if w < 55 else
                          f'<div class="b"><i style="width:{w:.1f}%"></i><span class="in" style="right:{100 - w:.1f}%">{esc(lab)}</span></div></div>'))
            rank = [l for _, l in rows].index(US) + 1
            out.append(f'<div class="panel"><div class="pt">{CNAME[c]} · {ONAME[o].lower()}</div>'
                       f'<div class="ps">rattle-ssz is #{rank} of {len(rows)}</div>{bars}</div>')
    return '<div class="sm">' + ''.join(out) + '</div>'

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
            f'<i class="seg-u" style="width:{min(u, mx) / mx * 100:.2f}%" title="unmarshal {fmt_ns(u)}"></i>'
            f'<i class="seg-h" style="width:{min(h, max(0, mx - u)) / mx * 100:.2f}%" title="hash tree root {fmt_ns(h)}"></i>'
            f'<i class="seg-m" style="width:{min(m, max(0, mx - u - h)) / mx * 100:.2f}%" title="marshal {fmt_ns(m)}"></i></div>'
            f'<div class="v">{fmt_ns(tot)}{" →" if tot > mx else ""}</div></div>' for tot, l, u, h, m in rows)
        out += f'<div class="panel"><div class="pt">{CNAME[c]}</div><div class="ps">decode, hash and re-encode one object; bars past six times the fastest are cut and marked →</div>{lines}</div>'
    legend = ('<div class="legend"><span><i class="seg-u"></i>Unmarshal</span><span><i class="seg-h"></i>Hash tree root</span>'
              '<span><i class="seg-m"></i>Marshal</span></div>')
    return legend + '<div class="sm" style="grid-template-columns:repeat(auto-fill,minmax(min(420px,100%),1fr))">' + out + '</div>'

DASH = {'Marshal, portable': '6 4', 'Unmarshal, portable': '1.5 3.5'}
def svg_line(series, xlabels, notes=(), height=300, yfmt=lambda v: f'{v:.2f}', ylabel='', ref=None):
    """series: [(name, [y or None...], highlight)], log y. notes: [(x_between_index_float, number)] dashed rules."""
    W, H, L, R, T, B = 960, height, 56, 24, 30, 64
    ys = [y for _, v, _ in series for y in v if y]
    lo, hi = min(ys + ([ref] if ref else [])) * 0.9, max(ys + ([ref] if ref else [])) * 1.1
    X = lambda i: L + (W - L - R) * (i / max(1, len(xlabels) - 1))
    Y = lambda v: T + (H - T - B) * (1 - (math.log(v) - math.log(lo)) / (math.log(hi) - math.log(lo)))
    g = ''
    ticks = [x for x in (0.5, 0.75, 1, 1.5, 2, 4, 8, 16, 32, 64) if lo <= x <= hi]
    for v in ticks:
        g += f'<line x1="{L}" x2="{W - R}" y1="{Y(v):.1f}" y2="{Y(v):.1f}" stroke="var(--line)" stroke-dasharray="{"0" if v == ref else "2 4"}" {"stroke-width=1.4" if v == ref else ""}/>'
        g += f'<text x="{L - 8}" y="{Y(v) + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{yfmt(v)}</text>'
    if ref: g += f'<text x="{L + 6}" y="{Y(ref) - 6:.1f}" font-size="12" fill="var(--fg-muted)">tied with the best rival</text>'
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
        g += f'<polyline points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in pts)}" fill="none" stroke="{col}" stroke-width="{2.4 if hl else 1.6}" stroke-dasharray="{DASH.get(name, "0")}"/>'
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

# ---------------------------------------------------------------- performance page
HISTORY = ['5a547b8', '087f27a', 'a696062', '3057dac', 'cdf29cb', '41011f6', '47594ad', '000d5d5', 'cce7b00', '89935d8', '0744c7e', '49e2648']
NOTES = [  # what we tried between commits: (after commit, text); shown as dashed rules on the history chart
    ('3057dac', 'Started an automated search: many short-lived agents, each starting from the best code so far and keeping a change only if the proofs and the benchmark improved.'),
    ('41011f6', 'Ran four more searches on other machines. Their gains didn\u2019t reproduce on the reference machine, so we stopped them.'),
    ('000d5d5', 'Redesigned Unmarshal by hand after profiling against libssz: 38% of our time was the allocator.'),
    ('cce7b00', 'Wrote AVX-512 SHA-256 kernels in Rattle\u2019s verified assembly. Rattle has no rotate instruction, so each rotate costs three.'),
    ('89935d8', 'Tried and dropped: zero-copy hash groups (only 4% of block pairs qualify), word-block nodes (slower), inlined accessors (2.5% slower).'),
]

def verdicts(t, best_rival):
    r = [t[(US, *k)] / best_rival[k][0] for k in best_rival]
    return sum(x < 1 / 1.03 for x in r), sum(1 / 1.03 <= x <= 1.03 for x in r)

def performance(t, var, libs, data):
    cols = [(c, o) for o in OPS for c in CASES]
    best_rival = {k: min((t[(l, *k)], l) for l in libs if l != US and (l, *k) in t) for k in cols}
    margins = [best_rival[k][0] / t[(US, *k)] for k in cols]
    wins, ties = verdicts(t, best_rival)
    nlib = len(libs)
    close = [(c, o) for (c, o) in cols if t[(US, c, o)] >= best_rival[(c, o)][0] / 1.03]
    closes = '; '.join(f'{CNAME[c].lower()} {ONAME[o].lower()}: {t[(US, c, o)] / best_rival[(c, o)][0]:.2f}× {best_rival[(c, o)][1]}' for c, o in close)
    b = f"""<h1>On the benchmark\u2019s own data, rattle-ssz\u2019s packed path beats every other library in {wins} of 12 cases and is level on block hashing. On blocks it never saw, it falls behind.</h1>
<p class="lede">We ran pk910\u2019s SSZ benchmark (commit fbd02026) on one quiet machine: the same Deneb blocks and states, one CPU core, 10 samples each.
Every Go library ran through the benchmark\u2019s own harness. We built each of the four Rust libraries twice, for the native CPU and for the native CPU without AVX, and kept whichever was faster in each case. For libssz (lambdaclass/libssz 054c12e, default features) that meant the build without AVX for hashing, and the native one for the rest. The Rust harness is on the <a href="https://github.com/parithosh/rattle-ssz/tree/rust-competitors">rust-competitors</a> branch.</p>
<div class="keys">
 <div class="key"><div class="v num">{wins} of 12</div><div class="d">cases where we are fastest by more than 3%</div></div>
 <div class="key"><div class="v num">{len(close)} of 12</div><div class="d">within 3%, our time over the best: {esc(closes)}</div></div>
 <div class="key"><div class="v num">{1 / max(margins):.2f}×–{1 / min(margins):.2f}×</div><div class="d">our time over the best rival\u2019s, across all 12 cases</div></div>
 <div class="key"><div class="v num">{nlib}</div><div class="d">libraries: {sum(lang(l) == "Go" for l in libs)} in Go, {sum(lang(l) == "Rust" for l in libs)} in Rust. Four Go libraries have no minimal preset, so minimal cases have 8</div></div>
</div>
<p>Four caveats come first, because they change how to read everything below. On blocks our decoder is tuned to the benchmark\u2019s data: on <a href="#heldout">Electra blocks it never saw</a>, libssz decodes two to three times faster and hashes up to 1.4 times faster. Our fast path decodes into a validated record that keeps the input bytes, not into native structs, and our path that does build full values is <a href="#typed">much slower</a>. The hash tree root numbers need AVX-512; on a CPU without it, <a href="#builds">the portable build</a> loses every hash tree root case. And the machine is a cloud VM. There, hashing built for the native CPU was much slower than the same code built without AVX: 33 times on blocks and 140 times on states for libssz, up to 9 times for lighthouse, and barely at all for grandine. We used each library\u2019s faster build. We expect bare metal not to show this effect, but we haven\u2019t had one to check. Details are in the <a href="appendix.html#methods">appendix</a>.</p>

<h2>Every case at a glance</h2>
<p>Each panel is one benchmark case. Bars are times, fastest at the top, and ours is the red one. Bars past six times ours are cut short and marked with an arrow.</p>
<div class="fig">{small_multiples(t, libs)}</div>

<h2>How far each library sits from the best</h2>
<p>Each cell is a library\u2019s time divided by the fastest time in that column, so 1.00 marks the winner. Darker is closer to the best. Rows are sorted by the geometric mean on the right.</p>
<div class="fig">{heat(t, libs)}<div class="cap">A dot means the library has no result for that case. Some Go libraries only implement the mainnet preset.</div></div>

<h2>A full round trip</h2>
<p>A node that receives a block decodes it, hashes it and often writes it back out. Stacking the three operations shows the cost end to end. On blocks, hashing is nearly all of it. So the round trip follows block hashing: libssz is 1.5% faster on a mainnet block, we are 0.7% faster on a minimal one, and on states we are 18 to 26% faster.</p>
<div class="fig">{stacked(t, libs)}</div>
"""
    b += second_machine(data, t, best_rival)
    b += history_section(data, best_rival)
    b += forks_section(data)
    b += typed_section(data, t, best_rival)
    b += builds_section(data, best_rival)
    return b

def ab_raw(path):
    """ab.py raw rows (name,case,op,round,ns) -> {(name, case, op): [ns...]} and per-round pairs."""
    d = defaultdict(dict)
    for line in open(path):
        n, c, o, r, ns = line.strip().split(',')
        d[(c, o)].setdefault(n, {})[int(r)] = float(ns)
    return d

def paired(d, k, ours='ours', rivals=('libssz-native', 'libssz-noavx')):
    """Median of our time over the best libssz build, per round, and the spread of those ratios."""
    rows = d[k]
    rs = sorted(rows[ours][r] / min(rows[x][r] for x in rivals if x in rows and r in rows[x]) for r in rows[ours])
    return med(rs), rs[0], rs[-1], len(rs)

def second_machine(data, t, best_rival):
    sm = os.path.join(data, 'second-machine')
    if not os.path.exists(os.path.join(sm, 'roundtrip.raw')): return ''
    rt, htr, ho = (ab_raw(os.path.join(sm, f)) for f in ('roundtrip.raw', 'htr.raw', 'heldout.raw'))
    out = ''
    # block hashing on two machines
    rows = ''
    for c in ('block-mainnet', 'block-minimal'):
        m, lo, hi, n = paired(htr, (c, 'HashTreeRoot'), rivals=('libssz-noavx',))
        clean = t[(US, c, 'HashTreeRoot')] / best_rival[(c, 'HashTreeRoot')][0]
        rows += f'<tr><td>{CNAME[c]}</td><td class="n">{clean:.2f}×</td><td class="n">{m:.2f}× <span class="muted">({lo:.2f}–{hi:.2f})</span></td></tr>'
    out += f"""<h2 id="block-htr">Block hashing is a tie: 2% behind libssz on one machine and 6% ahead on another</h2>
<p>These are the only two cases where the result depends on the machine. On the clean machine, with the libraries run one after another, we were 2% behind libssz on a mainnet block and level on a minimal one. Then we reran both on a second machine of the same type, alternating the two binaries every round so that drift hits both alike. There we came out ahead. Two runs of our identical binary on the clean machine also differed by 4.6%, which is as large as the effect. So we call it level, and don\u2019t claim either.</p>
<div class="scroll"><table class="t"><tr><th>Case, hash tree root</th><th class="n">Clean machine, sequential</th><th class="n">Second machine, interleaved, median (range)</th></tr>{rows}</table></div>
<div class="cap">Our time over libssz\u2019s, built without AVX, its faster build here. Fifteen alternating rounds. Raw rows are in docs/bench-clean/second-machine/.</div>"""
    # measured round trip
    rows = ''
    for c in CASES:
        m, lo, hi, n = paired(rt, (c, 'RoundTrip'))
        rows += f'<tr><td>{CNAME[c]}</td><td class="n">{fmt_ns(med(list(rt[(c, "RoundTrip")]["ours"].values())))}</td><td class="n">{fmt_ns(min(med(list(rt[(c, "RoundTrip")][x].values())) for x in ("libssz-native", "libssz-noavx")))}</td><td class="n">{m:.2f}× <span class="muted">({lo:.2f}–{hi:.2f})</span></td></tr>'
    rr = [paired(rt, (c, 'RoundTrip'))[0] for c in CASES]
    out += f"""<h2 id="roundtrip">Measured as one pipeline, our round trip takes {min(rr):.2f} to {max(rr):.2f} of libssz\u2019s time</h2>
<p>The stacked bars above add up medians from separate runs, which isn\u2019t the same as doing the work. So we also timed the whole thing in one loop in one binary per library: decode, hash and re-encode, against libssz, on the second machine, alternating the binaries every round. For libssz we ran both its builds and kept the faster one each round. On blocks the result matches the bars. On states libssz\u2019s pipeline costs more than its parts added up, by about a third; we haven\u2019t looked into why, and its separate timings above are the conservative comparison.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th class="n">rattle-ssz</th><th class="n">libssz</th><th class="n">Ours over libssz, median (range)</th></tr>{rows}</table></div>"""
    # held-out
    rows = ''; allr = []
    for kind in ('block', 'state'):
        for o in OPS + ['RoundTrip']:
            ks = [k for k in ho if k[0].startswith(f'electra-{kind}-') and k[1] == o]
            rs = [paired(ho, k)[0] for k in ks]; allr += rs
            rows += f'<tr><td>Electra {kind}, {ONAME.get(o, "round trip").lower()}</td><td class="n">{len(ks)}</td><td class="n">{med(rs):.2f}×</td><td class="n">{min(rs):.2f}–{max(rs):.2f}×</td></tr>'
    def grp(kind, o):
        return med([paired(ho, k)[0] for k in ho if k[0].startswith(f'electra-{kind}-') and k[1] == o])
    bu, bh, sh = grp('block', 'Unmarshal'), grp('block', 'HashTreeRoot'), grp('state', 'HashTreeRoot')
    out += f"""<h2 id="heldout">On inputs we never tuned for, states hold up and blocks don\u2019t: Electra blocks decode {bu:.1f}× slower than libssz</h2>
<p>An optimizer that sees only four fixtures can overfit to them, and ours did. After the work was done we took ten inputs it never saw: the five random Electra mainnet blocks and five random states from consensus-specs\u2019 ssz_static tests, a different fork with different data. Both libraries check each one against its official root before timing. On states the picture holds: hashing takes {sh:.2f} of libssz\u2019s time and encoding about 0.6, with decoding level. On blocks it doesn\u2019t. A profile of decoding one of them puts a third of the time in recomputing the schema\u2019s field widths for each element, and about a sixth in allocation. Our decoder works from the schema at run time, and the fast paths we added for the benchmark\u2019s blocks skip most of that work; these blocks mostly miss them. Hashing these blocks takes {bh:.2f} of libssz\u2019s time. Encoding stays well ahead everywhere. The benchmark wins above are real, but on blocks they are partly specific to the benchmark\u2019s data, and closing this gap is the next piece of work.</p>
<div class="scroll"><table class="t"><tr><th>Input, operation</th><th class="n">Inputs</th><th class="n">Ours over libssz, median</th><th class="n">Range across inputs</th></tr>{rows}</table></div>
<div class="cap">Random test states are small (2.7 MB) and random blocks short (11 to 21 KB), unlike live ones. Five alternating rounds per input, second machine.</div>"""
    return out

def history_section(data, best_rival):
    p = os.path.join(data, 'history.csv')
    if not os.path.exists(p): return ''
    h = defaultdict(list)
    for r in csv.DictReader(open(p)):
        if r['op'] in OPS and r['case'] in CASES: h[(r['commit'], r['variant'], r['case'], r['op'])].append(float(r['sample_ns']))
    commits = [c for c in HISTORY if any(k[0] == c for k in h)]
    main = load_samples(os.path.join(data, 'samples.csv'))  # main's binary is 49e2648's: fill its portable point from the main run
    for (l, v, c, o), xs in main.items():
        if l == US and v == 'portable' and not h.get(('49e2648', 'portable', c, o)): h[('49e2648', 'portable', c, o)] = xs
    def gm(c, v, ops):
        rs = [med(h[(c, v, cc, o)]) / best_rival[(cc, o)][0] for cc in CASES for o in ops if (c, v, cc, o) in h]
        return math.exp(sum(map(math.log, rs)) / len(rs)) if len(rs) == 4 * len(ops) else None
    series = [('All 12, AVX-512 build', [gm(c, 'avx512', OPS) for c in commits], 'var(--signal)'),
              ('All 12, portable build', [gm(c, 'portable', OPS) for c in commits], 'var(--fg)')]
    series += [(ONAME[o] + ', portable', [gm(c, 'portable', [o]) for c in commits], None) for o in OPS]
    labels = commits
    notes = [(commits.index(a) + 0.5, i) for i, (a, _) in enumerate(NOTES, 1) if a in commits[:-1]]
    first, last = series[1][1][0], [v for v in series[0][1] if v][-1]
    chart = svg_line(series, labels, notes, height=380, ylabel='our time over the best rival', yfmt=lambda v: f'{v:g}×', ref=1)
    legend = ''.join(f'<span><svg width="22" height="8" style="margin-right:6px"><line x1="0" x2="22" y1="4" y2="4" style="stroke:{c or "var(--line-strong)"}" stroke-width="{2.4 if c else 1.6}" stroke-dasharray="{DASH.get(n, "0")}"/></svg>{esc(n)}</span>' for n, _, c in series)
    last_p = [v for v in series[1][1] if v][-1]
    items = ''.join(f'<li><span class="num" style="color:var(--highlight)">{i}</span> {esc(text)}</li>' for i, (_, text) in enumerate(NOTES, 1))
    return f"""<h2>In 23 hours of commits, from {first:.1f}× the best rival\u2019s time to {last_p:.2f}× portable and {last:.2f}× with AVX-512</h2>
<p>Each point is a commit on main, rebuilt and rerun on the same clean machine; the last point is the current main, whose binary is unchanged since 49e2648. The y axis is our time divided by the best rival\u2019s, on a log scale: lower is better, and 1× means tied. The black line is the portable build across all 12 cases and the red one the AVX-512 build, which exists from 89935d8 on. The gray lines split the portable build by operation. Every commit on this chart passes every proof.</p>
<div class="fig"><div class="legend">{legend}</div>{chart}<ol class="cap" style="list-style:none;padding:0">{items}</ol><div class="cap">Read small steps with care. The 49e2648 AVX-512 binary is byte-identical to the current main\u2019s, yet its block hash time differed by 4.6% between the history run and the main run, so differences under about 5% between neighbouring points are noise. The bump at 0744c7e is that: an interleaved recheck put it level with 89935d8. The portable line\u2019s last point is the main run of that same binary.</div></div>"""

def forks_section(data):
    p = os.path.join(data, 'forks.csv')
    if not os.path.exists(p): return ''
    f = defaultdict(list); size = {}
    for r in csv.DictReader(open(p)):
        f[(r['fork'], r['variant'], r['op'])].append(float(r['sample_ns'])); size[r['fork']] = int(r['bytes'])
    forks = [x for x in ('deneb', 'electra', 'fulu', 'gloas') if (x, 'avx512', 'HashTreeRoot') in f]
    builds = [('avx512', 'AVX-512 build', 'var(--signal)'), ('portable', 'Portable build', 'var(--fg-muted)')]
    W, H, L, T, B = 900, 320, 60, 20, 70
    mx = max(med(v) for k, v in f.items() if k[2] == 'HashTreeRoot') * 1.12
    Y = lambda v: T + (H - T - B) * (1 - v / mx)
    g = ''
    for t in range(0, int(mx / 1e6) + 1, 20):
        g += f'<line x1="{L}" x2="{W}" y1="{Y(t * 1e6):.1f}" y2="{Y(t * 1e6):.1f}" stroke="var(--line)" stroke-dasharray="{"0" if t == 0 else "2 4"}"/>'
        g += f'<text x="{L - 8}" y="{Y(t * 1e6) + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{t} ms</text>'
    slot = (W - L) / len(forks); bw = slot * 0.26
    for i, x in enumerate(forks):
        cx = L + slot * (i + 0.5)
        for j, (b, _, col) in enumerate(builds):
            if (x, b, 'HashTreeRoot') not in f: continue
            v = med(f[(x, b, 'HashTreeRoot')]); x0 = cx + (j - 1) * bw * 1.1 + bw * 0.05
            g += f'<rect x="{x0:.1f}" y="{Y(v):.1f}" width="{bw:.1f}" height="{Y(0) - Y(v):.1f}" fill="{col}"/>'
            g += f'<text x="{x0 + bw / 2:.1f}" y="{Y(v) - 6:.1f}" text-anchor="middle" font-size="13" fill="var(--fg)">{v / 1e6:.1f}</text>'
        g += f'<text x="{cx:.1f}" y="{H - B + 24}" text-anchor="middle" font-size="15" font-weight="600" fill="var(--fg)">{x.title()}</text>'
        delta = size[x] - size[forks[0]]
        g += f'<text x="{cx:.1f}" y="{H - B + 44}" text-anchor="middle" font-size="12" fill="var(--fg-muted)">{size[x]:,} B{f" (+{delta:,})" if delta else ""}</text>'
    legend = ''.join(f'<span><i style="background:{c}"></i>{n}</span>' for _, n, c in builds)
    chart = f'<svg viewBox="0 0 {W} {H}" width="100%" role="img" aria-label="State hash tree root by fork">{css_vars(g)}</svg>'
    rows = ''.join(f'<tr><td>{x.title()}</td><td class="n">{size[x]:,}</td>' + ''.join(
        f'<td class="n">{fmt_ns(med(f[(x, "avx512", o)]))}</td>' for o in OPS) + '</tr>' for x in forks)
    d, gl = med(f[(forks[0], 'avx512', 'HashTreeRoot')]), med(f[(forks[-1], 'avx512', 'HashTreeRoot')])
    return f"""<h2>State hash tree root, fork by fork: the type grows by {size[forks[-1]] - size[forks[0]]:,} bytes and the cost doesn\u2019t move</h2>
<p>We built each fork\u2019s mainnet BeaconState from the benchmark\u2019s Deneb state: the same 16.8 MB of validators and balances, with every field a fork adds set to its default. So the columns compare types, not data. Hash tree root went from {d / 1e6:.1f} ms at Deneb to {gl / 1e6:.1f} ms at Gloas, which is inside the noise. A live Electra state, with real pending deposits and consolidations, would cost more because it holds more data, not because of the type.</p>
<div class="fig"><div class="legend">{legend}</div>{chart}
<div class="scroll"><table class="t"><tr><th>Fork</th><th class="n">Encoded bytes</th><th class="n">Hash tree root</th><th class="n">Marshal</th><th class="n">Unmarshal</th></tr>{rows}</table></div>
<div class="cap">AVX-512 build in the table. Gloas is as of consensus-specs v1.6.1. The current Gloas draft has since moved to a progressive container with builder fields, which our constructors don\u2019t follow yet.</div></div>"""

def typed_section(data, t, best_rival):
    p = os.path.join(data, 'typed.csv')
    if not os.path.exists(p): return ''
    ty = defaultdict(list)
    for r in csv.DictReader(open(p)):
        if r['variant'] == 'avx512': ty[(r['case'], r['op'])].append(float(r['sample_ns']))
    pairs = [('Unmarshal', 'TypedUnmarshal', 'decode'), ('Marshal', 'TypedMarshal', 'encode'), ('HashTreeRoot', 'TypedHashTreeRoot', 'hash tree root')]
    rows = ''
    for c in CASES:
        for po, to, name in pairs:
            br = best_rival[(c, po)]
            rows += (f'<tr><td>{CNAME[c]}</td><td>{name}</td><td class="n">{fmt_ns(t[(US, c, po)])}</td><td class="n">{t[(US, c, po)] / br[0]:.2f}×</td>'
                     f'<td class="n">{fmt_ns(med(ty[(c, to)]))}</td><td class="n">{med(ty[(c, to)]) / br[0]:.0f}×</td><td>{esc(br[1])} {fmt_ns(br[0])}</td></tr>')
    rr = [med(ty[(c, to)]) / best_rival[(c, po)][0] for c in CASES for po, to, _ in pairs]
    head = '<th>Case</th><th>Operation</th><th class="n">Packed</th><th class="n">vs best</th><th class="n">Typed</th><th class="n">vs best</th><th>Best rival</th>'
    byop = {name: [med(ty[(c, to)]) / best_rival[(c, po)][0] for c in CASES] for po, to, name in pairs}
    spans = '; '.join(f'{n} {min(v):.0f} to {max(v):.0f} times' for n, v in byop.items())
    return f"""<h2 id="typed">Decoding to full values, our typed path takes {min(rr):.0f} to {max(rr):.0f} times as long as libssz</h2>
<p>Everything above uses our packed path. <code>unpack</code> checks every byte against the spec and keeps one copy of the input in a validated record. <code>hash_tree_root</code> and <code>encode</code> then work from that record. It doesn\u2019t give you fields: a packed record hands out its variable-size children by index, and reading a fixed field such as a slot means expanding it to values. Rival libraries decode into native structs, which is more work and more useful. If what you need is to check a block, hash it and pass it on, the packed path is the honest comparison. If you need every field as a typed value, the comparison is our typed path: <code>decode</code> into an owned <code>Value</code> tree, <code>encode</code> and <code>hash_tree_root</code> from it. Against libssz that is {spans}. It\u2019s the generic code we proved first, and nobody has optimized it yet. Turning a packed record into values (<code>expand</code>) costs about the same as a typed decode.</p>
<div class="scroll"><table class="t"><tr>{head}</tr>{rows}</table></div>"""

def builds_section(data, best_rival):
    p = os.path.join(data, 'samples.csv')
    s = load_samples(p)
    have = {v for (l, v, c, o) in s if l == US}
    if not {'avx512', 'portable'} <= have: return ''
    rows = ''
    for o in OPS:
        for c in CASES:
            a, q = med(s[(US, 'avx512', c, o)]), med(s[(US, 'portable', c, o)])
            br = best_rival[(c, o)][0]
            rows += f'<tr><td>{CNAME[c]} · {ONAME[o].lower()}</td><td class="n">{fmt_ns(a)}</td><td class="n">{a / br:.2f}×</td><td class="n">{fmt_ns(q)}</td><td class="n">{q / br:.2f}×</td></tr>'
    lost = [f'{CNAME[c].lower()}' for c in CASES if best_rival[(c, 'HashTreeRoot')][0] < med(s[(US, 'portable', c, 'HashTreeRoot')])]
    return f"""<h2 id="builds">Without AVX-512, we lose all four hash tree root cases and keep the rest</h2>
<p>AVX-512 only changes hashing. Built without it, rattle-ssz runs on any x86-64-v3 machine, with the same proved code hashing eight lanes at a time instead of sixteen. Decode and encode don\u2019t change. Hash tree root does: libssz uses the CPU\u2019s SHA instructions, which Rattle\u2019s verified assembly can\u2019t express, and on a CPU without AVX-512 that wins. Ratios are our time over the best rival\u2019s, as everywhere on this site: below 1 is a win.</p>
<div class="scroll"><table class="t"><tr><th>Case</th><th class="n">AVX-512</th><th class="n">vs best</th><th class="n">Portable</th><th class="n">vs best</th></tr>{rows}</table></div>"""

def main():
    s = load_samples(os.path.join(DATA, 'samples.csv'))
    t, var = best_variant({k: v for k, v in s.items() if not (k[0] == US and k[1] != 'avx512')})  # ours: the AVX-512 build
    libs = sorted({l for (l, c, o) in t if all((l, cc, oo) in t for cc in ['block-mainnet', 'state-mainnet'] for oo in OPS)})
    os.makedirs(SITE, exist_ok=True)
    pages = {'performance.html': ('Performance', performance(t, var, libs, DATA))}
    try:
        import content
        pages.update(content.pages(t, libs, DATA))
    except ImportError:
        pass
    for f, (title, body) in pages.items():
        open(os.path.join(SITE, f), 'w').write(page(f, title, body))
        print('wrote', f)

if __name__ == '__main__':
    main()
