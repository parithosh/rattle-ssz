#!/usr/bin/env python3
"""analyze.py OUT[,OUT...] [A B]: medians and 95th percentiles of the samples that monitor.py took, node A against B.
A row whose metric moved once between two scrapes is one exact observation. Busy metrics (more than one observation in
most scrapes) come from Lighthouse's own histogram buckets instead, between the first and the last page."""
import csv, gzip, os, re, sys, collections, statistics as st
outs = sys.argv[1].split(','); A, B = (sys.argv[2:] + ['plain', 'swap'])[:2] if len(sys.argv) > 3 else ('plain', 'swap')
ROWS = [
 ('Block import, whole', 'beacon_block_processing_seconds'),
 ('  state transition of the block', 'beacon_block_processing_core_seconds'),
 ('  state root', 'beacon_block_processing_state_root_seconds'),
 ('  block root', 'beacon_block_processing_block_root_seconds'),
 ('  catch-up of the parent state', 'beacon_block_processing_catch_up_state_seconds'),
 ('  database write', 'beacon_block_processing_db_write_seconds'),
 ('  after execution, before attestable', 'beacon_block_processing_post_exec_pre_attestable_seconds'),
 ('Block from gossip, whole task', 'beacon_processor_worker_time{type="gossip_block"}'),
 ('Payload envelope import', 'payload_envelope_processing_seconds'),
 ('Payload envelope from gossip, whole task', 'beacon_processor_worker_time{type="gossip_execution_payload"}'),
 ('Epoch processing', 'beacon_state_processing_process_epoch'),
 ('Epoch cache', 'beacon_state_processing_epoch_cache'),
 ('Fork choice, whole', 'beacon_fork_choice_seconds'),
 ('Fork choice, after a new head', 'beacon_fork_choice_after_new_head_seconds'),
 ('Attestation, gossip check', 'beacon_unaggregated_attestation_gossip_verification_seconds'),
 ('Attestation, whole task', 'beacon_processor_worker_time{type="gossip_attestation"}'),
 ('Attestation batch, whole task', 'beacon_processor_worker_time{type="gossip_attestation_batch"}'),
 ('Aggregate, gossip check', 'beacon_aggregated_attestation_gossip_verification_seconds'),
 ('Aggregate, whole task', 'beacon_processor_worker_time{type="gossip_aggregate"}'),
 ('Aggregate batch, whole task', 'beacon_processor_worker_time{type="gossip_aggregate_batch"}'),
 ('Payload attestation, gossip check', 'beacon_payload_attestation_gossip_verification_seconds'),
 ('Data column, gossip check', 'beacon_data_column_sidecar_gossip_verification_seconds'),
 ('Attestations observed in a block', 'beacon_block_processing_attestation_observation_seconds'),
 ('Database: state to diff buffer (encode)', 'store_beacon_hdiff_buffer_from_state_seconds'),
 ('Database: diff buffer to state (decode)', 'store_beacon_hdiff_buffer_into_state_seconds'),
 ('Database: diff computed', 'store_hdiff_compute_seconds'),
 ('Database: state compressed', 'store_beacon_state_compress_seconds'),
 ('Database: fork choice encoded', 'beacon_fork_choice_encode_seconds'),
 ('Database: hot blocks replayed', 'store_beacon_replay_hot_blocks_time'),
]
def key(k):  # drop the db label
    return re.sub(r'\{db="hot"\}', '', k)
def read(path):
    return open(path) if os.path.exists(path) else gzip.open(path + '.gz', 'rt')
def samples(name):
    out = collections.defaultdict(list)
    for o in outs:
        try:
            for r in csv.reader(read(f'{o}/samples-{name}.csv')):
                if len(r) == 4: out[key(r[1])].append((float(r[2]) * 1e3, int(r[3]), float(r[0])))
        except EOFError: pass
    return out
def page(path):
    b = collections.defaultdict(dict)
    for l in open(path):
        if '_bucket' not in l: continue
        k, x = l.rsplit(' ', 1); le = re.search(r',?le="([^"]+)"', k); k = k.replace(le[0], '').replace('_bucket', '', 1).replace('{}', '')
        b[key(k)][float(le[1].replace('+Inf', 'inf'))] = float(x)
    return b
def buckets(name):
    tot = collections.defaultdict(collections.Counter)
    for o in outs:
        s, e = page(f'{o}/start-{name}.prom'), page(f'{o}/end-{name}.prom')
        for k in e:
            for le, x in e[k].items(): tot[k][le] += x - s.get(k, {}).get(le, 0)
    return tot
def quantile(b, q):
    n = b[float('inf')]; lo = 0; seen = 0
    for le in sorted(b):
        if b[le] >= q * n and b[le] > seen:
            if le == float('inf'): return lo * 1e3
            return 1e3 * (lo + (le - lo) * (q * n - seen) / (b[le] - seen))
        lo, seen = le, b[le]
def p(v, q):
    v = sorted(v); return v[min(len(v) - 1, int(q * len(v)))]
S = {n: samples(n) for n in (A, B)}
try: H = {n: buckets(n) for n in (A, B)}
except FileNotFoundError: H = None
f = lambda x: '-' if x is None else f'{x:.0f}' if x >= 100 else f'{x:.1f}' if x >= 10 else f'{x:.2f}' if x >= .1 else f'{x:.3f}'
print(f'| ms | n, {A} | n, {B} | median, {A} | median, {B} | ratio | p95, {A} | p95, {B} | mean, {A} | mean, {B} |\n|' + '---|' * 10)
for label, m in ROWS:
    cols = {}
    for n in (A, B):
        v = S[n].get(m, [])
        if not v: break
        total = sum(c for _, c, _ in v); mean = sum(s for s, _, _ in v) / total
        single = [s for s, c, _ in v if c == 1]
        if len(single) > .8 * len(v): cols[n] = (total, p(single, .5), p(single, .95), mean, '')
        elif H and m in H[n]: cols[n] = (total, quantile(H[n][m], .5), quantile(H[n][m], .95), mean, ' (b)')
        else: cols[n] = (total, p([s / c for s, c, _ in v], .5), p([s / c for s, c, _ in v], .95), mean, ' (m)')
    if len(cols) < 2: print(f'| {label} | no samples |'); continue
    a, b = cols[A], cols[B]
    print(f'| {label}{a[4]} | {a[0]:,} | {b[0]:,} | {f(a[1])} | {f(b[1])} | {b[1] / a[1]:.2f} | {f(a[2])} | {f(b[2])} | {f(a[3])} | {f(b[3])} |')
print('\n(b): quantiles interpolated in Lighthouse\'s histogram buckets; (m): quantiles of means between scrapes; else exact observations.\n')
print('| usage | ' + ' | '.join((A, B)) + ' |\n|---|---|---|')
U = {n: [] for n in (A, B)}; wall = {n: 0 for n in (A, B)}; cpu = dict(wall)
for o in outs:
    rows = collections.defaultdict(list)
    for r in csv.DictReader(open(f'{o}/usage.csv')): rows[r['node']].append(r)
    for n in (A, B):
        r = rows[n]; U[n] += r
        for x, y in zip(r, r[1:]):
            d = float(y['cpu_s']) - float(x['cpu_s'])
            if d >= 0 and float(y['t']) - float(x['t']) < 60: cpu[n] += d; wall[n] += float(y['t']) - float(x['t'])
def line(t, g): print(f'| {t} | ' + ' | '.join(g(n) for n in (A, B)) + ' |')
line('hours', lambda n: f'{wall[n] / 3600:.2f}')
line('CPU seconds per minute', lambda n: f'{60 * cpu[n] / wall[n]:.1f}')
line('resident memory, MB, median / p95 / max', lambda n: ' / '.join(f'{x:.0f}' for x in (p([float(r['rss_mb']) for r in U[n]], .5), p([float(r['rss_mb']) for r in U[n]], .95), max(float(r['rss_mb']) for r in U[n]))))
line('data directory at the end, MB', lambda n: U[n][-1]['disk_mb'])
line('peers, median', lambda n: str(p([int(r['peers']) for r in U[n] if r['peers']], .5)))
# paired by block: the same slot on both nodes
for label, m in ROWS[:3] + ROWS[10:11]:
    W = {n: {} for n in (A, B)}
    for n in (A, B):
        for s, c, t in S[n].get(m, []):
            if c == 1: W[n][int(t - 1.0) // 12] = s
    both = [W[B][k] - W[A][k] for k in W[A] if k in W[B]]
    if both: print(f'\npaired by slot, {label.strip()}: {len(both)} slots, median difference {st.median(both):+.2f} ms, {B} faster in {sum(d < 0 for d in both) / len(both):.0%}')
