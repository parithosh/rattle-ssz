"""Combine the pinned upstream run and tools/bench.sh output into a per-case baseline."""

import csv
import re
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median


upstream, rattle = map(Path, sys.argv[1:])
cases = defaultdict(lambda: defaultdict(list))
for lib in ('fastssz-v1', 'fastssz-v2', 'dynamicssz-codegen', 'dynamicssz-reflection',
            'karalabessz', 'prysmssz', 'ztyp'):
    log = (upstream / f'{lib}_results.txt').read_text()
    if 'PASS' not in log.splitlines() or 'FAIL' in log:
        sys.exit(f'{lib}: incomplete or failed benchmark')
    for case, ns in re.findall(r'^Benchmark(\w+)(?:-\d+)?\s+\d+\s+([\d.]+) ns/op', log, re.M):
        cases[case][lib].append(float(ns))

fixture = None
for line in rattle.read_text().splitlines():
    if ' validated ' in line:
        fixture = line.split()[0].title().replace('-', '')
    elif line.endswith(' ns/op'):
        op, _, ns, _ = line.split()
        if not fixture:
            sys.exit(f'Missing fixture for {line}')
        cases[f'{fixture}_{op}']['rattle'].append(int(ns))
        fixture = None

# The pinned suite has 80 Go series (including 20 streaming series) and 12 packed series.
if sum(map(len, cases.values())) != 92 or sum('rattle' in series for series in cases.values()) != 12:
    sys.exit('Incomplete Deneb matrix')
writer = csv.writer(sys.stdout, lineterminator='\n')
writer.writerow(['case', 'library', 'mean_ns', 'median_ns', *[f'ns_{n}' for n in range(1, 11)]])
for case, series in sorted(cases.items()):
    for lib, samples in sorted(series.items(), key=lambda item: mean(item[1])):
        if len(samples) != 10:
            sys.exit(f'{case} {lib}: expected 10 samples, got {len(samples)}')
        writer.writerow([case, lib, mean(samples), median(samples), *samples])
