#!/usr/bin/env python3
"""Negative controls: break one thing at a time in the published tree and record whether the checkers catch it.

Usage: tamper.py COMMIT OUTDIR
Spec cases run tools/check-spec.sh (our specs + the EthLib refinement + translated EthLib) on a scratch copy.
Contract cases run Bazel with --define=processor=avx512, each on its own scratch copy: the controls
`bazel test //:ssz_test //bench:deneb`, and the planted bugs `bazel build //bench:deneb` alone, whose verdict needs the
theorem of //:ssz, the step that has to refuse them. Guard cases run tools/theorems.py.
JOBS contract cases run at a time (default 1; a proof takes up to 23 GB and 6 GB of disk, and the controls run two at
once), and ONLY=C1,C7 runs just those cases.
Each result is one JSON line in OUTDIR/results.jsonl, with the mutation's diff and the checker's own words.
"""
import json, os, re, shutil, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

commit, out = sys.argv[1], os.path.abspath(sys.argv[2])
os.makedirs(out, exist_ok=True)
# Paths: REPO is a checkout that has COMMIT; RATTLE the built Rattle; ETHLIB the translated EthLib;
# DISK_CACHE Bazel's cache of finished steps, so that the standard library is proved once for all cases.
repo = os.environ.get('REPO', '/home/user/workspace/repo')
rattle = os.environ.get('RATTLE', '/home/user/rattle/rattle')
ethlib = os.environ.get('ETHLIB', '/home/user/climb/ethlib/tree')
cache = os.environ.get('DISK_CACHE', os.path.expanduser('~/.cache/tamper-bazel'))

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
    ('C7', 'contract', 'src/borrowed.rt', 'macro_rules! leaf_view|                self.bytes\n', '                self.bytes.split_at(0).0\n',
     '`as_bytes` of a borrowed byte vector, byte list, bit vector or bit list returns an empty slice'),
    ('C8', 'contract', 'src/borrowed.rt', "At<'a> for View<'a, F>|View { bytes, minimal, fields", 'View { bytes, minimal: true, fields',
     'A container view that an accessor returns always takes the minimal preset'),
    ('C9', 'contract', 'src/cached.rt', 'fn read_list<|    List::ssz_decode(bytes, limit)\n',
     '    match List::ssz_decode(bytes, limit) {\n'
     '        Ok(it) => { let n = it.len(); let v = it.to_vec(); return Ok(List::from_slice(&v, n).unwrap()); }\n'
     '        Err(e) => return Err(e),\n'
     '    }\n',
     'Each list of a decoded cached state gets its own length as its limit, so that every push is refused'),
    ('C10', 'contract', 'src/cached/deneb.rt', 'eth1_data_votes: self.eth1_data_votes.clone(),',
     'eth1_data_votes: List::from_slice(&self.eth1_data_votes.to_vec(), self.eth1_data_votes.len()).unwrap(),',
     'A cached Deneb state\'s `clone` shrinks the limit of its deposit votes to their number'),
    ('C11', 'contract', 'src/cached/threads.rt', 'pair(crown(left, low, depth - 1), crown(right, low, depth - 1))',
     'pair(crown(right, low, depth - 1), crown(left, low, depth - 1))',
     'Hashing on several threads joins the roots of two parts in the wrong order'),
    ('C12', 'contract', 'src/structs/widths.rt', 'fn sync_committee_bits_width(&self) -> usize { Preset|1 + (Preset::sync_committee_size(self) - 1) / 8',
     'Preset::sync_committee_size(self) / 8',
     'A bit vector\'s width rounds down: right for mainnet and the minimal preset, whose sync committees fill whole bytes'),
    ('C13', 'contract', 'src/structs/fulu.rt', 'let lim14 = preset.epochs_per_slashings_vector();', 'let lim14 = preset.slots_per_historical_root();',
     'A decoded Fulu state counts its slashings by another name: the two numbers are equal in mainnet and in the minimal preset'),
    ('C14', 'contract', 'src/lib.rt', 'fn cuts<|if next < at || next - at > tail.len()', 'if next <= at || next - at > tail.len()',
     'A header read refuses an offset equal to the one before it, which an empty field gives'),
    ('C15', 'contract', 'src/lib.rt', 'fn cuts<|if starts[0] != head', 'if starts[0] > head',
     'A header read accepts a first offset short of the header\'s end'),
    ('C16', 'contract', 'src/structs/fulu.rt', 'fn read_at<P: Sizes>(bytes: &[u8], preset: P) -> Result<BeaconBlockBody, Error>|[o3, o4, ', '[o4, o3, ',
     'A decoded Fulu block body takes its offsets of proposer and attester slashings in the wrong order'),
    ('G1', 'guard', 'specs/Lib.antt', None, None, 'Theorem round_trip deleted from the specs'),
    ('G2', 'guard', 'src/lib.rt',
     'ensures { elim result [ Ok n ↦ (length input.now ≡ $width) × (n ≡',
     'ensures { elim result [ Ok n ↦ (n ≡',
     'Decoder contract weakened: it no longer promises the input had exactly the right length'),
]

# These have to pass.
CONTROLS = {'S0', 'C0', 'C6'}

# A break counts as caught only if the checker fails for the reason it should: its output must match this.
EXPECT = {'S1': r'NoProofFound: in `rejects`', 'S2': r'in `parent`: expected type `E\.gindex_parent i ≡ G\.parent i`', 'S3': r'hash_tree_root_binding_at',
          'S4': r'AxiomNotAccepted: .*Refine\.Statement\.cheat', 'C1': r'`decode_uint(16|32|64|128)` has goals',
          'C2': r'`decode_fixed` has goals', 'C3': r'`(sha256-)?compress` has goals', 'C4': r'digests16|proofs/WidePairs\.antt', 'C5': r'asks for `marked known\.args\.ready\.now',
          'C7': r'`borrowed-impl-(Bytes|ByteList|BitVector|BitList)-a-S-L-as_bytes` has goals',
          'C8': r'`borrowed-impl-At-a-for-View-a-F-at` has goals',
          'C9': r'cached-read_list-returns-in-Ok-goal', 'C10': r'cached-deneb-impl-Clone-for-BeaconState-clone-returns-goal',
          'C11': r'whether `known\.pair\.result` is `crown known\.args\.low known\.args\.depth',
          'C14': r'absurd \(grind \(\(r table\)\.0, at, way\.if-next-at\.is\)\)',
          'C15': r'let first : get_or os 0 0 ≡ known\.args\.head = grind', 'C16': r'expected\) and the other has `known\.[\w.]*front_offset-o3\.result\.0` \(found',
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

def contract(root, cid, control):
    """Bazel's exit code and words on the copy at `root`, with a server and an output base of its own."""
    own = os.path.join(out, 'bazel', cid)
    bazel = f'source $HOME/.cargo/env; bazel --output_base={own}'
    # Validations prove again what no program or test here rests on, so only the unchanged tree has them.
    what = ('test --jobs=2' if control else 'build --jobs=1') + (' --norun_validations' if cid != 'C0' else '')
    targets = '//:ssz_test //bench:deneb' if control else '//bench:deneb'
    r = subprocess.run(f'{bazel} {what} --disk_cache={cache} --override_module=rattle={rattle} --define=processor=avx512 {targets}',
                       shell=True, cwd=root, capture_output=True, text=True, executable='/bin/bash')
    log = f'{root}/bazel-testlogs/ssz_test/test.log'
    tests = (re.findall(r'(\d+) passed, (\d+) failed', open(log).read()) or [('?', '?')])[-1] if control and r.returncode == 0 else None
    subprocess.run(f'{bazel} shutdown; chmod -R u+w {own}; rm -rf {own}', shell=True, cwd=root, capture_output=True, executable='/bin/bash')
    return r.returncode, r.stdout + r.stderr, tests

def run(case):
    cid, layer, f, old, new = case[:5]
    control = cid in CONTROLS
    work = os.path.join(out, 'work', cid); tree(work)
    d = ''
    if cid == 'G1': delete_theorem(work); d = diff(base, work, f)
    elif f: mutate(work, f, old, new); d = diff(base, work, f)
    t = time.time()
    if layer == 'spec':
        r = subprocess.run(['tools/check-spec.sh', rattle, ethlib], cwd=work, capture_output=True, text=True,
                           env={**os.environ, 'JOBS': str(os.cpu_count()), 'TMPDIR': os.path.join(out, 'tmp')})
        txt = r.stdout + r.stderr; open(os.path.join(out, cid + '.log'), 'w').write(txt)
        summary = (re.findall(r'\d+ libraries checked together: .*', txt) or [''])[-1]
        axioms = sorted(set(re.findall(r'axiom: (\S+)', txt)))
        clean = r.returncode == 0 and ' 0 not, ' in summary and axioms == ['Prim.Axiom.ac', 'Prim.Axiom.lem', 'ml.Base.Choice.eps']
        errs = [l for l in txt.splitlines() if re.search(r'error|rejected|not admitted|axiom', l) and ' 0 rejected' not in l][:12]
        excerpt = summary + '\naxioms: ' + ', '.join(axioms) + '\n' + '\n'.join(re.sub(r'.*/tmp\.[A-Za-z0-9]+/', '', l) for l in errs)
        record(case, 'passed' if clean else 'rejected', None if control else not clean, excerpt, d, time.time() - t)
    elif layer == 'contract':
        code, txt, tests = contract(work, cid, control)
        open(os.path.join(out, cid + '.log'), 'w').write(txt)
        lines = txt.splitlines()
        idx = [i for i, l in enumerate(lines) if re.search(r'^(error|ERROR)|does not hold|not proved|cannot prove|failed', l)]
        excerpt = '\n'.join(lines[i] for i in sorted({j for i in idx[:4] for j in range(i, min(i + 6, len(lines)))}))
        if code == 0: excerpt = f'bazel test passed: {tests[0]} tests passed, {tests[1]} failed' if tests else 'bazel build passed'
        record(case, 'passed' if code == 0 else 'rejected', None if control else code != 0, excerpt, d, time.time() - t)
    else:
        r = subprocess.run(['python3', f'{base}/tools/theorems.py', base, work], capture_output=True, text=True)
        txt = r.stdout + r.stderr; open(os.path.join(out, cid + '.log'), 'w').write(txt)
        record(case, 'passed' if r.returncode == 0 else 'rejected', r.returncode != 0, txt.strip()[:1200], d, time.time() - t)
    shutil.rmtree(work)

only = os.environ.get('ONLY')
cases = [c for c in CASES if not only or c[0] in only.split(',')]
for case in cases:
    if case[1] != 'contract': run(case)
with ThreadPoolExecutor(int(os.environ.get('JOBS', 1))) as pool:
    list(pool.map(run, [c for c in cases if c[1] == 'contract']))

# In the order of CASES, whichever ended first.
results = os.path.join(out, 'results.jsonl'); order = [c[0] for c in CASES]
lines = sorted(open(results).read().splitlines(), key=lambda l: order.index(json.loads(l)['id']))
open(results, 'w').write('\n'.join(lines) + '\n')
for name in ('base', 'work', 'tmp', 'bazel'): shutil.rmtree(os.path.join(out, name), ignore_errors=True)
