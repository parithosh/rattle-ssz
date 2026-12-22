#!/usr/bin/env python3
"""Negative controls: break one thing at a time in the published tree and record whether the checkers catch it.

Usage: tamper.py COMMIT OUTDIR
Spec cases run tools/check-spec.sh (our specs + the EthLib refinement + translated EthLib) on a scratch copy.
Contract cases run `bazel test --define=processor=avx512 //:ssz_test //bench:deneb` in REPO's
checkout of COMMIT, holding ~/climb/eval.lock, and restore it afterwards. Guard cases run tools/theorems.py.
Each result is one JSON line in OUTDIR/results.jsonl, with the mutation's diff and the checker's own words.
"""
import json, os, re, shutil, subprocess, sys, time, fcntl

commit, out = sys.argv[1], os.path.abspath(sys.argv[2])
os.makedirs(out, exist_ok=True)
# Paths: REPO is a checkout with a warm Bazel cache (contract cases change a file in it and restore it);
# RATTLE the built Rattle; ETHLIB the translated EthLib; CLIMB a folder holding eval.lock.
repo = os.environ.get('REPO', '/home/user/workspace/repo')
rattle = os.environ.get('RATTLE', '/home/user/rattle/rattle')
ethlib = os.environ.get('ETHLIB', '/home/user/climb/ethlib/tree')
home = os.path.dirname(os.environ['CLIMB']) if 'CLIMB' in os.environ else os.path.expanduser('~')

CASES = [
    # id, layer, file, old, new, what it means
    ('S0', 'spec', None, None, None, 'Control: the published tree, unchanged'),
    ('S1', 'spec', 'specs/Lib.antt',
     'decode width bytes = cond (eqb (length bytes) width) (some (of_little_endian bytes)) none',
     'decode width bytes = some (of_little_endian bytes)',
     'Spec stops rejecting inputs of the wrong length'),
    ('S2', 'spec', 'specs/Gindex.antt', 'parent i = i / 2', 'parent i = (i + 1) / 2',
     'Generalized-index parent off by one, so it no longer equals EthLib\'s'),
    ('S3', 'spec', 'refine/Statement.antt',
     'hash_tree_root s v1 ≡ hash_tree_root s v2 → (v1 ≡ v2) ⊎ Sha256Collision\nhash_tree_root_binding_at',
     'hash_tree_root s v1 ≡ hash_tree_root s v2 → (v1 ≡ v2)\nhash_tree_root_binding_at',
     'Headline over-claimed: equal roots imply equal values, dropping the SHA-256 collision case'),
    ('S4', 'spec', 'refine/Statement.antt', '-- ---- a lemma\n',
     '-- ---- a lemma\n\naxiom pub cheat {ℓ} : (A : Type ℓ) → A\n',
     'A new axiom smuggled in: every type has an element, which would prove anything'),
    ('C0', 'contract', None, None, None, 'Control: the published tree, unchanged (AVX-512 build)'),
    ('C1', 'contract', 'src/lib.rt', 'Ok(bytes) => Ok($ty::from_le_bytes(bytes)),',
     'Ok(bytes) => Ok($ty::from_be_bytes(bytes)),',
     'Integer decoder reads big-endian instead of little-endian'),
    ('C2', 'contract', 'src/lib.rt', 'Err(_) => Err(Error::Length),', 'Err(_) => Err(Error::Offset),',
     'Wrong-length input refused with the wrong error kind'),
    ('C3', 'contract', 'src/sha256.rt', '0x428a2f98, 0x71374491', '0x428a2f99, 0x71374491',
     'One bit flipped in SHA-256\'s first round constant'),
    ('C4', 'contract', 'src/sha256.rt', 'asm fn digests16|vpternlogd zmm26 zmm21 zmm22 0xCA,', 'vpternlogd zmm26 zmm21 zmm22 0xE8,',
     'In the fused AVX-512 kernel the benchmark runs (digests16), SHA-256\'s choose function swapped for majority: one byte of one instruction'),
    ('C5', 'contract', 'src/packed/hash.rt', ' && ready[q.left] && ready[q.right]', '',
     'The hash planner no longer checks that a pair\'s children are hashed before it hashes the pair'),
    ('C6', 'contract', 'src/packed/hash.rt',
     '.max(peek(&after, q.right.wrapping_sub(base)));', '.min(peek(&after, q.right.wrapping_sub(base)));',
     'Control: a wrong schedule that hashes pairs too early. Only a hint is wrong, so it must cost time, not roots'),
    ('G1', 'guard', 'specs/Lib.antt', None, None, 'Theorem round_trip deleted from the specs'),
    ('G2', 'guard', 'src/lib.rt',
     'ensures { elim result [ Ok n ↦ (length input.now ≡ $width) × (n ≡',
     'ensures { elim result [ Ok n ↦ (n ≡',
     'Decoder contract weakened: it no longer promises the input had exactly the right length'),
]

# A break counts as caught only if the checker fails for the reason it should: its output must match this.
EXPECT = {'S1': r'NoProofFound: in `rejects`', 'S2': r'Gindex|parent', 'S3': r'hash_tree_root_binding_at',
          'S4': r'AxiomNotAccepted: .*Refine\.Statement\.cheat', 'C1': r'`decode_uint(16|32|64|128)` has goals',
          'C2': r'`decode_fixed` has goals', 'C3': r'`compress` has goals|sha256', 'C4': r'digests16|proofs/WidePairs\.antt', 'C5': r'asks for `marked known\.args\.ready\.now',
          'G1': r'THEOREM gone: specs/Lib\.antt: round_trip',
          'G2': r'THEOREM changed: src/lib\.rt: .*\$decode'}

def tree(dst):
    shutil.rmtree(dst, ignore_errors=True); os.makedirs(dst)
    subprocess.run(f'git -C {repo} archive {commit} | tar -x -C {dst}', shell=True, check=True)

def mutate(root, f, old, new):
    """Replace the first `old`; 'ANCHOR|old' replaces the first `old` after ANCHOR."""
    p = os.path.join(root, f); s = open(p).read()
    start = 0
    if '|' in old:
        anchor, old = old.split('|', 1); start = s.index(anchor)
    i = s.index(old, start)
    open(p, 'w').write(s[:i] + new + s[i + len(old):])

def delete_theorem(root):
    p = os.path.join(root, 'specs/Lib.antt'); s = open(p).read()
    m = re.search(r'^pub round_trip :.*?\n(?=\S)', s, re.S | re.M)
    removed = m.group(0); open(p, 'w').write(s[:m.start()] + s[m.end():])
    return removed

def diff(a, b, f):
    r = subprocess.run(['diff', '-u', os.path.join(a, f), os.path.join(b, f)], capture_output=True, text=True)
    return '\n'.join(l for l in r.stdout.splitlines()[2:] if l.startswith(('+', '-', '@')))[:1500]

def record(case, verdict, caught, excerpt, d='', seconds=0):
    cid, layer, f, _, _, what = case
    if cid in EXPECT and verdict == 'rejected':
        log = open(os.path.join(out, cid + '.log')).read()
        if not re.search(EXPECT[cid], log):
            verdict, caught = 'rejected for another reason', False
    line = dict(id=cid, layer=layer, file=f, what=what, verdict=verdict, caught=caught, expect=EXPECT.get(cid),
                excerpt=excerpt[:1800], diff=d, seconds=round(seconds))
    with open(os.path.join(out, 'results.jsonl'), 'a') as fh: fh.write(json.dumps(line, ensure_ascii=False) + '\n')
    print(cid, verdict, flush=True)

os.makedirs(os.path.join(out, 'tmp'), exist_ok=True)
base = os.path.join(out, 'base'); tree(base)
for case in CASES:
    cid, layer, f, old, new = case[:5]
    work = os.path.join(out, 'work', cid); tree(work)
    d = ''
    if cid == 'G1': removed = delete_theorem(work); d = diff(base, work, f)
    elif f: mutate(work, f, old, new); d = diff(base, work, f)
    t = time.time()
    if layer == 'spec':
        r = subprocess.run(['tools/check-spec.sh', rattle, ethlib], cwd=work, capture_output=True, text=True,
                           env={**os.environ, 'TMPDIR': os.path.join(out, 'tmp')})
        txt = r.stdout + r.stderr; open(os.path.join(out, cid + '.log'), 'w').write(txt)
        summary = (re.findall(r'\d+ libraries checked together: .*', txt) or [''])[-1]
        axioms = sorted(set(re.findall(r'axiom: (\S+)', txt)))
        clean = r.returncode == 0 and ' 0 not, ' in summary and axioms == ['Prim.Axiom.ac', 'Prim.Axiom.lem', 'ml.Base.Choice.eps']
        errs = [l for l in txt.splitlines() if re.search(r'error|rejected|not admitted|axiom', l) and ' 0 rejected' not in l][:12]
        excerpt = summary + '\naxioms: ' + ', '.join(axioms) + '\n' + '\n'.join(re.sub(r'.*/tmp\.[A-Za-z0-9]+/', '', l) for l in errs)
        record(case, 'passed' if clean else 'rejected', not clean if cid != 'S0' else None, excerpt, d, time.time() - t)
    elif layer == 'contract':
        with open(f'{home}/climb/eval.lock', 'w') as lk:
            fcntl.flock(lk, fcntl.LOCK_EX)
            try:
                subprocess.run(['git', '-C', repo, 'checkout', '-q', '-f', '--detach', commit], check=True)
                if f: shutil.copy(os.path.join(work, f), os.path.join(repo, f))
                r = subprocess.run(f'source $HOME/.cargo/env; taskset -c 2-15 bazel test --override_module=rattle={rattle} '
                                   '--jobs=2 --define=processor=avx512 //:ssz_test //bench:deneb', shell=True, cwd=repo,
                                   capture_output=True, text=True, executable='/bin/bash')
            finally:
                subprocess.run(['git', '-C', repo, 'checkout', '-q', '--', '.'])
                # Its server would keep the lock.
                subprocess.run('source $HOME/.cargo/env; bazel shutdown', shell=True, cwd=repo, capture_output=True, executable='/bin/bash')
        txt = r.stdout + r.stderr; open(os.path.join(out, cid + '.log'), 'w').write(txt)
        tests = (re.findall(r'(\d+) passed, (\d+) failed', open(f'{repo}/bazel-testlogs/ssz_test/test.log').read()) or [('?', '?')])[-1] if r.returncode == 0 else None
        lines = txt.splitlines()
        idx = [i for i, l in enumerate(lines) if re.search(r'^(error|ERROR)|does not hold|not proved|cannot prove|failed', l)]
        excerpt = '\n'.join(lines[i] for i in sorted({j for i in idx[:4] for j in range(i, min(i + 6, len(lines)))}))
        if r.returncode == 0: excerpt = f'bazel test passed: {tests[0]} tests passed, {tests[1]} failed'
        record(case, 'passed' if r.returncode == 0 else 'rejected', (r.returncode != 0) if cid not in ('C0', 'C6') else None, excerpt, d, time.time() - t)
    else:
        r = subprocess.run(['python3', f'{repo}/tools/theorems.py', base, work], capture_output=True, text=True)
        txt = r.stdout + r.stderr; open(os.path.join(out, cid + '.log'), 'w').write(txt)
        record(case, 'passed' if r.returncode == 0 else 'rejected', r.returncode != 0, txt.strip()[:1200], d, time.time() - t)
