"""The live-network page: two Lighthouse nodes on one chain, one with our library. Data: branch live-node, docs/evidence/live-node."""
import csv, os
from collections import defaultdict
from build import DATA, esc, med, css_vars, hbars, panels

D = os.path.join(DATA, 'live')
OURS, REST = 'var(--signal)', 'var(--fg-muted)'
NAME = {'hoodi': 'Hoodi', 'mainnet': 'Mainnet'}

def rows(f): return list(csv.DictReader(open(os.path.join(D, f + '.csv')))) if os.path.exists(os.path.join(D, f + '.csv')) else []
def isours(n): return n not in ('plain', 'unmodified', 'lighthouse')
def num(x):
    try: return float(x)
    except (TypeError, ValueError): return None

def pairs(net, col, phases=None):
    """[(slot, plain, ours)] of the slots that both nodes timed. A slot seen in two phases keeps each phase's pair."""
    d = defaultdict(dict)
    for r in rows('blocks'):
        if r['network'] == net and (r['phase'] in phases if phases else not r['phase'].startswith(('shadow', 'r'))):
            v = num(r[col])
            if v is not None: d[(r['phase'], int(r['slot']))][isours(r['node'])] = v
    return [(k[1], v[False], v[True]) for k, v in sorted(d.items(), key=lambda x: x[0][1]) if len(v) == 2]

def p95(xs): return sorted(xs)[int(0.95 * (len(xs) - 1))]

def svg(W, H, g, label): return f'<svg viewBox="0 0 {W} {H}" width="100%" role="img" aria-label="{esc(label)}">{css_vars(g)}</svg>'
def yaxis(L, W, Y, top, step, unit):
    g = ''
    for i in range(int(top / step) + 1):
        y = Y(i * step)
        g += f'<line x1="{L}" x2="{W}" y1="{y:.1f}" y2="{y:.1f}" stroke="var(--line)"/><text x="{L - 8}" y="{y + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{i * step:g}{unit}</text>'
    return g

def scatter(ps, top, step, label):
    """Every block as two dots: how long each node took."""
    W, H, L, B, T = 960, 330, 58, 34, 10
    Y = lambda v: T + (H - T - B) * (1 - min(v, top) / top); X = lambda i: L + 8 + (W - L - 16) * i / max(1, len(ps) - 1)
    g = yaxis(L, W, Y, top, step, ' ms')
    for k, col in ((1, REST), (2, OURS)):
        g += ''.join(f'<circle cx="{X(i):.1f}" cy="{Y(p[k]):.1f}" r="2.3" fill="{col}" opacity="{0.45 if k == 1 else 0.6}"/>' for i, p in enumerate(ps))
    for k, col in ((1, REST), (2, OURS)):
        m = med([p[k] for p in ps]); g += f'<line x1="{L}" x2="{W}" y1="{Y(m):.1f}" y2="{Y(m):.1f}" stroke="{col}" stroke-width="2"/>'
    g += f'<text x="{L + 8}" y="{H - 10}" font-size="13" fill="var(--fg-muted)">slot {ps[0][0]:,}</text><text x="{W - 8}" y="{H - 10}" text-anchor="end" font-size="13" fill="var(--fg-muted)">slot {ps[-1][0]:,}</text>'
    return svg(W, H, g, label)

def saved(ps, label):
    """Each block's difference, sorted: milliseconds saved above the line, lost below."""
    ds = sorted((a - b for _, a, b in ps), reverse=True); W, H, L, T, B = 960, 250, 58, 10, 24
    hi, lo = p95(ds) * 1.35, min(0, -p95([-d for d in ds])) * 1.35 - 12
    Y = lambda v: T + (H - T - B) * (hi - max(lo, min(hi, v))) / (hi - lo); w = (W - L) / len(ds); step = next(s for s in (5, 10, 20, 25, 50, 100, 200, 500) if hi / s <= 5); g = ''
    for i in range(int(lo // step) + 1, int(hi // step) + 1):
        g += f'<line x1="{L}" x2="{W}" y1="{Y(i * step):.1f}" y2="{Y(i * step):.1f}" stroke="var(--line)"/><text x="{L - 8}" y="{Y(i * step) + 4:.1f}" text-anchor="end" font-size="13" fill="var(--fg-muted)">{i * step} ms</text>'
    g += ''.join(f'<rect x="{L + i * w:.2f}" y="{min(Y(d), Y(0)):.1f}" width="{max(w * 0.86, 0.6):.2f}" height="{max(abs(Y(d) - Y(0)), 0.5):.1f}" fill="{"var(--accent)" if d > 0 else "var(--highlight)"}"/>' for i, d in enumerate(ds))
    g += f'<line x1="{L}" x2="{W}" y1="{Y(0):.1f}" y2="{Y(0):.1f}" stroke="var(--fg)"/>'
    return svg(W, H, g, label)

def spread(series, top, step, label):
    """Histogram of two sets of times, back to back."""
    W, H, L, B, T = 460, 220, 6, 26, 8; bins = 46; mx = 0; hs = []
    for vs, col in series:
        h = [0] * bins
        for v in vs: h[min(bins - 1, int(v / top * bins))] += 1
        hs.append((h, col, med(vs))); mx = max(mx, max(h))
    X = lambda v: L + (W - 2 * L) * v / top; g = ''
    for i in range(int(top / step) + 1): g += f'<text x="{X(i * step):.1f}" y="{H - 8}" text-anchor="{"start" if i == 0 else "middle" if i * step < top else "end"}" font-size="13" fill="var(--fg-muted)">{i * step:g}</text>'
    for h, col, m in hs:
        pts = f'{X(0):.1f},{H - B} ' + ' '.join(f'{X((i + 0.5) * top / bins):.1f},{H - B - (H - B - T) * c / mx:.1f}' for i, c in enumerate(h)) + f' {X(top):.1f},{H - B}'
        g += f'<polygon points="{pts}" fill="{col}" opacity="0.38"/><line x1="{X(m):.1f}" x2="{X(m):.1f}" y1="{T}" y2="{H - B}" stroke="{col}" stroke-width="2"/>'
    return svg(W, H, g + f'<line x1="{L}" x2="{W - L}" y1="{H - B}" y2="{H - B}" stroke="var(--line-strong)"/>', label)

def dumbbell(items, unit):
    """[(label, plain, ours)] as two dots on one line."""
    mx = max(max(a, b) for _, a, b in items) * 1.05
    return '<div class="fo db">' + ''.join(
        f'<div class="l">{esc(l)}</div><div class="x"><span class="tie" style="left:{100 * min(a, b) / mx:.1f}%;width:{100 * abs(a - b) / mx:.1f}%;top:11px;bottom:11px"></span>'
        f'<b style="left:{100 * a / mx:.1f}%;background:{REST}"></b><b style="left:{100 * b / mx:.1f}%;background:{OURS}"></b></div><div class="m">{b:,.{0 if mx > 50 else 1}f}{unit}</div>' for l, a, b in items) + '</div>'

LEG = f'<div class="legend"><span><b style="background:{REST}"></b>Lighthouse</span><span><b style="background:{OURS}"></b>Lighthouse with rattle-ssz</span></div>'

def epochs(net):
    ep = defaultdict(dict)
    for r in rows('epochs'):
        if r['network'] == net and not r['phase'].startswith(('shadow', 'r')): ep[(r['phase'], r['epoch'])][isours(r['node'])] = num(r['epoch_ms'])
    return [(k, v[False], v[True]) for k, v in sorted(ep.items(), key=lambda x: x[0][1]) if len(v) == 2]

def summary(net):
    """metric -> (plain, ours, n), the median of each phase averaged over the phases, so that both CPU halves count alike."""
    d = defaultdict(list)
    for r in rows('summary'):
        if r['network'] == net and not r['phase'].startswith(('shadow', 'r')):
            a, b = num(r['plain_median_ms']), num(r['ours_median_ms'])
            if a and b: d[r['metric']].append((a, b, int(float(r['ours_count'] or 0))))
    out = {k: (sum(x[0] for x in v) / len(v), sum(x[1] for x in v) / len(v), sum(x[2] for x in v)) for k, v in d.items()}
    for key, col in (('Block import, whole', 'import_ms'), ('state transition of the block', 'transition_ms'), ('state root', 'state_root_ms')):  # the charts' own medians, where every block is known
        ps = pairs(net, col); full = next((k for k in out if k.lower().startswith(key.lower()[:22])), None)
        if ps and full: out[full] = (med([a for _, a, _ in ps]), med([b for _, _, b in ps]), len(ps))
    ep = epochs(net)
    if ep and 'Epoch processing' in out: out['Epoch processing'] = (med([a for _, a, _ in ep]), med([b for _, _, b in ep]), len(ep))
    return out

def headline():
    """Numbers for the overview: blocks compared, and the median import on each network."""
    out = []
    for net in ('mainnet', 'hoodi'):
        ps = pairs(net, 'import_ms')
        if len(ps) > 50: out.append((NAME[net], len(ps), med([a for _, a, _ in ps]), med([b for _, _, b in ps])))
    return out

def teaser():
    net = next(n for n in ('mainnet', 'hoodi') if len(pairs(n, 'import_ms')) > 50); ps = pairs(net, 'import_ms')
    top = next(t for t in (200, 300, 400, 500, 600, 800, 1000, 1500, 2000) if t >= p95([max(x, y) for _, x, y in ps]) * 1.1)
    return LEG + scatter(ps, top, top / 4, f'Import time of every block on {NAME[net]}') + f'<div class="cap">Import time of {len(ps):,} blocks on {NAME[net]}. The lines are the medians. Slower blocks sit on the upper edge.</div>'

def network(net):
    imp, tr, ro = (pairs(net, c) for c in ('import_ms', 'transition_ms', 'state_root_ms'))
    if len(imp) < 50: return ''
    a, b = med([x for _, x, _ in imp]), med([x for _, _, x in imp]); win = sum(x > y for _, x, y in imp) / len(imp)
    top = next(t for t in (200, 300, 400, 500, 600, 800, 1000, 1500, 2000) if t >= p95([max(x, y) for _, x, y in imp]) * 1.1)
    ep = epochs(net)
    small = ''
    for title, ps in (('Applying the block', tr), ('State root', ro)):
        t = next(t for t in (30, 40, 60, 80, 100, 120, 160, 200, 300, 400, 600) if t >= p95([max(x, y) for _, x, y in ps]) * 1.15)
        small += f'<div class="panel"><div class="pt">{title}</div><div class="ps">{med([x for _, x, _ in ps]):.0f} ms to {med([y for _, _, y in ps]):.0f} ms, median</div>{spread([([x for _, x, _ in ps], REST), ([y for _, _, y in ps], OURS)], t, t / 4, title)}</div>'
    eps = ''
    if ep:
        ea, eb = med([x for _, x, _ in ep]), med([y for _, _, y in ep])
        eps = f'<h3>Epoch by epoch</h3><p>Every 32 slots the client goes through all validators. {'The chart shows the last 16.' if len(ep) > 16 else ''} That takes {eb / 1000:.2f} s with ours and {ea / 1000:.2f} s without, over {len(ep)} epochs.</p><div class="fig">{LEG}{dumbbell([(f"Epoch {int(k[1]):,}", x / 1000, y / 1000) for k, x, y in ep][-16:], " s")}</div>'
    return f"""<h2 id="{net}">{NAME[net]}: {b:.0f} ms to import a block, {a:.0f} ms without us</h2>
<p>{len(imp):,} blocks, each timed on both nodes. Ours was faster on {100 * win:.0f}% of them.</p>
<div class="fig">{LEG}{scatter(imp, top, top / 4, f'Import time of every block on {NAME[net]}')}<div class="cap">Import time of every block as it arrived. The lines are the medians. Dots above {top} ms sit on the edge.</div></div>
<h3>What each block saved</h3><div class="fig">{saved(imp, f'Time saved on each block on {NAME[net]}')}<div class="cap">One bar per block, sorted. Above the line our node was faster. The tallest bars are cut.</div></div>
<h3>Where the time goes</h3><div class="fig">{LEG}<div class="sm" style="grid-template-columns:repeat(auto-fill,minmax(min(400px,100%),1fr))">{small}</div><div class="cap">How the times spread, in milliseconds.</div></div>
{eps}"""

SHOW = [('state root', 'State root'), ('state transition of the block', 'Applying the block'), ('Database: state to diff buffer (encode)', 'Encoding the state for the database'), ('Epoch processing', 'Epoch processing'),
        ('Block import, whole', 'Whole block import'), ('Database: diff computed', 'Diffing states for the database'), ('Database: fork choice encoded', 'Encoding fork choice'), ('Attestation, gossip check', 'Checking an attestation'),
        ('Data column, gossip check', 'Checking a data column'), ('database write', 'Writing a block to the database'), ('block root', 'Block root')]

def ledger():
    """Our time over plain Lighthouse's, one column per network."""
    s = {n: summary(n) for n in ('mainnet', 'hoodi')}; nets = [n for n in s if s[n]]
    out = ''
    for key, name in SHOW:
        cells = ''
        for n in nets:
            m = next((v for k, v in s[n].items() if k.lower().startswith(key.lower()[:22])), None)
            if not m: cells += '<td class="na">·</td><td class="n"></td>'; continue
            r = m[1] / m[0]; c, a = ('var(--accent)', min(90, 150 * (1 - r) + 8)) if r < 0.97 else ('var(--highlight)', min(80, 110 * (r - 1) + 10)) if r > 1.03 else ('var(--line)', 60)
            ms = lambda v: f'{v / 1000:.2f} s' if v >= 1000 else f'{v:.0f} ms' if v >= 20 else f'{v:.1f} ms' if v >= 2 else f'{v:.2f} ms'
            cells += f'<td style="background:color-mix(in srgb,{c} {a:.0f}%,var(--bg));color:{"var(--on-accent)" if a > 58 and c != "var(--line)" else "var(--fg)"}">{r:.2f}</td><td class="n">{ms(m[0])} → {ms(m[1])}</td>'
        out += f'<tr><th>{esc(name)}</th>{cells}</tr>'
    return '<div class="scroll"><table class="hm wide"><tr><th></th>' + ''.join(f'<th colspan="2">{NAME[n]}</th>' for n in nets) + f'</tr>{out}</table></div>'

def newer():
    """The later phase with the library we publish, one placement only."""
    ps = {c: pairs('hoodi', c, ('r1',)) for c in ('import_ms', 'transition_ms', 'state_root_ms')}
    if not ps['state_root_ms']: return ''
    m = lambda c: (med([a for _, a, _ in ps[c]]), med([b for _, _, b in ps[c]]))
    ms = lambda v: f'{v:.0f} ms' if v >= 20 else f'{v:.1f} ms'
    r = m('state_root_ms')
    items = [(name, '', hbars([('Lighthouse', m(c)[0]), ('with ours', m(c)[1])], us=('with ours',), fmt=ms)) for c, name in (('state_root_ms', 'State root'), ('transition_ms', 'Applying the block'), ('import_ms', 'Whole import'))]
    return f"""<h2 id="newer">A newer build roots the state in {r[1]:.1f} ms, against {r[0]:.0f}</h2>
<p>The runs above use our library from 22 December. A later build picks its hashing instructions at run time. We ran it on Hoodi for 45 minutes, over {len(ps['state_root_ms'])} blocks. Again no root differed.</p>
<div class="fig">{panels(items, 280)}<div class="cap">Medians. The nodes didn’t swap cores in this run, so read it as a first look.</div></div>
<h2 id="shadow">On a million live calls, the two libraries gave the same answer</h2>
<p>In another run one node asked both libraries for each decode, encode and root it needed, and compared them. That made 1,043,318 calls, 830 of them roots of whole states, with no difference.</p>"""

def page():
    hs = headline(); total = sum(h[1] for h in hs)
    net, _, a, b = hs[0]
    return f"""<h1>On a live chain, Lighthouse imports a block in {100 * (1 - b / a):.0f}% less time with rattle-ssz</h1>
<p class="lede">Two Lighthouse nodes followed the same chain on the same machine, two CPU cores each. Hoodi is a public testnet. One node is unmodified. In the other, blocks and the beacon state’s lists ran on our library. They agreed on every block and state root, over 2,712 slots.</p>
{''.join(network(n) for n in ('mainnet', 'hoodi'))}
{newer()}
<h2 id="ledger">Every timing, the slow ones too</h2>
<p>Our time over plain Lighthouse’s, so below 1 we are faster. Green is faster, brown is slower.</p>
<div class="fig">{ledger()}<div class="cap">Medians. Where not every block or epoch was timed, a row averages the medians of the two halves, so it can differ a little from the report. The nodes swap CPU cores halfway, and network identities too, so neither gets the better pair. The data column row follows the identity, not the library: each node was slower at it in one half.</div></div>
<h2>How we ran it</h2>
<p>Lighthouse v8.4.0-rc.2, checkpoint synced, without history and without validators. A stand-in execution client answers “syncing”, so both nodes follow the chain optimistically. Our library is built by ordinary rustc here, without the proved machine code. The stand-in runs no transactions, so a full node adds that time on both sides. A few types still use Lighthouse’s own code, such as data columns and sync messages. <a href="https://github.com/parithosh/rattle-ssz/blob/main/docs/live-node.md">The report</a> has the rest. The patch, the scripts and every sample are on the <a href="https://github.com/parithosh/rattle-ssz/tree/live-node">live-node</a> branch.</p>"""
