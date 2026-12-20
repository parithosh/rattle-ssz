#!/usr/bin/env python3
"""Build the proof ledger visual from the logs: proofs.py TAMPER_DIR EVAL_LOG_DIR TREE OUT.html"""
import glob, json, re, sys
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from common import page, esc

tamper, evallogs, tree, out = sys.argv[1:5]
spec = open(f'{tamper}/S0.log').read()
libs = {m[0]: (int(m[1]), int(m[2]), int(m[3])) for m in re.findall(
    r'library `(\w+)`: (\d+) module\(s\), (\d+) declaration\(s\) admitted, (\d+) not', spec)}
total = re.search(r'(\d+) libraries checked together: (\d+) module\(s\), (\d+) declaration\(s\) admitted, (\d+) not', spec)
nlibs, nmods, ndecl, nnot = map(int, total.groups())
axioms = sorted(set(re.findall(r'axiom: (\S+)', spec)))
results = [json.loads(l) for l in open(f'{tamper}/results.jsonl')]
for r in results:  # quote the checker's own diagnostics: the summary, then its first error lines
    if r['layer'] == 'spec':
        txt = open(f"{tamper}/{r['id']}.log").read()
        summ = (re.findall(r'\d+ libraries checked together: .*', txt) or [''])[-1]
        diag = [re.sub(r'^.*?/tmp\.[A-Za-z0-9]+/', '', l) for l in txt.splitlines() if re.search(r': [A-Z][A-Za-z]+: ', l)][:5]
        r['excerpt'] = '\n'.join([summ] + diag)
    elif r['layer'] == 'contract' and r['verdict'] == 'rejected':
        txt = open(f"{tamper}/{r['id']}.log").read()
        errs = [l.strip()[:240] for l in txt.splitlines() if l.startswith('error:')][:3]
        r['excerpt'] = '\n'.join(['Rattle: checking the theorem of //:ssz failed'] + errs)
forks = re.search(r'validated (\d+) fork fixtures', open(f'{evallogs}/forks.txt').read()).group(1)
tests = re.findall(r'(\d+) passed; (\d+) failed', open(f'{evallogs}/host.txt').read())[-1]
guard_clean = open(f'{evallogs}/guard.txt').read().strip() == ''
vectors = open(f'{tree}/src/vectors.rs').read()
nvec, nrej = len(re.findall(r'^#\[test\] fn vector_', vectors, re.M)), vectors.count('decode(input).is_err')

fns = contracted = total_fns = asm = 0
for f in glob.glob(f'{tree}/src/*.rt') + glob.glob(f'{tree}/src/packed/*.rt'):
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
                total_fns += '#[total]' in lines[k]; k -= 1

breaks = [r for r in results if not r['id'].endswith('0')]
caught = sum(1 for r in breaks if r['verdict'] == 'rejected')
controls = [r for r in results if r['id'].endswith('0')]
controls_ok = all(r['verdict'] == 'passed' for r in controls)
f = lambda n: f'{n:,}'

title = (f'All {f(ndecl)} declarations check with {nnot} rejected, and the checkers caught '
         f'{caught} of the {len(breaks)} breaks we planted')

eth, model, ref = libs['ml'], libs['Rattle'], libs['Refine']
base_decl = sum(v[1] for k, v in libs.items() if k not in ('ml', 'Rattle', 'Refine'))
segs = [('EthLib, translated', eth[1], 'var(--s-line-strong)'), ('Rattle\u2019s base libraries', base_decl, 'var(--s-line)'),
        ('Our SSZ model', model[1], 'var(--s-highlight)'), ('Refinement to EthLib', ref[1], 'var(--s-accent)')]

layer_css = """
.stackbar{display:flex;height:10px;border-radius:2px;overflow:hidden;margin:6px 0 8px}
.stackbar i{display:block;height:100%}
.legend{display:flex;flex-wrap:wrap;gap:4px 16px;font-size:12px}
.legend span{display:inline-flex;align-items:center;gap:6px}.legend i{width:10px;height:10px;border-radius:2px;display:inline-block}
.wrap{max-width:980px}.layers{display:grid;gap:0}
.layer{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:4px 16px;padding:10px 12px;border:1px solid var(--s-line-strong);border-radius:4px}
.layer .name{font-weight:600}.layer .count{text-align:right;color:var(--s-highlight)}
.layer .what{grid-column:1/-1;color:var(--s-muted);font-size:12px;text-wrap:pretty}
.link{display:grid;grid-template-columns:28px minmax(0,1fr);align-items:center;gap:8px;padding:2px 0 2px 16px;min-height:44px}
.link svg{color:var(--s-accent)} .link .t{font-size:12px;text-wrap:pretty}.link b{font-weight:600;color:var(--s-accent)}
.facts{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:16px}
.fact .v{font-size:20px;line-height:26px;font-weight:600}.fact .d{font-size:12px;color:var(--s-muted);text-wrap:pretty}
.dot{display:inline-block;width:7px;height:7px;border-radius:50%;margin-right:6px;vertical-align:1px}
table{border-collapse:collapse;width:100%;max-width:980px}
th{font-weight:300;font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--s-muted);text-align:left;padding:6px 8px;border-bottom:1px solid var(--s-line-strong)}
td{padding:8px;border-bottom:1px solid var(--s-line);vertical-align:top}
td.v{white-space:nowrap}
details summary{cursor:pointer;color:var(--s-accent);font-size:12px;list-style:none}
details summary::-webkit-details-marker{display:none}
details summary:focus-visible{outline:2px solid var(--s-accent);outline-offset:2px}
pre{white-space:pre-wrap;word-break:break-word;margin:6px 0 0;padding:8px 10px;background:var(--s-sunken);border-radius:4px;max-height:220px;overflow:auto}
.del{color:var(--s-signal)}.add{color:var(--s-success)}
.quote{border-left:1px solid var(--s-line-strong);padding:2px 0 2px 12px;max-width:70ch;text-wrap:pretty}
@media (max-width:640px){.hide-sm{display:none}td{padding:8px 4px}}
"""

arrow = '<svg width="28" height="40" viewBox="0 0 28 40" aria-hidden="true"><line x1="14" y1="38" x2="14" y2="6" stroke="currentColor" stroke-width="1.2"/><path d="M8 12 L14 4 L20 12" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>'

layers = f"""
<div class="layers">
 <div class="layer"><div class="name">EthLib: Ethereum\u2019s SSZ specification in Lean</div><div class="count num">{f(eth[1])} declarations</div>
  <div class="what">ethereum/EthLib at 91199f4, its SSZ proofs built with Lean 4.36 and translated into AnTT. Checked here again, all {f(eth[0])} modules, so nothing is taken on trust from Lean.</div></div>
 <div class="link">{arrow}<div class="t"><b>{f(ref[1])} refinement declarations</b> prove our model agrees with EthLib: encoding, decoding and its refusals, hash tree roots, Merkle proofs, generalized indices, defaults and JSON. The headline theorem is EthLib\u2019s root binding, carried over.</div></div>
 <div class="layer"><div class="name">rattle-ssz\u2019s mathematical model</div><div class="count num">{f(model[1])} declarations</div>
  <div class="what">What SSZ means, written as math: write_value, read_value, build_tree, root, and the lemmas about them, such as round_trip and rejects.</div></div>
 <div class="link">{arrow}<div class="t"><b>{contracted} of {fns} functions</b> carry a contract stated in that model, and Rattle proves each one, along with memory safety for all of them. {total_fns} are proved total: they always return and never panic.</div></div>
 <div class="layer"><div class="name">The Rust code that runs</div><div class="count num">{fns} functions</div>
  <div class="what">Including {asm} AVX-512 assembly kernels for SHA-256, whose machine code is proved against the same contract as their portable bodies.</div></div>
</div>"""

def row(r):
    ok_control = r['id'].endswith('0')
    tone = 'var(--s-success)' if (r['verdict'] == 'rejected') != ok_control else 'var(--s-signal)'
    verdict = ('Passes' if r['verdict'] == 'passed' else 'Rejected') if ok_control else ('Caught' if r['verdict'] == 'rejected' else 'Missed')
    checker = {'spec': 'AnTT proof checker', 'contract': 'Rattle build: contracts and proofs', 'guard': 'Statement guard'}[r['layer']]
    said = '\n'.join(l for l in r['excerpt'].splitlines() if l.strip())[:900]
    d = ''.join(f'<span class="{"del" if l.startswith("-") else "add" if l.startswith("+") else "muted"}">{esc(l[:220])}</span>\n'
                for l in r['diff'].splitlines()) if r['diff'] else ''
    det = f'<details><summary>The change and the checker\u2019s words</summary>{"<pre class=mono>" + d + "</pre>" if d else ""}<pre class="mono">{esc(said)}</pre></details>'
    return (f'<tr><td>{esc(r["what"])}<div class="muted mono">{esc(r["file"] or "")}</div>{det}</td>'
            f'<td class="hide-sm muted">{checker}</td><td class="v"><span class="dot" style="background:{tone}"></span>{verdict}</td></tr>')

layer_order = {'spec': 0, 'contract': 1, 'guard': 2}
rows = ''.join(row(r) for r in sorted(results, key=lambda r: (layer_order[r['layer']], r['id'])))

body = f"""<div class="wrap">
<h1>{esc(title)}</h1>
<p class="sub">Published code 49e2648 on parithosh/rattle-ssz, checked on the hub orb on 20 December 2026. A proof here is checked by machine, not reviewed by a person. The planted breaks show the checkers reject a wrong proof, a wrong program and a weakened promise.</p>

<div class="label">What is proved, layer by layer</div>
{layers}

<div class="label">Every declaration the checker reads, by library</div>
<div class="stackbar" role="img" aria-label="{ndecl} declarations by library">{''.join(f'<i style="flex:{n};background:{c}" title="{esc(name)}: {n:,}"></i>' for name, n, c in segs)}</div>
<div class="legend">{''.join(f'<span><i style="background:{c}"></i>{esc(name)} <span class="num muted">{n:,}</span></span>' for name, n, c in segs)}</div>

<div class="label">The checks, on this exact code</div>
<div class="facts">
 <div class="fact"><div class="v num">{nnot} of {f(ndecl)}</div><div class="d">declarations rejected, across {nmods} modules in {nlibs} libraries</div></div>
 <div class="fact"><div class="v num">{len(axioms)} axioms</div><div class="d">and no others: choice ({esc(axioms[0])}), excluded middle ({esc(axioms[1])}) and Hilbert\u2019s epsilon ({esc(axioms[2])}), the standard base of classical math</div></div>
 <div class="fact"><div class="v num">{tests[0]} tests, {tests[1]} failing</div><div class="d">{nvec} of them are the official ssz-specs v0.2.0 vectors, {nrej} of which must be rejected</div></div>
 <div class="fact"><div class="v num">{forks} fixtures</div><div class="d">consensus-specs ssz_static blocks and states for Electra, Fulu and Gloas, matched byte for byte with their roots</div></div>
</div>

<div class="label">We broke it on purpose, one change at a time</div>
<p class="sub" style="margin-bottom:8px">Each row copies the published tree, makes one change and reruns the checker. The controls rerun the unchanged tree. {caught} of {len(breaks)} breaks were caught{', and both controls pass' if controls_ok else ''}.</p>
<table><thead><tr><th>What we broke</th><th class="hide-sm">Checker</th><th>Result</th></tr></thead><tbody>{rows}</tbody></table>

<div class="label">The headline theorem, in plain words</div>
<div class="quote">If two values that our encoder accepts for the same schema have the same hash tree root, they are the same value, or someone has found two different 64-byte messages with the same SHA-256 digest. <span class="muted">Proved twice: once from EthLib\u2019s own binding theorem and once from our model, in <span class="mono">refine/Statement.antt</span>. It covers Deneb, Electra, Fulu and Gloas beacon states.</span></div>
<p class="sub" style="margin-top:16px">Sources: AnTT check of specs/, refine/ and the translated EthLib (tools/check-spec.sh); bazel test --define=processor=avx512 //:ssz_test //bench:deneb; two full hub evaluations of this tree for the tests, fixtures and guard. What a proof cannot cover: Rattle, its x86 and Linux models and the Lean-to-AnTT translator are trusted, as Rattle\u2019s threat model states.</p></div>
"""
open(out, 'w').write(page(layer_css, body))
print(title, f'{len(page(layer_css, body)) // 1024} KB')
