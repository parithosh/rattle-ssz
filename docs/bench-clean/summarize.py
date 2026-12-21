"""Turn the raw results in this directory into go.csv and the median tables in RESULTS.md.

Usage: python3 docs/bench-clean/summarize.py   (from the repository root, or anywhere)
Inputs: go-raw/*_results.txt (pk910/ssz-benchmark output), rust.csv, rattle.csv,
rattle-typed.csv, rattle-forks.csv, rattle-history.csv, forks-validate.log.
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

    typed = load('rattle-typed.csv')
    if typed:
        out.append('\n## Typed path (rattle-ssz, bench-clean branch binary)\n')
        out.append('Packed ops on the same binary for reference. Medians of 10.\n')
        tops = ['Unmarshal', 'TypedUnmarshal', 'Expand', 'Marshal', 'TypedMarshal', 'HashTreeRoot', 'TypedHashTreeRoot']
        out.append('| build | case | ' + ' | '.join(tops) + ' |')
        out.append('|---|---|' + '---|' * len(tops))
        for v in ['avx512', 'portable']:
            for case in ORDER:
                out.append(f'| {v} | {case} | ' + ' | '.join(
                    fmt(med(typed[k])) if (k := ('rattle-ssz', v, case, op)) in typed else '-' for op in tops) + ' |')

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
    for name, data in (('go', go), ('rust', rust), ('rattle', ours), ('typed', typed), ('forks', forks)):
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
