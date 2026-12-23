"""Turn the raw results in this directory into go.csv and the tables in RESULTS.md.

Usage: python3 docs/bench-final/summarize.py
Inputs: go-raw/*_results.txt, rust.csv, rattle.csv, roundtrip.csv, rattle-typed.csv, heldout.csv, rattle-forks.csv,
rattle-history.csv, rattle-history-structs.csv, forks-validate.log, second-machine/pairs-*.csv. Missing files are skipped.

One rule shapes every table: operations that do different work never share a column, and never count as each other's win.
kinds.py says what each operation does. `rattle-ssz` always means our native structs.
"""

import csv
import re
import statistics
from collections import defaultdict
from pathlib import Path

import kinds as K

here = Path(__file__).resolve().parent
CASES = {'BlockMainnet': 'block-mainnet', 'BlockMinimal': 'block-minimal',
         'StateMainnet': 'state-mainnet', 'StateMinimal': 'state-minimal'}
ORDER = ['block-mainnet', 'block-minimal', 'state-mainnet', 'state-minimal']
OURS, PACKED, GENERIC = 'rattle-ssz', 'rattle-ssz-packed', 'rattle-ssz-generic'
NATIVE = {K.DECODE: 'Unmarshal', K.ENCODE: 'Marshal', K.ROOT: 'HashTreeRoot'}
BUILDS = ['avx512', 'portable']
out = []
med = statistics.median


def go_csv():
    rows = []
    for path in sorted((here / 'go-raw').glob('*_results.txt')):
        lib = path.name[:-len('_results.txt')]
        for line in path.read_text().splitlines():
            m = re.match(r'Benchmark(\w+?)_(\w+?)(?:-\d+)?\s+\d+\s+([\d.]+) ns/op', line)
            if m and m.group(1) in CASES:
                rows.append((lib, 'go1.25.0', CASES[m.group(1)], m.group(2), m.group(3), *K.classify(lib, CASES[m.group(1)], m.group(2))))
    with open(here / 'go.csv', 'w', newline='') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(['library', 'variant', 'case', 'op', 'sample_ns', 'kind', 'how'])
        w.writerows(rows)


def load(name):
    """(library, variant, case, op) -> samples. The kind column must agree with kinds.py, and every series be complete."""
    samples, path = defaultdict(list), here / name
    if path.exists():
        for r in csv.DictReader(open(path)):
            assert (r['kind'], r['how']) == K.classify(r['library'], r['case'], r['op']), (name, r)
            samples[r['library'], r['variant'], r['case'], r['op']].append(float(r['sample_ns']))
    short = [k for k, x in samples.items() if len(x) != max(map(len, samples.values()))]
    assert not short, f'{name}: series with missing samples: {short[:5]}'
    return samples


def fmt(ns):
    return f'{ns / 1e6:.2f} ms' if ns >= 1e6 else f'{ns / 1e3:.1f} µs' if ns >= 1e3 else f'{ns:.0f} ns'


def cell(xs):
    return fmt(med(xs)) if xs else ''


def table(title, note, head, rows, level='##'):
    if rows:
        out.extend([f'\n{level} {title}\n', note + '\n', '| ' + ' | '.join(head) + ' |', '|' + '---|' * len(head)])
        out.extend('| ' + ' | '.join(map(str, r)) + ' |' for r in rows)


def rivals_of(*sets):
    """(case, op) -> [(median, library, variant)], one entry per library: the faster flag variant of a Rust library."""
    best = {}
    for data in sets:
        for (lib, v, case, op), xs in data.items():
            if not lib.startswith('rattle'):
                m = (med(xs), lib, v)
                best[lib, case, op] = min(best.get((lib, case, op), m), m)
    r = defaultdict(list)
    for (lib, case, op), m in best.items():
        r[case, op].append(m)
    return {k: sorted(v) for k, v in r.items()}


def comparisons(ours, rivals, order, builds, title, level='##'):
    """decode, encode and root of the native structs against native values, then the packed record on its own."""
    wins, packed_wins, packed_rows = defaultdict(lambda: [0, 0]), defaultdict(lambda: [0, 0]), []
    for kind, op in NATIVE.items():
        rows = []
        for case in order:
            r = rivals.get((case, op))
            if not r:
                continue
            xs = [ours.get((OURS, b, case, op)) for b in builds]
            ratios = [med(x) / r[0][0] if x else None for x in xs]
            for b, q in zip(builds, ratios):
                if q is not None:
                    wins[b, kind][0] += q < 1
                    wins[b, kind][1] += 1
            rows.append([case, *map(cell, xs), f'{r[0][1]} ({r[0][2]})', fmt(r[0][0]), *(f'{q:.3f}' if q else '' for q in ratios),
                         f'{r[1][1]} {fmt(r[1][0])}' if len(r) > 1 else ''])
        table(f'{title}: {kind}', {K.DECODE: 'Bytes to a native value with every field. Ours: the native structs. An empty cell: our structs '
              'cannot hold that input (block-minimal uses an older limit of 32 blob commitments).',
              K.ENCODE: 'A native value to new bytes, every field written.', K.ROOT: 'The full root of a decoded value, nothing cached.'}[kind]
              + ' Ratio = our structs / best rival, below 1 is faster.',
              ['case', *(f'structs {b}' for b in builds), 'best rival', 'rival median', *(f'{b} ratio' for b in builds), 'runner-up'], rows, level)
    rows = []
    for case in order:
        r = [rivals.get((case, op)) for op in ('Unmarshal', 'HashTreeRoot')]
        if not all(r):
            continue
        libs = {m[1] for m in r[0]} & {m[1] for m in r[1]}
        total, lib = min((sum(m[0] for x in r for m in x if m[1] == l), l) for l in libs)
        for path, what in ((OURS, 'decode + root'), (PACKED, 'packed unpack + root: builds no native fields')):
            t = [[ours.get((path, b, case, op)) for op in ('Unmarshal', 'HashTreeRoot')] for b in builds]
            if any(all(x) for x in t):
                s = [sum(map(med, x)) if all(x) else None for x in t]
                rows.append([case, what, *(fmt(x) if x else '' for x in s), f'{lib}, decode + root', fmt(total), *(f'{x / total:.3f}' if x else '' for x in s)])
    table(f'{title}: from bytes to root', 'End to end: the only rows compared across kinds. Sums of medians. The second column says what our side does; '
          'rivals always decode. Not counted as wins.', ['case', 'ours', *builds, 'best rival', 'rival', *(f'{b} ratio' for b in builds)], rows, level)
    for case in order:
        for op, how in (('Unmarshal', K.PACKED['Unmarshal']), ('Marshal', K.PACKED['Marshal']), ('HashTreeRoot', K.PACKED['HashTreeRoot'])):
            xs, r, ratios = [ours.get((PACKED, b, case, op)) for b in builds], rivals.get((case, op)), []
            if not any(xs):
                continue
            for b, x in zip(builds, xs):
                q = med(x) / r[0][0] if x and r and how[0] != K.UNPACK else None
                ratios.append(f'{q:.3f}' if q else 'not comparable')
                if q:
                    packed_wins[b, how[0]][0] += q < 1
                    packed_wins[b, how[0]][1] += 1
            packed_rows.append([case, *how, *map(cell, xs), *ratios])
    table(f'{title}: our packed record', 'A different thing from a native value, so it has its own rows and its own count. `packed unpack` checks the bytes against a '
          'schema and keeps a copy; no field has a name. It is never compared with a decode. The encode and root ratios are against the best '
          'native-value rival, and its encode does less work.',
          ['case', 'kind', 'what it does', *builds, *(f'{b} ratio' for b in builds)], packed_rows, level)
    table(f'{title}: wins', 'Cases where our median is below the best rival\'s. The structs are the count to quote.',
          ['path', 'build', 'decode', 'encode', 'root'],
          [[name, b, *(f'{w[b, k][0]} of {w[b, k][1]}' if w[b, k][1] else 'not counted' for k in NATIVE)]
           for name, w in (('native structs', wins), ('packed record, own count', packed_wins)) for b in builds if any(k[0] == b for k in list(w))], level)


def pairs(path):
    """Per-round ratios, one table per kind of work."""
    data = defaultdict(lambda: defaultdict(dict))
    for r in csv.DictReader(open(path)):
        assert (r['kind'], r['how']) == K.classify(r['library'], r['case'], r['op']), (path, r)
        ours = r['library'].startswith('rattle')
        who = (r['library'], '' if ours else r['variant'])
        data[r.get('set', path.stem)][r['case'], int(r['round'])][(r['variant'] if ours else None), *who, r['op']] = float(r['sample_ns'])
    tables = defaultdict(list)

    def stats(xs):
        q = statistics.quantiles(xs, n=4)
        word = 'faster' if q[2] < 1 else 'slower' if q[0] > 1 else 'tie'
        return f'{med(xs):.3f} ({q[0]:.3f} to {q[2]:.3f})', f'{sum(x < 1 for x in xs)}/{len(xs)}', word

    for name, rounds in data.items():
        for case in dict.fromkeys(c for c, _ in rounds):
            rs = [t for (c, _), t in rounds.items() if c == case]
            has = set.intersection(*map(set, rs))
            versions = sorted({k[0] for k in has if k[0]})

            def rival(lib, op):
                ks = [k for k in has if k[1] == lib and k[3] == op]
                return min(ks, key=lambda k: med([t[k] for t in rs]), default=None)

            def compare(kind, mine, theirs, label, what=''):
                if None in mine or None in theirs or not set(mine + theirs) <= has:
                    return
                a, b = [[sum(t[k] for k in ks) for t in rs] for ks in (mine, theirs)]
                tables[kind].append([name, case, label, fmt(med(a)), what or theirs[0][1], fmt(med(b)), *stats([x / y for x, y in zip(a, b)])])
            for v in versions:
                S = {op: (v, OURS, '', op) for op in NATIVE.values()}
                P = {op: (v, PACKED, '', op) for op in NATIVE.values()}
                D, E, R = NATIVE.values()
                for lib in ('libssz', 'dynamic-ssz'):
                    for kind, op in NATIVE.items():
                        compare(kind, [S[op]], [rival(lib, op)], f'structs {v}')
                    compare('packed encode', [P[E]], [rival(lib, E)], f'packed {v}')
                    compare('packed root', [P[R]], [rival(lib, R)], f'packed {v}')
                    compare('end to end', [S[D], S[R]], [rival(lib, D), rival(lib, R)], f'structs {v}: decode + root', f'{lib}: decode + root')
                    compare('end to end', [P[D], P[R]], [rival(lib, D), rival(lib, R)], f'packed {v}: unpack + root', f'{lib}: decode + root')
                for kind, op in ((K.DECODE, D), (K.ENCODE, E)):
                    for when, label in (('NoRoot', 'no root between'), ('AfterRoot', 'a root before each call')):
                        for build in ('native-codec', 'noavx'):
                            compare(f'{kind} alone', [(v, OURS, '', op + when)], [(None, 'libssz', build, op + when)], f'structs {v}: {label}', f'libssz {build}')
                if P[D] in has:
                    tables[K.UNPACK].append([name, case, f'packed {v}', cell([t[P[D]] for t in rs])])
                silver = lambda op: (None, 'silver', '-', op)
                for what, ops in ((f'structs {v}', S), (f'packed {v}', P)):
                    compare('root, value against bytes', [ops[R]], [silver('Root')], what, 'silver: root from bytes')
                    act = 'decode' if ops is S else 'unpack'
                    compare('end to end', [ops[D], ops[R]], [silver('AcceptRoot')], f'{what}: {act} + root', 'silver: check + root')
                    compare('end to end', [ops[D], ops[R]], [silver('LoadRoot')], f'{what}: {act} + root', 'silver: load + root, also builds columns, key index, trees')
                    if '-state-' in case:
                        compare('encode of a state, value against columns', [ops[E]], [silver('Encode')], what, 'silver: from its columns')
            for k in sorted((k for k in has if k[1] == 'silver'), key=str):
                kind, how = K.classify('silver', case, k[3])
                xs = [t[k] for t in rs]
                q = statistics.quantiles(xs, n=4)
                if kind in (K.CHECK, K.CHANGE) or 'joins' in how or 'BLS' in how:
                    tables[f'alone: {kind}'].append([name, case, 'silver', how, f'{fmt(med(xs))} ({fmt(q[0])} to {fmt(q[2])})'])
    ratio = ['set', 'case', 'ours', 'our median', 'against', 'its median', 'ratio (quartiles)', 'rounds won', 'verdict']
    alone = ['set', 'case', 'library', 'what it does', 'median (quartiles)']
    text = {
        K.DECODE: ('decode', 'Both sides build every field.', ratio), K.ENCODE: ('encode', 'Both sides write every field of a value.', ratio),
        K.ROOT: ('root', 'Both sides hash a decoded value in full.', ratio),
        f'{K.DECODE} alone': ('decode, with and without a root before each call', 'Each call is timed alone and a sample is the median of 40. The root is of another copy, off the clock. libssz native-codec hashes without AVX.', ratio),
        f'{K.ENCODE} alone': ('encode, with and without a root before each call', 'Each call is timed alone and a sample is the median of 40. The root is of another copy, off the clock. libssz native-codec hashes without AVX.', ratio),
        'end to end': ('from bytes to root', 'Compared across kinds; both columns say what that side does.', ratio),
        'root, value against bytes': ('root, a decoded value against bytes', 'Silver hashes the received bytes; ours hash a value.', ratio),
        'encode of a state, value against columns': ('encode of a state', 'Silver writes from its columns; ours from a value.', ratio),
        'packed encode': ('our packed record: encode', 'It returns the bytes it kept, less work than the rival does.', ratio),
        'packed root': ('our packed record: root', 'From the packed record against a decoded value.', ratio),
        K.UNPACK: ('our packed record: packed unpack', 'Never compared with a decode.', ['set', 'case', 'ours', 'median']),
        f'alone: {K.CHECK}': ('check', 'Validates the bytes and builds nothing. Never compared with a decode.', alone),
        f'alone: {K.ENCODE}': ('encode by joining', 'Joins parts that are already encoded. Never compared with writing a value.', alone),
        f'alone: {K.LOAD_ROOT}': ('load with BLS keys', 'Decompresses every validator key, which is not SSZ work.', alone),
        f'alone: {K.CHANGE}': ('root after a change', 'Cached. Never compared with a full root.', alone)}
    assert set(tables) <= set(text), set(tables) - set(text)
    if tables:
        out.append(f'\n## Paired rounds: {path.name}\n\nEach round ran every contestant once, in rotating order. Ratios are per round, against the better libssz '
                   'build. Verdict: tie when the quartiles include 1. These settle any difference below about 10%.')
    for k, (title, note, head) in text.items():
        table(title, note, head, tables.get(k), '###')


def main():
    go_csv()
    go, rust, ours, typed = load('go.csv'), load('rust.csv'), load('rattle.csv'), load('rattle-typed.csv')
    if (here / 'INTERIM.md').exists():
        out.append('> **INTERIM, not the final results.** The timings come from several rattle-ssz versions. See [INTERIM.md](INTERIM.md).\n')
    out.append('Operations that do different work never share a column here, and never count as each other\'s win. `rattle-ssz` or "structs" is '
               'our native structs; "packed" is our packed record, which has its own tables. [kinds.py](kinds.py) defines the kinds.\n')
    out.append('The tables show 33277dc. The release, 6274fa8, has its own files and paired tables; see [METHODS.md](METHODS.md#the-release-6274fa8).\n')
    rivals = rivals_of(go, rust)
    comparisons(ours, rivals, ORDER, BUILDS, 'Deneb')

    for kind, op in NATIVE.items():
        libs = defaultdict(dict)
        for data in (go, rust, ours):
            for (lib, v, case, o), xs in data.items():
                if o == op and lib != PACKED:
                    libs[lib, v][case] = xs
        table(f'All libraries: {kind}', 'Medians of 10. Every library here ' + {K.DECODE: 'builds every field of a native value.', K.ENCODE: 'writes every field.',
              K.ROOT: 'hashes a decoded value in full.'}[kind] + (' Lighthouse and Grandine keep keys and signatures as bytes, and build their caches empty.' if kind == K.DECODE else ''),
              ['library', 'variant', *ORDER], [[l, v, *(cell(c.get(x)) for x in ORDER)] for (l, v), c in sorted(libs.items())])

    rows = [[lib, case, op, *map(cell, xs), min((med(x), v) for x, v in zip(xs, ('native', 'noavx')) if x)[1]]
            for lib in ('lighthouse', 'ssz-rs', 'grandine', 'libssz') for case in ORDER for op in NATIVE.values()
            if any(xs := [rust.get((lib, v, case, op)) for v in ('native', 'noavx')])]
    table('Rust flag variant chosen per library, case and op', 'native = `-C target-cpu=native`; noavx = the same with `-C target-feature=-avx`. The faster one counts.',
          ['library', 'case', 'op', 'native', 'noavx', 'kept'], rows)

    rt = load('roundtrip.csv')
    rr = rivals_of({k: v for k, v in rt.items()})
    table('Round trip in one loop', 'Ours exists for the packed record only (packed unpack, root, encode), and rivals decode, root and encode a native value. '
          'Different work, so no ratio and no win.', ['case', *(f'packed {b}' for b in BUILDS), 'fastest native-value library', 'its median'],
          [[c, *(cell(rt.get((PACKED, b, c, 'RoundTrip'))) for b in BUILDS), r[0][1], fmt(r[0][0])] for c in ORDER if (r := rr.get((c, 'RoundTrip')))])
    ops = ['TypedUnmarshal', 'Expand', 'TypedMarshal', 'TypedHashTreeRoot']
    table('The old generic path, for reference', 'A schema-driven tree of values without named fields.', ['build', 'case', *ops],
          [[b, c, *(cell(typed.get((GENERIC, b, c, o))) for o in ops)] for b in BUILDS for c in ORDER if (GENERIC, b, c, ops[0]) in typed])

    held = load('heldout.csv')
    order = sorted({k[2] for k in held}, key=lambda c: (c.split('-')[1], c))
    comparisons(held, rivals_of(held), order, ['avx512'], 'Held-out Electra and Fulu inputs, libssz only')
    for path in sorted((here / 'second-machine').glob('pairs-*.csv')):
        pairs(path)

    forks, sizes = load('rattle-forks.csv'), {}
    if (log := here / 'forks-validate.log').exists():
        sizes = dict(re.findall(r'(fork-\w+) validated (\d+) bytes', log.read_text()))
    hist, hs = load('rattle-history.csv'), load('rattle-history-structs.csv')
    D, E, R = NATIVE.values()
    for lib, name, first in ((OURS, 'native structs', 'decode'), (PACKED, 'packed record', 'packed unpack')):
        table(f'Fork progression: {name}', 'The Deneb mainnet state carried into each fork.', ['build', 'fork', 'bytes', 'root', 'encode', first],
              [[b, f, sizes.get(f'fork-{f}', ''), *(cell(forks[lib, b, f'fork-{f}', o]) for o in (R, E, D))]
               for b in BUILDS for f in ('deneb', 'electra', 'fulu', 'gloas') if (lib, b, f'fork-{f}', R) in forks])
        h = hs if lib == OURS else hist
        table(f'History: {name}', 'Medians of 5.', ['build@commit', *(f'{c} {k}' for c in ORDER for k in ('root', 'encode', first))],
              [[v, *(cell(h.get((lib, v, c, o))) for c in ORDER for o in (R, E, D))] for v in dict.fromkeys(k[1] for k in h)])

    noisy = [[n, ' '.join(k), f'{(max(x) - min(x)) / med(x):.0%}', len(x)] for n, d in (('go', go), ('rust', rust), ('rattle', ours), ('roundtrip', rt),
             ('generic', typed), ('heldout', held), ('forks', forks)) for k, x in d.items() if len(x) > 2 and max(x) - min(x) > 0.10 * med(x)]
    table('Series with spread above 10%', 'Spread = (max - min) / median.', ['set', 'series', 'spread', 'n'], noisy)
    (here / 'RESULTS.md').write_text('# Results (generated by summarize.py)\n\n' + '\n'.join(out) + '\n')


main()
