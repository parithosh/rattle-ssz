"""Turn the raw results in this directory into go.csv and the median tables in RESULTS.md.

Usage: python3 docs/bench-final/summarize.py   (from the repository root, or anywhere)
Inputs: go-raw/*_results.txt (pk910/ssz-benchmark output), rust.csv, rattle.csv, roundtrip.csv,
rattle-typed.csv, heldout.csv, rattle-forks.csv, rattle-history.csv, forks-validate.log,
second-machine/heldout.raw (paired ab.py rounds).
"""

import csv
import re
import statistics
from collections import defaultdict
from pathlib import Path

here = Path(__file__).resolve().parent
CASES = {'BlockMainnet': 'block-mainnet', 'BlockMinimal': 'block-minimal',
         'StateMainnet': 'state-mainnet', 'StateMinimal': 'state-minimal'}
ORDER = ['block-mainnet', 'block-minimal', 'state-mainnet', 'state-minimal']
OPS = ['HashTreeRoot', 'Marshal', 'Unmarshal']


def go_csv():
    rows = []
    for path in sorted((here / 'go-raw').glob('*_results.txt')):
        lib = path.name[:-len('_results.txt')]
        for line in path.read_text().splitlines():
            m = re.match(r'Benchmark(\w+?)_(\w+?)(?:-\d+)?\s+\d+\s+([\d.]+) ns/op', line)
            if m and m.group(1) in CASES:
                rows.append((lib, 'go1.25.0', CASES[m.group(1)], m.group(2), m.group(3)))
    with open(here / 'go.csv', 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['library', 'variant', 'case', 'op', 'sample_ns'])
        w.writerows(rows)


def load(name):
    samples = defaultdict(list)
    path = here / name
    if path.exists():
        for r in csv.DictReader(open(path)):
            samples[(r['library'], r['variant'], r['case'], r['op'])].append(float(r['sample_ns']))
    return samples


def med(xs):
    return statistics.median(xs)


def fmt(ns):
    if ns >= 1e6:
        return f'{ns / 1e6:.2f} ms'
    if ns >= 1e3:
        return f'{ns / 1e3:.1f} µs'
    return f'{ns:.0f} ns'


def spread(xs):
    """Relative spread (max - min) / median, as a noise indicator."""
    return (max(xs) - min(xs)) / med(xs)


def main():
    go_csv()
    go, rust, ours = load('go.csv'), load('rust.csv'), load('rattle.csv')
    out = []

    # Rust: the faster RUSTFLAGS variant per library, case and op.
    out.append('## Rust flag variant chosen per library, case and op\n')
    out.append('native = `-C target-cpu=native`; noavx = `-C target-cpu=native -C target-feature=-avx`. '
               'Medians of 10; the faster one counts.\n')
    out.append('| library | case | op | native | noavx | kept |')
    out.append('|---|---|---|---|---|---|')
    best_rust = {}
    for lib in ['lighthouse', 'ssz-rs', 'grandine', 'libssz']:
        for case in ORDER:
            for op in OPS:
                n, a = rust.get((lib, 'native', case, op)), rust.get((lib, 'noavx', case, op))
                if not n and not a:
                    continue
                cands = [(med(x), v, x) for v, x in (('native', n), ('noavx', a)) if x]
                m, v, x = min(cands)
                best_rust[(lib, case, op)] = (m, v, x)
                out.append(f'| {lib} | {case} | {op} | {fmt(med(n)) if n else "-"} | {fmt(med(a)) if a else "-"} | {v} |')

    # Every rival's median per case and op.
    rivals = defaultdict(list)
    for (lib, v, case, op), xs in go.items():
        rivals[(case, op)].append((med(xs), lib, v, xs))
    for (lib, case, op), (m, v, xs) in best_rust.items():
        rivals[(case, op)].append((m, lib, v, xs))

    out.append('\n## rattle-ssz main vs the best rival\n')
    out.append('Medians of 10 samples, one core. Ratio = ours / best rival (below 1 is faster).\n')
    out.append('| case | op | rattle avx512 | rattle portable | best rival | rival median | avx512 ratio | portable ratio | runner-up |')
    out.append('|---|---|---|---|---|---|---|---|---|')
    for case in ORDER:
        for op in OPS:
            r = sorted(rivals[(case, op)], key=lambda t: t[0])
            a = ours.get(('rattle-ssz', 'avx512', case, op))
            p = ours.get(('rattle-ssz', 'portable', case, op))
            if not r or not a or not p:
                continue
            best, second = r[0], r[1] if len(r) > 1 else None
            out.append(f'| {case} | {op} | {fmt(med(a))} | {fmt(med(p))} | {best[1]} ({best[2]}) | {fmt(best[0])} | '
                       f'{med(a) / best[0]:.3f} | {med(p) / best[0]:.3f} | '
                       f'{(second[1] + " " + fmt(second[0])) if second else "-"} |')

    out.append('\n## All libraries, medians\n')
    out.append('| library | variant | ' + ' | '.join(f'{c} {o}' for c in ORDER for o in OPS) + ' |')
    out.append('|---|---|' + '---|' * 12)
    table = defaultdict(dict)
    for (lib, v, case, op), xs in list(go.items()) + list(rust.items()) + list(ours.items()):
        table[(lib, v)][(case, op)] = med(xs)
    for (lib, v), cells in sorted(table.items()):
        out.append(f'| {lib} | {v} | ' + ' | '.join(fmt(cells[(c, o)]) if (c, o) in cells else '-' for c in ORDER for o in OPS) + ' |')

    rt = load('roundtrip.csv')
    if rt:
        out.append('\n## RoundTrip (decode, root, encode in one loop)\n')
        out.append('The Go suite has no RoundTrip benchmark. Rust: faster flag variant. Medians of 10; '
                   'ratio = rattle avx512 / best rival.\n')
        libs = ['lighthouse', 'ssz-rs', 'grandine', 'libssz']
        out.append('| case | rattle avx512 | rattle portable | ' + ' | '.join(libs) + ' | best rival | avx512 ratio | portable ratio |')
        out.append('|---|---|---|' + '---|' * len(libs) + '---|---|---|')
        for case in ORDER:
            a = rt.get(('rattle-ssz', 'avx512', case, 'RoundTrip'))
            p = rt.get(('rattle-ssz', 'portable', case, 'RoundTrip'))
            cells, best = [], None
            for lib in libs:
                c = [(med(x), v) for v in ('native', 'noavx') if (x := rt.get((lib, v, case, 'RoundTrip')))]
                if c:
                    m, v = min(c)
                    cells.append(f'{fmt(m)} ({v})')
                    best = min(best, (m, lib)) if best else (m, lib)
                else:
                    cells.append('-')
            if a and p and best:
                out.append(f'| {case} | {fmt(med(a))} | {fmt(med(p))} | ' + ' | '.join(cells) +
                           f' | {best[1]} | {med(a) / best[0]:.3f} | {med(p) / best[0]:.3f} |')

    typed = load('rattle-typed.csv')
    if typed:
        out.append('\n## Packed, native structs and the generic Value path (rattle-ssz f80370a)\n')
        out.append('All from one binary per build. Struct* = the generated native structs '
                   '(`ssz_decode`, `ssz_encode`, `hash_tree_root`); Typed* = `schema.decode`/`encode`/'
                   '`hash_tree_root` on the generic `Value`. Medians of 10.\n')
        tops = ['Unmarshal', 'StructUnmarshal', 'TypedUnmarshal', 'Expand', 'Marshal', 'StructMarshal', 'TypedMarshal',
                'HashTreeRoot', 'StructHashTreeRoot', 'TypedHashTreeRoot']
        out.append('| build | case | ' + ' | '.join(tops) + ' |')
        out.append('|---|---|' + '---|' * len(tops))
        for v in ['avx512', 'portable']:
            for case in ORDER:
                out.append(f'| {v} | {case} | ' + ' | '.join(
                    fmt(med(typed[k])) if (k := ('rattle-ssz', v, case, op)) in typed else '-' for op in tops) + ' |')

        out.append('\n## Native structs vs the best rival\n')
        out.append('Struct medians from rattle-typed.csv; rivals as in the main table. Ratio below 1 is faster.\n')
        out.append('| case | op | structs avx512 | structs portable | best rival | rival median | avx512 ratio | portable ratio |')
        out.append('|---|---|---|---|---|---|---|---|')
        for case in ORDER:
            for op in OPS:
                r = sorted(rivals[(case, op)], key=lambda t: t[0])
                a = typed.get(('rattle-ssz', 'avx512', case, 'Struct' + op))
                p = typed.get(('rattle-ssz', 'portable', case, 'Struct' + op))
                if r and a and p:
                    out.append(f'| {case} | {op} | {fmt(med(a))} | {fmt(med(p))} | {r[0][1]} ({r[0][2]}) | {fmt(r[0][0])} | '
                               f'{med(a) / r[0][0]:.3f} | {med(p) / r[0][0]:.3f} |')

    held = load('heldout.csv')
    if held:
        hcases = sorted({k[2] for k in held}, key=lambda c: (c.split('-')[1], c.split('-')[0], c))
        hops = ['HashTreeRoot', 'Marshal', 'Unmarshal', 'RoundTrip']
        out.append('\n## Held-out Electra/Fulu inputs, medians of 10\n')
        out.append('consensus-specs mainnet ssz_static random cases; fulu-block-N are the electra-block-N bytes decoded as '
                   'Fulu blocks. libssz = the faster of its two builds per case and op. Ratio = ours / libssz.\n')
        out.append('| case | op | packed avx512 | structs avx512 | libssz | packed ratio | structs ratio |')
        out.append('|---|---|---|---|---|---|---|')
        summary = defaultdict(list)
        for case in hcases:
            for op in hops:
                ls = [(med(x), v) for v in ('native', 'noavx') if (x := held.get(('libssz', v, case, op)))]
                if not ls:
                    continue
                lm, lv = min(ls)
                cells, ratios = [], []
                for v in ('avx512',):
                    for o in (op, 'Struct' + op):
                        x = held.get(('rattle-ssz', v, case, o))
                        cells.append(fmt(med(x)) if x else '-')
                        ratios.append(f'{med(x) / lm:.3f}' if x else '-')
                        if x:
                            summary[(case.rsplit('-', 1)[0], op, v, o.startswith('Struct'))].append(med(x) / lm)
                out.append(f'| {case} | {op} | ' + ' | '.join(cells) + f' | {fmt(lm)} ({lv}) | ' + ' | '.join(ratios) + ' |')
        out.append('\n### Held-out ratios, median over the five cases of each kind\n')
        out.append('| kind | op | packed avx512 | structs avx512 |')
        out.append('|---|---|---|---|')
        for kind in ('electra-block', 'fulu-block', 'electra-state'):
            for op in hops:
                cells = [f'{med(xs):.3f}' if (xs := summary.get((kind, op, v, s))) else '-'
                         for v in ('avx512',) for s in (False, True)]
                out.append(f'| {kind} | {op} | ' + ' | '.join(cells) + ' |')

    raw = here / 'second-machine' / 'heldout.raw'
    if raw.exists():
        rounds = defaultdict(dict)
        for line in raw.read_text().splitlines():
            n, c, o, r, ns = line.split(',')
            rounds[(c, o, r)][n] = float(ns)
        paired = defaultdict(list)
        for (c, o, r), t in rounds.items():
            lib = min(t[n] for n in ('libssz-native', 'libssz-noavx') if n in t)
            for n in ('ours', 'ours-structs'):
                if n in t:
                    paired[(c.rsplit('-', 1)[0], o, n)].append(t[n] / lib)
        out.append('\n### Held-out paired ratios (ab.py, interleaved, 5 rounds per case)\n')
        out.append('Per round: ours / the faster libssz build in that round; median over all rounds of the five cases. '
                   'AVX-512 build. Per-case tables in second-machine/heldout.txt.\n')
        out.append('| kind | op | packed | structs |')
        out.append('|---|---|---|---|')
        for kind in ('electra-block', 'fulu-block', 'electra-state'):
            for op in ('HashTreeRoot', 'Marshal', 'Unmarshal', 'RoundTrip'):
                cells = [f'{med(xs):.3f}' if (xs := paired.get((kind, op, n))) else '-' for n in ('ours', 'ours-structs')]
                out.append(f'| {kind} | {op} | ' + ' | '.join(cells) + ' |')

    raw = here / 'second-machine' / 'ties.raw'
    if raw.exists():
        rounds = defaultdict(dict)
        for line in raw.read_text().splitlines():
            n, c, o, r, ns = line.split(',')
            rounds[(c, o, r)][n] = float(ns)
        out.append('\n## Close cases, 20 paired rounds each\n')
        out.append('The cases that were near a tie with libssz on the development machine, chosen before this run. Per round: ours / '
                   'the faster libssz build in that round. "wins" counts rounds below 1.\n')
        out.append('| case | op | path | median ratio | quartiles | wins |')
        out.append('|---|---|---|---|---|---|')
        for c, o in dict.fromkeys((c, o) for c, o, _ in rounds):
            for n, name in (('ours', 'packed'), ('ours-structs', 'structs')):
                xs = [t[n] / min(t['libssz-native'], t['libssz-noavx']) for (c2, o2, _), t in rounds.items() if (c2, o2) == (c, o)]
                q = statistics.quantiles(xs, n=4)
                out.append(f'| {c} | {o} | {name} | {med(xs):.3f} | {q[0]:.3f} to {q[2]:.3f} | {sum(x < 1 for x in xs)}/{len(xs)} |')

    forks = load('rattle-forks.csv')
    if forks:
        sizes = {}
        sp = here / 'forks-validate.log'
        if sp.exists():
            for line in sp.read_text().splitlines():
                m = re.match(r'(fork-\w+) validated (\d+) bytes', line)
                if m:
                    sizes[m.group(1)] = int(m.group(2))
        out.append('\n## Fork progression, mainnet BeaconState from the Deneb fixture\n')
        out.append('| build | fork | bytes | HashTreeRoot | Marshal | Unmarshal |')
        out.append('|---|---|---|---|---|---|')
        for v in ['avx512', 'portable']:
            for fork in ['deneb', 'electra', 'fulu', 'gloas']:
                c = f'fork-{fork}'
                out.append(f'| {v} | {fork} | {sizes.get(c, "-")} | ' + ' | '.join(
                    fmt(med(forks[k])) if (k := ('rattle-ssz', v, c, op)) in forks else '-' for op in OPS) + ' |')

    hist = load('rattle-history.csv')
    if hist:
        out.append('\n## History of main, medians of 5\n')
        out.append('| build@commit | ' + ' | '.join(f'{c} {o}' for c in ORDER for o in OPS) + ' |')
        out.append('|---|' + '---|' * 12)
        seen = []
        for (lib, v, case, op) in hist:
            if v not in seen:
                seen.append(v)
        for v in seen:
            out.append(f'| {v} | ' + ' | '.join(
                fmt(med(hist[k])) if (k := ('rattle-ssz', v, c, o)) in hist else '-' for c in ORDER for o in OPS) + ' |')

    noisy = []
    for name, data in (('go', go), ('rust', rust), ('rattle', ours), ('roundtrip', rt), ('typed', typed),
                       ('heldout', held), ('forks', forks)):
        for k, xs in data.items():
            if len(xs) > 2 and spread(xs) > 0.10:
                noisy.append(f'| {name} | {" ".join(k)} | {spread(xs):.0%} | {len(xs)} |')
    out.append('\n## Series with spread above 10%\n')
    out.append('Spread = (max - min) / median.\n')
    out.append('| set | series | spread | n |')
    out.append('|---|---|---|---|')
    out.extend(noisy or ['| - | none | - | - |'])

    (here / 'RESULTS.md').write_text('# Results (generated by summarize.py)\n\n' + '\n'.join(out) + '\n')


main()
