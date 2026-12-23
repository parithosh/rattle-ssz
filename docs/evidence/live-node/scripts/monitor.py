#!/usr/bin/env python3
"""monitor.py OUT HOURS NAME=SLOT:IMPL NAME=SLOT:IMPL [...]
Follows the nodes and compares them. Roots are compared once both are at the head; timing starts WARM (300) seconds
later and lasts HOURS. Writes to OUT:
  samples-NODE.csv t, node, metric, seconds added, observations added   (every 2 s, only what moved)
  usage.csv        t, node, cpu seconds so far, resident MB, data directory MB, peers, free MB of the machine
  slots.csv        slot, block root, state root on each node, verdict
  finality.csv     epoch checkpoints on each node, verdict
  differences.log  one line per broken invariant, with its ID
  start-/end-NODE.prom  the whole metrics page
Invariants:
  I1 same canonical block root at a slot, once it is three slots old
  I2 same state root of that block, and the state the node holds under it has that root
  I3 same previous justified, current justified and finalized checkpoint at an epoch, read four slots into it
  I4 finalized root is the public checkpoint provider's for that epoch
  I5 every node's head is within two slots of the furthest node's, and within 25 of the clock's, once it got there
  I6 the node's process is alive
"""
import csv, json, os, re, subprocess, sys, time, urllib.request, threading
out, hours, *nodes = sys.argv[1:]
os.makedirs(out, exist_ok=True)
NET = os.environ.get('NET', 'hoodi')
GENESIS = {'hoodi': 1742213400, 'mainnet': 1606824023}[NET]
PUBLIC = {'hoodi': 'https://checkpoint-sync.hoodi.ethpandaops.io', 'mainnet': 'https://mainnet.checkpoint.sigp.io'}[NET]
PHASE = os.path.basename(out.rstrip('/'))
N = {}
alerts = 0
for a in nodes:
    name, rest = a.split('='); slot, impl = rest.split(':'); k = {'x': 1, 'y': 2, 'z': 3}[slot]
    N[name] = dict(http=5050 + k, met=5150 + k, dir=os.path.expanduser(f'~/live/{PHASE}-{slot}-{impl}'), seen=False, late=False, last={})
KEEP = re.compile(r'^(beacon_block_processing|beacon_state_processing|beacon_attestation_processing|beacon_\w*gossip_verification|'
    r'beacon_(epoch|state|head|fork_choice|persist)|payload_|store_|beacon_processor_worker_time|beacon_(un)?aggregated|'
    r'beacon_block_(delay|production)|process_|block_|state_|tree_hash|gossipsub_|libp2p_(peers|attestation)|beacon_data_column|'
    r'beacon_processor_(events|work))')
def get(url, raw=False, t=10):
    with urllib.request.urlopen(urllib.request.Request(url, headers={'User-Agent': 'curl/8'}), timeout=t) as r:
        b = r.read()
    return b.decode() if raw else json.loads(b)
def log(ident, text):
    line = f'{time.strftime("%FT%TZ", time.gmtime())} {ident} {text}'
    print(line, flush=True)
    with open(f'{out}/differences.log', 'a') as f: f.write(line + '\n')
    if ident != 'I5' or 'back' not in text:
        global alerts; alerts += 1
        if alerts <= 5:
            with open(os.path.expanduser('~/live.alert'), 'a') as f: f.write(f'{PHASE}: {line[:600]}\n')
def writer(name, head):
    new = not os.path.exists(f'{out}/{name}'); f = open(f'{out}/{name}', 'a', newline=''); w = csv.writer(f)
    if new: w.writerow(head)
    return f, w
def scrape(n):
    v = {}
    for line in get(f'http://127.0.0.1:{n["met"]}/metrics', True).splitlines():
        if line.startswith('#') or '_bucket' in line.split(' ')[0]: continue
        k, x = line.rsplit(' ', 1); v[k] = float(x)
    return v
def sampler(name, n):
    f = open(f'{out}/samples-{name}.csv', 'a', newline=''); w = csv.writer(f)
    n1 = 0
    while not stop:
        t = time.time()
        try: v = scrape(n)
        except Exception: time.sleep(2); continue
        for k, x in v.items() if go else ():
            if not KEEP.match(k) or "_lock_" in k or "events" in k or "_queue" in k: continue
            if '_count' in k:
                s = k.replace('_count', '_sum', 1)
                if s in v:
                    d = x - n['last'].get(k, 0)
                    if d > 0 and k in n['last'] or (d > 0 and n['last']):
                        w.writerow([f'{t:.2f}', k.replace('_count', '', 1), f"{v[s] - n['last'].get(s, 0):.7g}", int(d)])
        n['last'] = v; n1 += 1
        if n1 % 30 == 0: f.flush()
        time.sleep(max(0, 2 - (time.time() - t)))
    f.close()
def usage(name, n):
    pid = int(open(n['dir'] + '/pid').read())
    st = open(f'/proc/{pid}/stat').read().rsplit(')', 1)[1].split()
    rss = int(st[21]) * 4096 / 1e6
    return (int(st[11]) + int(st[12])) / 100, rss
def checkpoint(n):
    d = get(f'http://127.0.0.1:{n["http"]}/eth/v1/beacon/states/head/finality_checkpoints')['data']
    return [(d[k]['epoch'], d[k]['root']) for k in ('previous_justified', 'current_justified', 'finalized')]
def header(n, slot):
    try:
        d = get(f'http://127.0.0.1:{n["http"]}/eth/v1/beacon/headers/{slot}')['data']
        return d['root'], d['header']['message']['state_root']
    except urllib.error.HTTPError as e:
        if e.code == 404: return 'empty', 'empty'
        raise
def state_root(n, slot):
    return get(f'http://127.0.0.1:{n["http"]}/eth/v1/beacon/states/{slot}/root')['data']['root']
stop = False; go = None; since = None; WARM = float(os.environ.get('WARM', 300))
for name, n in N.items(): threading.Thread(target=sampler, args=(name, n), daemon=True).start()
fu, wu = writer('usage.csv', ['t', 'node', 'cpu_s', 'rss_mb', 'disk_mb', 'peers', 'free_mb'])
fs, ws = writer('slots.csv', ['slot', 'verdict'] + [f'{a}_{b}' for a in N for b in ('block', 'state', 'held_state')])
ff, wf = writer('finality.csv', ['epoch', 'verdict'] + [f'{a}_{b}' for a in N for b in ('previous', 'current', 'finalized')])
end = time.time() + 86400
nxt, tick, disk, epochs, public = None, 0, {}, set(), {}
dead = set(); counts = dict(slots=0, equal=0, empty=0)
while time.time() < end and not os.path.exists(out + '/stop'):
    t = time.time(); slot = int(t - GENESIS) // 12
    free = int(re.search(r'MemAvailable:\s+(\d+)', open('/proc/meminfo').read())[1]) // 1024
    for name, n in N.items():
        try:
            cpu, rss = usage(name, n)
            if tick % 12 == 0:
                disk[name] = int(subprocess.run(['du', '-sm', n['dir']], capture_output=True, text=True).stdout.split()[0])
                try: n['peers'] = int(get(f'http://127.0.0.1:{n["http"]}/eth/v1/node/peer_count')['data']['connected'])
                except Exception: n['peers'] = -1
            if go: wu.writerow([f'{t:.1f}', name, cpu, f'{rss:.0f}', disk.get(name), n.get('peers'), free])
        except (FileNotFoundError, ProcessLookupError, IndexError, ValueError):
            if name not in dead: dead.add(name); log('I6', f'{name}: process gone')
            continue
        try: head = int(get(f'http://127.0.0.1:{n["http"]}/eth/v1/node/syncing')['data']['head_slot'])
        except Exception: continue
        n['head'] = head; lag = max(m.get('head', 0) for m in N.values()) - head if n['seen'] and slot - head < 25 else slot - head
        if lag <= 1 and not n['seen']:
            n['seen'] = True; print(f'{name} reached the head at slot {head}', flush=True)
        if n['seen'] and lag > 2 and not n['late']: n['late'] = True; log('I5', f'{name}: head {head}, clock {slot}')
        if lag <= 1 and n['late']: n['late'] = False; log('I5', f'{name}: back at the head, {head}')
    fu.flush(); tick += 1
    if all(n['seen'] for n in N.values()): since = since or t
    if since and not go and t > since + WARM:
        for name, n in N.items(): open(f'{out}/start-{name}.prom', 'w').write(get(f'http://127.0.0.1:{n["met"]}/metrics', True))
        go = t; end = t + float(hours) * 3600; print('timing starts', time.strftime('%FT%TZ', time.gmtime(t)), flush=True)
    if all(n['seen'] for n in N.values()):
        if nxt is None: nxt = slot - 3
        while nxt <= slot - 3:
            try:
                rows = [(*header(n, nxt), state_root(n, nxt)) for n in N.values()]
            except Exception as e:
                if nxt < slot - 20: log('I1', f'slot {nxt}: not answered: {e!r}'); nxt += 1
                break
            ok1 = len({r[0] for r in rows}) == 1; ok2 = len({r[1:] for r in rows}) == 1 and all(r[1] in ('empty', r[2]) for r in rows)
            if not ok1: log('I1', f'slot {nxt}: {dict(zip(N, [r[0] for r in rows]))}')
            if not ok2: log('I2', f'slot {nxt}: {dict(zip(N, [r[1:] for r in rows]))}')
            ws.writerow([nxt, 'same' if ok1 and ok2 else 'DIFFERENT'] + [x for r in rows for x in r]); fs.flush()
            counts['slots'] += 1; counts['equal'] += ok1 and ok2; counts['empty'] += rows[0][0] == 'empty'
            nxt += 1
        ep = slot // 32
        if slot % 32 >= 4 and ep not in epochs:
            try:
                rows = [checkpoint(n) for n in N.values()]
                ok = all(r == rows[0] for r in rows)
                if not ok: log('I3', f'epoch {ep}: {dict(zip(N, rows))}')
                wf.writerow([ep, 'same' if ok else 'DIFFERENT'] + [f'{e}:{r}' for row in rows for e, r in row]); ff.flush()
                epochs.add(ep); public[rows[0][2][0]] = rows[0][2][1]
            except Exception as e: print('finality', repr(e), flush=True)
            try:
                h = get(PUBLIC + '/eth/v1/beacon/states/finalized/finality_checkpoints')['data']['finalized']
                if h['epoch'] in public:
                    same = public[h['epoch']] == h['root']
                    if not same: log('I4', f'epoch {h["epoch"]}: ours {public[h["epoch"]]}, public {h["root"]}')
                    else: print(f'epoch {ep}: finalized {h["epoch"]} is the public one; {counts}', flush=True)
                else: print(f'epoch {ep}: public finalized {h["epoch"]}, ours {rows[0][2][0]}', flush=True)
            except Exception as e: print('public', repr(e), flush=True)
    time.sleep(max(0, 5 - (time.time() - t)))
stop = True
for name, n in N.items():
    try: open(f'{out}/end-{name}.prom', 'w').write(get(f'http://127.0.0.1:{n["met"]}/metrics', True))
    except Exception as e: print(name, repr(e))
json.dump(counts, open(f'{out}/counts.json', 'w')); print('done', counts, flush=True)
time.sleep(4)
