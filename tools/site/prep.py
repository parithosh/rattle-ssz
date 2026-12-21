#!/usr/bin/env python3
"""Turn docs/bench-clean/ into the files tools/site/build.py reads: prep.py SRC OUT"""
import csv, os, re, shutil, sys
src, out = sys.argv[1:3]
os.makedirs(out, exist_ok=True)
rd = lambda f: csv.DictReader(open(os.path.join(src, f)))

with open(os.path.join(out, 'samples.csv'), 'w') as fh:
    w = csv.writer(fh); w.writerow(['library', 'variant', 'case', 'op', 'sample_ns'])
    for f in ('go.csv', 'rust.csv', 'rattle.csv'):
        for r in rd(f): w.writerow([r['library'], r['variant'], r['case'], r['op'], r['sample_ns']])

with open(os.path.join(out, 'history.csv'), 'w') as fh:
    w = csv.writer(fh); w.writerow(['commit', 'variant', 'case', 'op', 'sample_ns'])
    for r in rd('rattle-history.csv'):
        v, c = r['variant'].split('@'); w.writerow([c, v, r['case'], r['op'], r['sample_ns']])

sizes = {}
for line in open(os.path.join(src, 'RESULTS.md')):
    m = re.match(r'\|\s*avx512\s*\|\s*(\w+)\s*\|\s*([\d,]+)\s*\|', line)
    if m: sizes[m.group(1).lower()] = int(m.group(2).replace(',', ''))
with open(os.path.join(out, 'forks.csv'), 'w') as fh:
    w = csv.writer(fh); w.writerow(['fork', 'variant', 'op', 'sample_ns', 'bytes'])
    for r in rd('rattle-forks.csv'):
        f = r['case'].replace('fork-', ''); w.writerow([f, r['variant'], r['op'], r['sample_ns'], sizes.get(f, 0)])

with open(os.path.join(out, 'typed.csv'), 'w') as fh:
    w = csv.writer(fh); w.writerow(['variant', 'case', 'op', 'sample_ns'])
    for r in rd('rattle-typed.csv'): w.writerow([r['variant'], r['case'], r['op'], r['sample_ns']])

for f in ('METHODS.md', 'env.txt'): shutil.copy(os.path.join(src, f), out)
if os.path.isdir(os.path.join(src, 'second-machine')):
    shutil.copytree(os.path.join(src, 'second-machine'), os.path.join(out, 'second-machine'), dirs_exist_ok=True)
print('sizes', sizes)
