#!/usr/bin/env python3
"""Build the benchmark visual: bench.py FINAL_COMPARISON RUST_CSV MORNING_COMPARISON COMMIT OUT.html

FINAL_COMPARISON: official.sh's comparison.csv for the published commit (the Go suite fresh, and ours).
RUST_CSV: rust-official.sh's samples for lighthouse, ssz-rs, grandine and libssz on the same orb.
MORNING_COMPARISON: this morning's official comparison.csv (ours at cdf29cb), for the before column.
"""
import csv, math, sys
from collections import defaultdict
from statistics import mean
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from common import page, esc

final, rust, morning, commit, out = sys.argv[1:6]
OPS = ['HashTreeRoot', 'Marshal', 'Unmarshal']
CASES = [f'{p}_{o}' for o in OPS for p in ('BlockMainnet', 'BlockMinimal', 'StateMainnet', 'StateMinimal')]
OPNAME = {'HashTreeRoot': 'Hash tree root', 'Marshal': 'Marshal', 'Unmarshal': 'Unmarshal'}
PNAME = {'BlockMainnet': 'Block, mainnet', 'BlockMinimal': 'Block, minimal', 'StateMainnet': 'State, mainnet', 'StateMinimal': 'State, minimal'}

def load(comp):
    rows = defaultdict(dict)
    for r in csv.DictReader(open(comp)):
        rows[r['case']][r['library']] = float(r['mean_ns'])
    return rows
rows, before = load(final), load(morning)
samples = defaultdict(list)
for line in open(rust):
    p = line.strip().split(',')
    if len(p) == 4:
        samples[(p[1].title().replace('-', '') + '_' + p[2], p[0])].append(int(p[3]))
for (case, lib), v in samples.items():
    rows[case][lib] = mean(v)

def fmt(ns): return f'{ns / 1e6:.1f} ms' if ns >= 1e6 else f'{ns / 1e3:.1f} µs'
data = []
for c in CASES:
    ours = rows[c]['rattle']
    rivals = sorted(((l, t) for l, t in rows[c].items() if l != 'rattle'), key=lambda x: x[1])
    best = rivals[0]
    data.append(dict(case=c, ours=ours, rivals=rivals, best=best, ratio=ours / best[1],
                     before=before[c]['rattle'] / best[1], n=len(rivals) + 1,
                     rank=1 + sum(1 for _, t in rivals if t < ours)))
wins = sum(d['rank'] == 1 for d in data)
nlibs = len({l for d in data for l, _ in d['rivals']}) + 1
margin = [1 / d['ratio'] - 1 for d in data]
title = (f'rattle-ssz is the fastest of {nlibs} SSZ libraries in {wins} of 12 benchmark cases' if wins < 12 else
         f'rattle-ssz is the fastest of {nlibs} SSZ libraries in all 12 benchmark cases')

# Chart 1: every library's time as a multiple of ours, on a log axis from 0.5x to the slowest.
hi = max(t / d['ours'] for d in data for _, t in d['rivals'])
lo = min(0.8, min(d['best'][1] / d['ours'] for d in data))
L0, L1 = math.log(lo), math.log(hi * 1.05)
pos = lambda x: 100 * (math.log(x) - L0) / (L1 - L0)
ticks = [t for t in (0.5, 1, 2, 5, 10, 20, 50, 100) if lo <= t <= hi]

def strip_row(d):
    dots = ''.join(f'<i class="r" style="left:{pos(t / d["ours"]):.2f}%" title="{esc(l)}: {fmt(t)}, {t / d["ours"]:.2f}× ours"></i>'
                   for l, t in d['rivals'])
    b = d['best']; bx = b[1] / d['ours']
    return (f'<div class="row"><div class="lab">{PNAME[d["case"].split("_")[0]]}<span class="muted t"> · {fmt(d["ours"])}</span></div>'
            f'<div class="plot">{dots}<i class="o" style="left:{pos(1):.2f}%" title="rattle-ssz: {fmt(d["ours"])}"></i>'
            f'</div><div class="side">{esc(b[0])} <span class="num">{bx:.2f}×</span></div></div>')

grid = ''.join(f'<i class="tick" style="left:{pos(t):.2f}%"></i><span class="tl" style="left:{pos(t):.2f}%">{t:g}×</span>' for t in ticks)
groups = ''
for op in OPS:
    groups += f'<div class="op">{OPNAME[op]}</div>' + ''.join(strip_row(d) for d in data if d['case'].endswith(op))

# Chart 2: our time over the best rival's, this morning against now, same rival times for both.
B0, B1 = min(0.2, min(1 / d['before'] for d in data) * 0.95), max(1.6, max(1 / d['ratio'] for d in data) * 1.05)
bpos = lambda x: 100 * (math.log(x) - math.log(B0)) / (math.log(B1) - math.log(B0))
def dumb(d):
    a, b = bpos(1 / d['before']), bpos(1 / d['ratio'])
    return (f'<div class="row"><div class="lab">{PNAME[d["case"].split("_")[0]]} <span class="muted">{OPNAME[d["case"].split("_")[1]].lower()}</span></div>'
            f'<div class="plot"><i class="bar" style="left:{min(a, b):.2f}%;width:{abs(a - b):.2f}%"></i>'
            f'<i class="b" style="left:{a:.2f}%" title="This morning: {1 / d["before"]:.2f}×"></i><i class="o" style="left:{b:.2f}%" title="Now: {1 / d["ratio"]:.2f}×"></i>'
            f'</div><div class="side num"><span class="muted">{1 / d["before"]:.2f}× →</span> {1 / d["ratio"]:.2f}×</div></div>')
bt = [t for t in (0.2, 0.3, 0.5, 1, 1.5) if B0 <= t <= B1]
bgrid = ''.join(f'<i class="tick{" one" if t == 1 else ""}" style="left:{bpos(t):.2f}%"></i><span class="tl" style="left:{bpos(t):.2f}%">{t:g}×</span>' for t in bt)
order = sorted(data, key=lambda d: d['before'] / d['ratio'], reverse=True)
improved = sum(d['ratio'] < d['before'] for d in data)

table = ''.join(
    f'<tr><td>{PNAME[d["case"].split("_")[0]]}, {OPNAME[d["case"].split("_")[1]].lower()}</td><td class="n">{fmt(d["ours"])}</td>'
    f'<td class="n">{fmt(d["best"][1])}</td><td>{esc(d["best"][0])}</td><td class="n">{d["ratio"]:.2f}</td><td class="n">{d["rank"]} of {d["n"]}</td></tr>'
    for d in data)

css = """
.wrap{max-width:980px}
.legend{display:flex;flex-wrap:wrap;gap:4px 16px;font-size:12px;margin:0 0 8px}.legend span{display:inline-flex;align-items:center;gap:6px}
.chart{position:relative}
.row{display:grid;grid-template-columns:170px minmax(0,1fr) 190px;gap:0 12px;align-items:center;min-height:26px}
.side{font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.lab{font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.plot{position:relative;height:26px}
.plot i{position:absolute;top:50%;transform:translate(-50%,-50%);border-radius:50%}
i.r{width:7px;height:7px;background:var(--s-line-strong)}
i.o{width:11px;height:11px;background:var(--s-signal);z-index:2}
i.b{width:9px;height:9px;border:1.5px solid var(--s-muted);box-sizing:border-box;background:transparent}
i.bar{height:2px;border-radius:0;transform:translateY(-50%);background:var(--s-line-strong)}
.best{position:absolute;top:50%;transform:translate(8px,-50%);font-size:11px;color:var(--s-muted);white-space:nowrap}
.v{position:absolute;top:50%;transform:translate(-50%,-150%);font-size:11px}.v.right{transform:translate(-50%,40%)}
.axis{position:relative;height:18px;margin-left:182px;margin-right:202px}
.ticks{position:absolute;left:182px;right:202px;top:0;bottom:0;pointer-events:none}
.tick{position:absolute;top:0;bottom:0;width:0;border-left:1px dashed var(--s-line)}
.tick.one{border-left:1px solid var(--s-muted)}
.tl{position:absolute;bottom:0;transform:translateX(-50%);font-size:11px;color:var(--s-muted)}
.op{font-size:11px;font-weight:300;text-transform:uppercase;letter-spacing:.08em;color:var(--s-muted);margin:10px 0 2px}
.dot{display:inline-block;border-radius:50%}
table{border-collapse:collapse;width:100%;font-size:12px}
th{font-weight:300;font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--s-muted);text-align:left;padding:4px 6px;border-bottom:1px solid var(--s-line-strong)}
td{padding:4px 6px;border-bottom:1px solid var(--s-line)} td.n,th.n{text-align:right;font-variant-numeric:tabular-nums}
details summary{cursor:pointer;color:var(--s-accent);font-size:12px;margin-top:16px}
.callout{display:flex;flex-wrap:wrap;gap:8px 32px;margin:0 0 8px}.callout .k{font-size:20px;line-height:26px;font-weight:600}.callout .d{font-size:12px;color:var(--s-muted)}
@media (max-width:640px){.row{grid-template-columns:96px minmax(0,1fr) 64px;gap:0 6px}.ticks{left:102px;right:70px}.axis{margin-left:102px;margin-right:70px}.lab .t,.side .muted{display:none}.lab{white-space:normal;line-height:15px}.side{font-size:11px}}
"""

body = f"""<div class="wrap">
<h1>{esc(title)}</h1>
<p class="sub">pk910/ssz-benchmark, Deneb blocks and states, one CPU core, 10 samples per case, on the hub orb (Intel Ice Lake, a1.xxlarge). rattle-ssz {esc(commit)} built with --define=processor=avx512, with every proof passing. The Go libraries ran in the same session; the Rust libraries (libssz, grandine, lighthouse, ssz-rs) ran on this orb earlier today with their best flags.</p>
<div class="callout">
 <div><div class="k num">{wins} of 12</div><div class="d">cases where we are fastest</div></div>
 <div><div class="k num">{f'{min(margin) * 100:.0f}–{max(margin) * 100:.0f}%' if min(margin) > 0 else f'up to {max(margin) * 100:.0f}%'}</div><div class="d">faster than the best rival, by case</div></div>
 <div><div class="k num">{improved} of 12</div><div class="d">cases faster than this morning\u2019s code</div></div>
</div>

<div class="label">Every library\u2019s time as a multiple of ours, with the fastest rival named</div>
<div class="legend"><span><i class="dot" style="width:11px;height:11px;background:var(--s-signal)"></i>rattle-ssz, at 1×</span><span><i class="dot" style="width:7px;height:7px;background:var(--s-line-strong)"></i>another library; right of 1× is slower than us</span></div>
<div class="chart"><div class="ticks">{grid.replace('class="tl"', 'class="tl" hidden')}</div>{groups}</div>
<div class="axis">{''.join(f'<span class="tl" style="left:{pos(t):.2f}%">{t:g}×</span>' for t in ticks)}</div>

<div class="label">Today\u2019s climb: the best rival\u2019s time as a multiple of ours, this morning and now</div>
<div class="legend"><span><i class="dot" style="width:9px;height:9px;border:1.5px solid var(--s-muted)"></i>this morning (cdf29cb)</span><span><i class="dot" style="width:11px;height:11px;background:var(--s-signal)"></i>now ({esc(commit)})</span><span class="muted">right of 1× means faster than every rival</span></div>
<div class="chart"><div class="ticks">{bgrid.replace('class="tl"', 'class="tl" hidden')}</div>{''.join(dumb(d) for d in order)}</div>
<div class="axis">{''.join(f'<span class="tl" style="left:{bpos(t):.2f}%">{t:g}×</span>' for t in bt)}</div>

<details><summary>All numbers</summary><table><thead><tr><th>Case</th><th class="n">Ours</th><th class="n">Best rival</th><th>Rival</th><th class="n">Ratio</th><th class="n">Rank</th></tr></thead><tbody>{table}</tbody></table></details>
<p class="sub" style="margin-top:16px">Both columns of the second chart divide by the same rival times, so the change is our code alone. Timings on a shared cloud machine move by a few percent between runs; the hub\u2019s paired runs put the noise at about ±3%.</p>
</div>"""
html_out = page(css, body)
open(out, 'w').write(html_out)
print(title, f'{len(html_out) // 1024} KB')
