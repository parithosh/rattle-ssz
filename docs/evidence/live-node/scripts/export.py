#!/usr/bin/env python3
"""export.py: blocks.csv, epochs.csv, summary.csv and usage.csv for charts, from every finished timed phase in ~/live/out.
A sample goes to the slot of the last block that the node's own log says it received before the scrape."""
import bisect, calendar, collections, csv, glob, gzip, importlib.util, io, os, re, sys, time, contextlib
HOME = os.path.expanduser('~/live'); DEST = os.path.expanduser('~/workspace/repo/docs/evidence/live-node')
PHASES = {'p1': ('hoodi', 'plain', 'swap'), 'p2': ('hoodi', 'swap', 'plain'), 'm1': ('mainnet', 'plain', 'swap'),
          'r1': ('hoodi', 'plain', 'release'), 'm2': ('mainnet', 'swap', 'plain')}
LIB = {'plain': '', 'swap': '33277dc', 'release': '57d847a'}; CORES = {'x': '0-1', 'y': '2-3'}
GENESIS = {'hoodi': 1742213400, 'mainnet': 1606824023}
B = 'beacon_block_processing_'
COLS = [('import_ms', B + 'seconds'), ('transition_ms', B + 'core_seconds'), ('state_root_ms', B + 'state_root_seconds'),
        ('block_root_ms', B + 'block_root_seconds'), ('db_write_ms', B + 'db_write_seconds')]
q = lambda v, x: sorted(v)[min(len(v) - 1, int(x * len(v)))] if v else None
r3 = lambda x: '' if x is None else f'{x:.4g}'
def analysis(outs, a, b):
    sys.argv = ['analyze.py', ','.join(outs), a, b]
    spec = importlib.util.spec_from_file_location('analyze', os.path.join(os.path.dirname(__file__), 'analyze.py'))
    m = importlib.util.module_from_spec(spec)
    with contextlib.redirect_stdout(io.StringIO()): spec.loader.exec_module(m)
    return m
def received(phase, slot, impl):
    out = []
    for l in open(f'{HOME}/logs/{phase}/{phase}-{slot}-{impl}.log', errors='replace'):
        if 'New block received' not in l and 'New RPC block received' not in l: continue
        m = re.search(r'^(\w+ \d+ [\d:]+)\.(\d+).*slot: (\d+)', re.sub(r'\x1b\[[0-9;]*m', '', l))
        if m: out.append((calendar.timegm(time.strptime('2026 ' + m[1], '%Y %b %d %H:%M:%S')) + int(m[2]) / 1000, int(m[3])))
    return sorted(out)
blocks, epochs, summary, usage = [], [], [], []
for phase, (net, x, y) in PHASES.items():
    if not os.path.exists(f'{HOME}/out/{phase}.done'): continue
    ours = x if x != 'plain' else y; A = analysis([f'{HOME}/out/{phase}'], 'plain', ours)
    per, ep = {}, {}
    for slot, impl in (('x', x), ('y', y)):
        rec = received(phase, slot, impl); at = [t for t, _ in rec]
        def slot_of(t):
            i = bisect.bisect_right(at, t) - 1
            return rec[i][1] if i >= 0 and t - at[i] < 24 else None
        core = {round(t, 2) for _, c, t in A.S[impl].get(COLS[1][1], []) if c == 1}
        rows = collections.defaultdict(dict)
        for col, m in COLS:
            for ms, c, t in A.S[impl].get(m, []):
                # The import timer also runs for blocks the node already has: keep the scrape with the state transition.
                if col == 'import_ms' and round(t, 2) not in core or col != 'import_ms' and c != 1: continue
                s = slot_of(t)
                if s is not None and col not in rows[s]: rows[s][col] = ms
        per[impl] = {s: r for s, r in rows.items() if 'transition_ms' in r}
        lab = 'plain' if impl == 'plain' else 'ours'
        for s in sorted(per[impl]): blocks.append([net, phase, LIB[impl], s, lab, CORES[slot]] + [r3(per[impl][s].get(c)) for c, _ in COLS])
        ep[impl] = {}
        for ms, c, t in A.S[impl].get('beacon_state_processing_process_epoch', []):
            e = int(t - 2 - GENESIS[net]) // 384
            if c == 1 and e not in ep[impl]: ep[impl][e] = ms
        for e in sorted(ep[impl]): epochs.append([net, phase, LIB[impl], e, lab, CORES[slot], r3(ep[impl][e])])
        last, prev = 0, None
        for r in csv.DictReader(A.read(f'{HOME}/out/{phase}/usage.csv')):
            if r['node'] != impl or float(r['t']) - last < 29: continue
            t, cpu = float(r['t']), float(r['cpu_s'])
            if prev: usage.append([net, phase, LIB[impl], lab, CORES[slot], time.strftime('%FT%TZ', time.gmtime(t)), r3((cpu - prev[1]) / (t - prev[0])), r['cpu_s'], r['rss_mb'], r['disk_mb'], r['peers']])
            last, prev = t, (t, cpu)
    def paired(a, b):
        both = [k for k in a if k in b]
        return (len(both), r3(sum(b[k] < a[k] for k in both) / len(both))) if both else ('', '')
    own = {m: (c, {s: r[c] for s, r in per['plain'].items() if c in r}, {s: r[c] for s, r in per[ours].items() if c in r}) for c, m in COLS}
    own['beacon_state_processing_process_epoch'] = ('epoch', ep['plain'], ep[ours])
    for label, m in A.ROWS:
        head = [label.strip(), m, net, phase, LIB[ours]]
        if m in own:
            _, a, b = own[m]; a_, b_ = list(a.values()), list(b.values())
            if a_ and b_: summary.append(head + [r3(q(a_, .5)), r3(q(b_, .5)), r3(q(a_, .95)), r3(q(b_, .95)), len(a_), len(b_), *paired(a, b), 'exact, one value per block' if m != 'beacon_state_processing_process_epoch' else 'exact, one value per epoch', '', ''])
            continue
        cols = []
        for n in ('plain', ours):
            v = A.S[n].get(m, [])
            if not v: break
            tot = sum(c for _, c, _ in v); mean = sum(s for s, _, _ in v) / tot; one = [s for s, c, _ in v if c == 1]
            if len(one) > .8 * len(v): cols.append((q(one, .5), q(one, .95), tot, 'exact', mean))
            else: cols.append((A.quantile(A.H[n][m], .5), A.quantile(A.H[n][m], .95), tot, 'interpolated in histogram buckets; compare the means', mean))
        if len(cols) == 2:
            a, b = cols; summary.append(head + [r3(a[0]), r3(b[0]), r3(a[1]), r3(b[1]), a[2], b[2], '', '', b[3], r3(a[4]), r3(b[4])])
def write(name, head, rows):
    with open(f'{DEST}/{name}', 'w', newline='') as f: w = csv.writer(f, lineterminator='\n'); w.writerow(head); w.writerows(rows)
    print(name, len(rows))
write('blocks.csv', ['network', 'phase', 'library', 'slot', 'node', 'cores'] + [c for c, _ in COLS], blocks)
write('epochs.csv', ['network', 'phase', 'library', 'epoch', 'node', 'cores', 'epoch_ms'], epochs)
write('summary.csv', ['metric', 'lighthouse_metric', 'network', 'phase', 'library', 'plain_median_ms', 'ours_median_ms', 'plain_p95_ms', 'ours_p95_ms', 'plain_count', 'ours_count', 'paired_count', 'share_ours_faster', 'method', 'plain_mean_ms', 'ours_mean_ms'], summary)
write('usage.csv', ['network', 'phase', 'library', 'node', 'cores', 'time', 'cpu_cores_used', 'cpu_seconds_total', 'resident_mb', 'data_dir_mb', 'peers'], usage)
