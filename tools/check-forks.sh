#!/usr/bin/env bash
# Behavior only: check the consensus-spec-tests ssz_static fixtures (v1.7.0) of every container we generate for
# every fork from phase0 to Gloas, both presets, through its native struct (from Deneb on, a state also on four threads
# and through the one that keeps its hashes), through its methods over the preset that the files of consensus-specs give,
# and also through its schema where a
# constructor builds one: the packed record and the generic codec.
# No fixture holds a blinded block, but its root is the full block's: each block and body is blinded, and must have the
# official root and survive its own codec.
#   tools/check-forks.sh /path/to/consensus-spec-tests
set -euo pipefail
root=$(realpath "${1:?pass the consensus-spec-tests checkout or tests directory}")
if [ -d "$root/tests" ]; then tests="$root/tests"; else tests="$root"; fi
here=$(cd "$(dirname "$0")/.." && pwd)
POOL=$here/tools/crate/pool.rs
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/fixtures"

python3 - "$tests" "$work" "$here" <<'PY'
import pathlib, re, sys

def snappy_raw(data):
    i = 0
    size = 0
    shift = 0
    while True:
        b = data[i]
        i += 1
        size |= (b & 0x7f) << shift
        if b < 0x80:
            break
        shift += 7
    out = bytearray()
    while i < len(data):
        tag = data[i]
        i += 1
        kind = tag & 3
        if kind == 0:
            length = tag >> 2
            if length < 60:
                length += 1
            else:
                extra = length - 59
                length = int.from_bytes(data[i:i + extra], 'little') + 1
                i += extra
            out += data[i:i + length]
            i += length
        else:
            if kind == 1:
                length = ((tag >> 2) & 7) + 4
                offset = ((tag >> 5) << 8) | data[i]
                i += 1
            elif kind == 2:
                length = (tag >> 2) + 1
                offset = int.from_bytes(data[i:i + 2], 'little')
                i += 2
            else:
                length = (tag >> 2) + 1
                offset = int.from_bytes(data[i:i + 4], 'little')
                i += 4
            for _ in range(length):
                out.append(out[-offset])
    if len(out) != size:
        raise ValueError(f'snappy size {len(out)} != {size}')
    return bytes(out)

tests = pathlib.Path(sys.argv[1])
out = pathlib.Path(sys.argv[2])
here = pathlib.Path(sys.argv[3])
FORKS = ('deneb', 'phase0', 'altair', 'bellatrix', 'capella', 'electra', 'fulu', 'gloas')
# Each struct's codec, from its signatures: whether it takes the preset, and whether its root can fail.
cases, structs = [], {}
# The types whose schema a preset changes: their methods also take a `Preset`.
over = set()
for fork in FORKS:
    text = (here / f'src/structs/{fork}.rt').read_text()
    for name, body in re.findall(r'^pub struct (\w+)\b(.*?)(?=^pub struct |\Z)', text, re.M | re.S):
        preset = 'pub fn ssz_decode(bytes: &[u8], minimal: bool)' in body
        fallible = re.search(r'pub fn ssz_encode\(&self[^)]*\) -> Result', body) is not None
        structs[fork, name] = (preset, fallible)
        if 'pub fn ssz_decode_with(' in body:
            over.add((fork, name))
    # A fork before Deneb re-exports the types that are Deneb's.
    shared = re.search(r'^pub use super::deneb::\{(.*)\};$', text, re.M)
    shared = shared[1].split(', ') if shared else []
    structs |= {(fork, name): structs['deneb', name] for name in shared}
    over |= {(fork, name) for name in shared if ('deneb', name) in over}
schemas = {(f, n): fn for fn, f, n in re.findall(
    r'^pub fn (\w+)\(minimal: bool\) -> Schema\n    ensures \{ result ≡ (?:Forks|specs)\.([a-z0-9]+)_(\w+) minimal \}', (here / 'src/forks.rt').read_text(), re.M)}
schemas = {k: f'forks::{fn}' for k, fn in schemas.items()}
schemas |= {('deneb', 'SignedBeaconBlock'): 'deneb::block', ('deneb', 'BeaconBlock'): 'deneb::message', ('deneb', 'BeaconState'): 'deneb::state'}
# A shared type's schema is Deneb's.
schemas |= {k: schemas['deneb', k[1]] for k in structs if k not in schemas}
# Gloas also has fixtures of bare progressive lists. They have no struct: each is the schema of a container's field.
FIELDS = {'AggregationBits': 'Attestation.aggregation_bits', 'Attestations': 'BeaconBlockBody.attestations',
          'AttesterSlashings': 'BeaconBlockBody.attester_slashings', 'AttestingIndices': 'IndexedAttestation.attesting_indices',
          'BLSToExecutionChanges': 'BeaconBlockBody.bls_to_execution_changes', 'BlobKZGCommitments': 'ExecutionPayloadBid.blob_kzg_commitments',
          'BuilderDepositRequests': 'ExecutionRequests.builder_deposits', 'BuilderExitRequests': 'ExecutionRequests.builder_exits',
          'CellsBitList': 'PartialDataColumnPartsMetadata.available', 'ConsolidationRequests': 'ExecutionRequests.consolidations',
          'DataColumn': 'DataColumnSidecar.column', 'Deposits': 'BeaconBlockBody.deposits', 'KZGProofs': 'DataColumnSidecar.kzg_proofs',
          'PayloadAttestations': 'BeaconBlockBody.payload_attestations', 'ProposerSlashings': 'BeaconBlockBody.proposer_slashings',
          'Transactions': 'ExecutionPayload.transactions', 'VoluntaryExits': 'BeaconBlockBody.voluntary_exits',
          'WithdrawalRequests': 'ExecutionRequests.withdrawals', 'Withdrawals': 'ExecutionPayload.withdrawals'}
names = dict((n, f.split(', ')) for f, n in re.findall(r'^-- (.*)\nabbrev pub gloas_(\w+?)(?:Fields)? :', (here / 'specs/Forks.antt').read_text(), re.M))
lists = {}
for typ, path in FIELDS.items():
    holder, field = path.split('.')
    lists['gloas', typ] = f"field({schemas['gloas', holder]}(minimal), {names[holder].index(field)})"
lines, seen = [], set()
for case in sorted(tests.glob('*/*/ssz_static/*/*/*/serialized.ssz_snappy')):
    rel = case.relative_to(tests).parts
    preset, fork, typ = rel[0], rel[1], rel[3]
    if (fork, typ) not in structs and (fork, typ) not in lists:
        continue
    seen.add((fork, typ))
    raw = snappy_raw(case.read_bytes())
    # Gloas has cases that a decoder must refuse: a progressive list one item past its limit.
    if (case.parent / 'roots.yaml').exists():
        root = re.search(r"root:\s*'?(0x[0-9a-fA-F]+)'?", (case.parent / 'roots.yaml').read_text()).group(1)[2:].lower()
    else:
        assert 'valid: false' in (case.parent / 'meta.yaml').read_text(), case
        root = 'invalid'
    dest = out / f'fixtures/{len(lines)}.ssz'
    dest.write_bytes(raw)
    # The participation flags of a state, as numbers: what its JSON has to say.
    if typ == 'BeaconState' and fork not in ('phase0', 'gloas') and root != 'invalid':
        flags = re.findall(r'^(?:previous|current)_epoch_participation: \[(.*)\]$', (case.parent / 'value.yaml').read_text(), re.M)
        assert len(flags) == 2, case
        pathlib.Path(f'{dest}.flags').write_text('\n'.join(flags) + '\n')
    lines.append(f'{preset} {fork} {typ} {dest} {root}')
if not lines:
    sys.exit('no fork fixtures found')
(out / 'manifest.txt').write_text('\n'.join(lines) + '\n')
print(len(lines), 'fixtures,', sum(l.endswith(' invalid') for l in lines), 'of them invalid, of', len(seen), 'types')
# The borrowed views of each fork's containers: each fixture is checked in place too, and read back as its struct.
views = {fork: set(re.findall(r"^pub type (\w+)View<'a>", (here / f'src/borrowed/{fork}.rt').read_text(), re.M)) for fork in FORKS}
arms, refusals = [], []
for fork, name in sorted(seen & set(structs)):
    p, fallible = structs[fork, name]
    m, u = ('minimal' if p else ''), ('.unwrap()' if fallible else '')
    # The forks before Deneb have no state that keeps its hashes.
    # The state that keeps its hashes: decoded, encoded and rooted twice, the second time from what it kept.
    cached = f'''
            let mut c = cached::{fork}::BeaconState::ssz_decode(input, minimal).unwrap_or_else(|e| panic!("cached decode {{line}}: {{e:?}}"));
            assert_eq!(c.ssz_encode(minimal).unwrap(), input, "cached encode {{line}}");
            assert_eq!(c.root(minimal).unwrap(), expected, "cached look {{line}}");
            assert_eq!(c.hash_tree_root(minimal).unwrap(), expected, "cached root {{line}}");
            assert_eq!(c.root(minimal).unwrap(), expected, "cached again {{line}}");
            assert_eq!(v.hash_tree_root_threads(minimal, 4).unwrap(), expected, "threaded root {{line}}");''' if name == 'BeaconState' and (here / f'src/cached/{fork}.rt').exists() else ''
    view = name in views[fork] or fork in ('phase0', 'altair', 'bellatrix', 'capella')
    check = (f'''
            let w = borrowed::{fork}::{name}View::check(input, minimal).unwrap_or_else(|e| panic!("view check {{line}}: {{e:?}}"));
            assert!(w.as_bytes() == input && w.to_struct() == v, "view {{line}}");
            assert_eq!(w.hash_tree_root(), expected, "view root {{line}}");''' if view else '')
    if (fork, 'Blinded' + name) in structs:
        check += f'''
            blinded::{fork}::{name.removeprefix("Signed").removeprefix("Beacon").lower() if name != "SignedBeaconBlock" else "signed"}(&v, minimal, expected, line);'''
    if (fork, name) in over:
        # Over the preset that the files of consensus-specs give.
        check += f'''
            let p = file_preset(minimal);
            assert!(structs::{fork}::{name}::ssz_decode_with(input, p).unwrap() == v, "preset decode {{line}}");
            assert!(v.ssz_encode_with(p).unwrap() == input, "preset encode {{line}}");
            assert_eq!(v.hash_tree_root_with(p).unwrap(), expected, "preset root {{line}}");'''
        if cached:
            check += '''
            assert_eq!(v.hash_tree_root_threads_with(p, 4).unwrap(), expected, "threaded preset root {line}");'''
    arms.append(f'''        ("{fork}", "{name}") => {{
            let v = structs::{fork}::{name}::ssz_decode(input{", " + m if p else ""}).unwrap_or_else(|e| panic!("struct decode {{line}}: {{e:?}}"));
            assert_eq!(v.ssz_encode({m}){u}, input, "struct encode {{line}}");
            assert_eq!(v.hash_tree_root({m}){u}, expected, "struct root {{line}}");{cached}{check}
        }}''')
    refused = [f'structs::{fork}::{name}::ssz_decode(input{", " + m if p else ""}).is_err()']
    refused += [f'structs::{fork}::{name}::ssz_decode_with(input, file_preset(minimal)).is_err()'] if (fork, name) in over else []
    refused += [f'borrowed::{fork}::{name}View::check(input, minimal).is_err()'] if view else []
    refused += [f'cached::{fork}::BeaconState::ssz_decode(input, minimal).is_err()'] if cached else []
    refusals.append(f'        ("{fork}", "{name}") => assert!({" && ".join(refused)}, "accepted {{line}}"),')
(out / 'refusal_arms.rs').write_text('match (fork, typ) {\n' + '\n'.join(refusals) + '\n        _ => assert!(schema(minimal, fork, typ).is_some(), "unknown {fork} {typ}"),\n}\n')
(out / 'structs_arms.rs').write_text('match (fork, typ) {\n' + '\n'.join(arms) + '\n        _ => assert!(schema(minimal, fork, typ).is_some(), "unknown {fork} {typ}"),\n}\n')
(out / 'schema_arms.rs').write_text('match (fork, typ) {\n' + ''.join(
    f'    ("{f}", "{n}") => Some({lists.get((f, n)) or schemas[f, n] + "(minimal)"}),\n' for f, n in sorted(seen)) + '    _ => None,\n}\n')
PY

cd "$here/src"
strip_contracts() {
    sed 's/^[ ]*ensures {.*};$/;/; /^[ ]*\(ensures\|requires\) {$/,/^[ ]*}$/d; /^#!\[dialect/d; /^[ ]*#\[total\]/d; /^[ ]*#\[partial\]/d; /^[ ]*#\[never_panics\]/d; s/use pool::Pool;/use crate::pool::Pool;/; s/use std::algebra::/use crate::pool::algebra::/; /^[ ]*ghost /d; /^[ ]*ensures /d; /^[ ]*requires /d; /^[ ]*total_if /d; /^[ ]*panics_only_if /d; /^impl.* core::marker::Model /,/^}/d; /^impl\(<[^>]*>\)\{0,1\} Drop for /,/^}/d; /^#\[keyed_by(/d; /^[ ]*for "x86-64[^"]*" {$/,/^    }$/d; s/^\(pub(crate) \)\{0,1\}asm fn /\1fn /; /^[ ]*prove! /d; s/ + Drop>/>/g' "$1"
}
strip_contracts merkle.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/merkle.rs"
strip_contracts codec.rt > "$work/codec.rs"
strip_contracts deneb.rt > "$work/deneb.rs"
strip_contracts forks.rt > "$work/forks.rs"
strip_contracts sha256.rt > "$work/sha256.rs"
for m in preset gindex paths stream typed defaults json streaming expr tags views chunked chunked_toy recursive overlap flat hashing hashing_toy flow_toy compressed ext; do strip_contracts $m.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/$m.rs"; done
strip_contracts packed/hash.rt > "$work/hash.rs"
for f in phase0 altair bellatrix capella deneb electra fulu gloas examples widths flow; do strip_contracts structs/$f.rt > "$work/structs_$f.rs"; done
for f in phase0 altair bellatrix capella deneb electra fulu gloas; do strip_contracts borrowed/$f.rt | sed '/^#\[keyed_by(/d' > "$work/borrowed_$f.rs"; done
strip_contracts borrowed.rt | sed '/^#\[keyed_by(/d' | sed -E "s@^pub mod (phase0|altair|bellatrix|capella|deneb|electra|fulu|gloas);@#[path = \"$work/borrowed_\1.rs\"] pub mod \1;@" > "$work/borrowed.rs"
strip_contracts structs.rt | sed -E "s@^(pub|pub\(crate\)) mod (phase0|altair|bellatrix|capella|deneb|electra|fulu|gloas|examples|widths|flow);@#[path = \"$work/structs_\2.rs\"] \1 mod \2;@" > "$work/structs.rs"
cp lanes.rs "$work/lanes.rs"
for f in cached/*.rt; do strip_contracts $f > "$work/cached_$(basename $f .rt).rs"; done
strip_contracts cached.rt | sed -E "s@^(pub(\(crate\))?) mod ([a-z]+);@#[path = \"$work/cached_\3.rs\"] \1 mod \3;@" > "$work/cached.rs"
strip_contracts packed.rt | sed "s@^mod hash;@#[path = \"$work/hash.rs\"] mod hash;@" > "$work/packed.rs"
{
    echo '#![feature(portable_simd)]'
    echo "#[path = \"$POOL\"] mod pool;"
    strip_contracts lib.rt | sed -E "s@^(pub )?mod (merkle|codec|deneb|forks|sha256|packed|preset|gindex|paths|stream|typed|defaults|json|streaming|expr|tags|views|chunked|chunked_toy|recursive|overlap|flat|hashing|hashing_toy|flow_toy|compressed|ext|structs|cached|borrowed);@#[path = \"$work/\2.rs\"] \1mod \2;@" | sed '/^#\[cfg(test)\]$/d; /^mod tests;$/d; /^mod vectors;$/d; /^mod [a-z]*_tests;$/d; /^mod preset_files;$/d; /^mod view_names;$/d'
} > "$work/lib.rs"
cat >> "$work/lib.rs" <<EOF

#[cfg(test)]
#[path = "$work/fixtures.rs"]
mod fork_fixtures;
EOF
cat > "$work/fixtures.rs" <<EOF
use super::*;
use std::fs;

/// The schema of a container's field.
fn field(schema: Schema, i: usize) -> Schema {
    match schema {
        Schema::Container(mut fields) => fields.swap_remove(i),
        Schema::Progressive(inner, _) => field(*inner, i),
        _ => panic!("no container"),
    }
}

fn schema(minimal: bool, fork: &str, typ: &str) -> Option<Schema> {
    include!("$work/schema_arms.rs")
}

/// The preset that consensus-specs' own files give, all forks' in one table.
fn file_preset(minimal: bool) -> &'static preset::Preset {
    static KNOWN: [std::sync::OnceLock<preset::Preset>; 2] = [const { std::sync::OnceLock::new() }; 2];
    KNOWN[minimal as usize].get_or_init(|| {
        let mut constants = Vec::new();
        for fork in ["phase0", "altair", "bellatrix", "capella", "deneb", "electra", "fulu", "gloas"] {
            let text = fs::read(format!("$here/tools/presets/{}/{fork}.yaml", if minimal { "minimal" } else { "mainnet" })).unwrap();
            assert_eq!(expr::load_preset(&text, &mut constants), 0);
        }
        preset::Preset::from_constants(&constants).unwrap()
    })
}

fn check_struct(minimal: bool, fork: &str, typ: &str, input: &[u8], expected: [u8; 32], line: &str) {
    include!("$work/structs_arms.rs")
}

fn check_refused(minimal: bool, fork: &str, typ: &str, input: &[u8], line: &str) {
    include!("$work/refusal_arms.rs");
    let schema = schema(minimal, fork, typ).unwrap();
    assert!(schema.unpack(input).is_err() && schema.decode(input).is_err(), "schema accepted {line}");
}

/// A state from Altair to Fulu under `participation_as_numbers`: the same bytes and root, the official numbers in its
/// JSON, and a view that carries them to Gloas.
fn check_flags(shipped: &Schema, bytes: &Value, input: &[u8], expected: [u8; 32], flags: &str, line: &str) {
    let schema = forks::participation_as_numbers(shipped);
    let value = schema.decode(input).unwrap();
    assert_eq!(schema.encode(&value).unwrap(), input, "flags encode {line}");
    assert_eq!(schema.hash_tree_root(&value).unwrap(), expected, "flags root {line}");
    assert_eq!(schema.unpack(input).unwrap().hash_tree_root(), expected, "flags packed root {line}");
    let doc = schema.to_json(&value).unwrap();
    assert!(schema.from_json(&doc).unwrap() == value, "flags read back {line}");
    let (Json::Object(members), Json::Object(plain)) = (&doc, shipped.to_json(bytes).unwrap()) else { panic!("no object") };
    let mut official = flags.lines();
    for (i, member) in members.iter().enumerate() {
        if i != 15 && i != 16 {
            assert!(*member == plain[i], "field {i} {line}");
            continue;
        }
        let numbers = official.next().unwrap().split(", ").filter(|n| !n.is_empty());
        assert!(*member == Json::Array(numbers.map(|n| Json::Text(n.as_bytes().to_vec())).collect()), "flags JSON {line}");
    }
    let names = |n: usize| {
        views::Names::Fields((0..n).map(|i| (format!("f{i}").into_bytes(), views::Names::Leaf)).collect())
    };
    let Schema::Container(fields) = &schema else { panic!("no container") };
    let gloas = Schema::Container((15..17).map(|i| field(forks::gloas_beacon_state(false), i)).collect());
    let wanted = views::Names::Fields((15..17).map(|i| (format!("f{i}").into_bytes(), views::Names::Leaf)).collect());
    let carried = views::reencode_view(&schema, &names(fields.len()), input, &gloas, &wanted).unwrap();
    let Value::Sequence(kept) = gloas.decode(&carried).unwrap() else { panic!("no sequence") };
    let Value::Sequence(all) = &value else { panic!("no sequence") };
    assert!(kept[..] == all[15..17], "flags to Gloas {line}");
    assert!(views::reencode_view(shipped, &names(fields.len()), input, &gloas, &wanted).is_err() || kept.iter().all(|k| *k == Value::Sequence(vec![])));
}

#[test]
fn fork_fixtures() {
    let manifest = fs::read_to_string("$work/manifest.txt").unwrap();
    let mut count = 0;
    for line in manifest.lines() {
        let mut it = line.split_whitespace();
        let preset = it.next().unwrap();
        let fork = it.next().unwrap();
        let typ = it.next().unwrap();
        let path = it.next().unwrap();
        let root_hex = it.next().unwrap();
        let input = fs::read(path).unwrap();
        if root_hex == "invalid" {
            check_refused(preset == "minimal", fork, typ, &input, line);
            count += 1;
            continue;
        }
        let mut expected = [0u8; 32];
        for i in 0..32 {
            expected[i] = u8::from_str_radix(&root_hex[2 * i..2 * i + 2], 16).unwrap();
        }
        let minimal = preset == "minimal";
        check_struct(minimal, fork, typ, &input, expected, line);
        count += 1;
        let Some(schema) = schema(minimal, fork, typ) else { continue };
        let packed = schema.unpack(&input).unwrap_or_else(|e| panic!("unpack {line}: {e:?}"));
        assert_eq!(packed.encode(), input, "encode {line}");
        assert_eq!(packed.hash_tree_root(), expected, "root {line}");
        let value = schema.decode(&input).unwrap_or_else(|e| panic!("decode {line}: {e:?}"));
        assert_eq!(schema.encode(&value).unwrap(), input, "reencode {line}");
        assert_eq!(schema.hash_tree_root(&value).unwrap(), expected, "value root {line}");
        if typ == "BeaconState" && !matches!(fork, "phase0" | "gloas") {
            check_flags(&schema, &value, &input, expected, &fs::read_to_string(format!("{path}.flags")).unwrap(), line);
        }
    }
    println!("validated {count} fork fixtures");
}
EOF
cat >> "$work/fixtures.rs" <<'EOF'

/// Blinded blocks, from full ones.
mod blinded {
    macro_rules! blind {
        ($fork:ident, $payload:expr $(, $requests:ident)?) => { pub mod $fork {
            use crate::{Schema, Value, structs::$fork::*, borrowed::$fork::*};

            fn header(p: &ExecutionPayload, minimal: bool) -> ExecutionPayloadHeader {
                let schema: Schema = $payload(minimal);
                let value = schema.decode(&p.ssz_encode(minimal).unwrap()).unwrap();
                let (Schema::Container(fields), Value::Sequence(items)) = (&schema, &value) else { panic!("payload shape") };
                let root = |i: usize| fields[i].hash_tree_root(&items[i]).unwrap();
                ExecutionPayloadHeader {
                    parent_hash: p.parent_hash, fee_recipient: p.fee_recipient, state_root: p.state_root, receipts_root: p.receipts_root,
                    logs_bloom: p.logs_bloom, prev_randao: p.prev_randao, block_number: p.block_number, gas_limit: p.gas_limit,
                    gas_used: p.gas_used, timestamp: p.timestamp, extra_data: p.extra_data.clone(), base_fee_per_gas: p.base_fee_per_gas,
                    block_hash: p.block_hash, transactions_root: root(13), withdrawals_root: root(14),
                    blob_gas_used: p.blob_gas_used, excess_blob_gas: p.excess_blob_gas,
                }
            }

            fn blind_body(b: &BeaconBlockBody, minimal: bool) -> BlindedBeaconBlockBody {
                BlindedBeaconBlockBody {
                    randao_reveal: b.randao_reveal, eth1_data: b.eth1_data, graffiti: b.graffiti,
                    proposer_slashings: b.proposer_slashings.clone(), attester_slashings: b.attester_slashings.clone(),
                    attestations: b.attestations.clone(), deposits: b.deposits.clone(), voluntary_exits: b.voluntary_exits.clone(),
                    sync_aggregate: b.sync_aggregate.clone(), execution_payload_header: header(&b.execution_payload, minimal),
                    bls_to_execution_changes: b.bls_to_execution_changes.clone(), blob_kzg_commitments: b.blob_kzg_commitments.clone(),
                    $($requests: b.$requests.clone(),)?
                }
            }

            fn blind(b: &BeaconBlock, minimal: bool) -> BlindedBeaconBlock {
                BlindedBeaconBlock { slot: b.slot, proposer_index: b.proposer_index, parent_root: b.parent_root, state_root: b.state_root,
                    body: blind_body(&b.body, minimal) }
            }

            macro_rules! same {
                ($blinded:expr, $ty:ident, $view:ident, $minimal:expr, $expected:expr, $line:expr) => {{
                    let b = $blinded;
                    assert_eq!(b.hash_tree_root($minimal).unwrap(), $expected, "blinded root {}", $line);
                    let bytes = b.ssz_encode($minimal).unwrap();
                    assert_eq!($ty::ssz_decode(&bytes, $minimal).unwrap(), b, "blinded codec {}", $line);
                    let w = $view::check(&bytes, $minimal).unwrap();
                    assert!(w.to_struct() == b && w.hash_tree_root() == $expected, "blinded view {}", $line);
                }};
            }

            pub fn blockbody(b: &BeaconBlockBody, minimal: bool, expected: [u8; 32], line: &str) {
                same!(blind_body(b, minimal), BlindedBeaconBlockBody, BlindedBeaconBlockBodyView, minimal, expected, line);
            }

            pub fn block(b: &BeaconBlock, minimal: bool, expected: [u8; 32], line: &str) {
                same!(blind(b, minimal), BlindedBeaconBlock, BlindedBeaconBlockView, minimal, expected, line);
            }

            pub fn signed(b: &SignedBeaconBlock, minimal: bool, expected: [u8; 32], line: &str) {
                same!(SignedBlindedBeaconBlock { message: blind(&b.message, minimal), signature: b.signature },
                    SignedBlindedBeaconBlock, SignedBlindedBeaconBlockView, minimal, expected, line);
            }
        } };
    }

    /// Deneb's payload schema, inside its block's.
    fn deneb_payload(minimal: bool) -> crate::Schema {
        let crate::Schema::Container(mut block) = crate::deneb::message(minimal) else { panic!("block shape") };
        let crate::Schema::Container(mut body) = block.swap_remove(4) else { panic!("body shape") };
        body.swap_remove(9)
    }

    blind!(deneb, super::deneb_payload);
    blind!(electra, crate::forks::electra_execution_payload, execution_requests);
    blind!(fulu, crate::forks::fulu_execution_payload, execution_requests);
}
EOF
rustc --edition 2024 --test --crate-name ssz -C opt-level=2 "$work/lib.rs" -o "$work/check"
"$work/check" fork_fixtures --nocapture --quiet
