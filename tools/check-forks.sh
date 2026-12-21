#!/usr/bin/env bash
# Behavior only: check consensus-spec-tests ssz_static BeaconBlock/BeaconState
# fixtures for Electra, Fulu and Gloas through the generated forks constructors.
#   tools/check-forks.sh /path/to/consensus-spec-tests
set -euo pipefail
root=$(realpath "${1:?pass the consensus-spec-tests checkout or tests directory}")
if [ -d "$root/tests" ]; then tests="$root/tests"; else tests="$root"; fi
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/fixtures"

python3 - "$tests" "$work" <<'PY'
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
lines = []
for roots in sorted(tests.glob('*/*/ssz_static/*/*/*/roots.yaml')):
    rel = roots.relative_to(tests).parts
    preset, fork, typ = rel[0], rel[1], rel[3]
    if fork not in ('electra', 'fulu', 'gloas') or typ not in ('BeaconBlock', 'BeaconState'):
        continue
    raw = snappy_raw((roots.parent / 'serialized.ssz_snappy').read_bytes())
    root = re.search(r"root:\s*'?(0x[0-9a-fA-F]+)'?", roots.read_text()).group(1)[2:].lower()
    dest = out / f'fixtures/{len(lines)}.ssz'
    dest.write_bytes(raw)
    lines.append(f'{preset} {fork} {typ} {dest} {root}')
if not lines:
    sys.exit('no fork fixtures found')
(out / 'manifest.txt').write_text('\n'.join(lines) + '\n')
print(len(lines))
PY

cd "$here/src"
strip_contracts() {
    sed 's/^[ ]*ensures {.*};$/;/; /^[ ]*\(ensures\|requires\) {$/,/^[ ]*}$/d; /^#!\[dialect/d; /^[ ]*#\[total\]/d; /^[ ]*ghost /d; /^[ ]*ensures /d; /^[ ]*requires /d; /^[ ]*total_if /d; /^[ ]*panics_only_if /d; /^impl.* core::marker::Model /,/^}/d; /^impl Drop for /,/^}/d; /^[ ]*for "x86-64[^"]*" {$/,/^    }$/d; s/^\(pub(crate) \)\{0,1\}asm fn /\1fn /; /^[ ]*prove! /d; s/ + Drop>/>/g' "$1"
}
strip_contracts merkle.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/merkle.rs"
strip_contracts codec.rt > "$work/codec.rs"
strip_contracts deneb.rt > "$work/deneb.rs"
strip_contracts forks.rt > "$work/forks.rs"
strip_contracts sha256.rt > "$work/sha256.rs"
for m in gindex stream typed defaults json streaming expr views hashing hashing_toy compressed ext; do strip_contracts $m.rt | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/' > "$work/$m.rs"; done
strip_contracts packed/hash.rt > "$work/hash.rs"
for f in deneb electra fulu gloas examples; do strip_contracts structs/$f.rt > "$work/structs_$f.rs"; done
strip_contracts structs.rt | sed -E "s@^pub mod (deneb|electra|fulu|gloas|examples);@#[path = \"$work/structs_\1.rs\"] pub mod \1;@" > "$work/structs.rs"
cp lanes.rs "$work/lanes.rs"
strip_contracts packed.rt | sed "s@^mod hash;@#[path = \"$work/hash.rs\"] mod hash;@" > "$work/packed.rs"
{
    echo '#![feature(portable_simd)]'
    strip_contracts lib.rt | sed -E "s@^(pub )?mod (merkle|codec|deneb|forks|sha256|packed|gindex|stream|typed|defaults|json|streaming|expr|views|hashing|hashing_toy|compressed|ext|structs);@#[path = \"$work/\2.rs\"] \1mod \2;@" | sed '/^#\[cfg(test)\]$/d; /^mod tests;$/d; /^mod vectors;$/d; /^mod [a-z]*_tests;$/d; /^mod preset_files;$/d; /^mod view_names;$/d'
} > "$work/lib.rs"
cat >> "$work/lib.rs" <<EOF

#[cfg(test)]
#[path = "$work/fixtures.rs"]
mod fork_fixtures;
EOF
cat > "$work/fixtures.rs" <<EOF
use super::*;
use std::fs;

fn schema(preset: bool, fork: &str, typ: &str) -> Schema {
    match (fork, typ) {
        ("electra", "BeaconBlock") => forks::electra_beacon_block(preset),
        ("electra", "BeaconState") => forks::electra_beacon_state(preset),
        ("fulu", "BeaconBlock") => forks::fulu_beacon_block(preset),
        ("fulu", "BeaconState") => forks::fulu_beacon_state(preset),
        ("gloas", "BeaconBlock") => forks::gloas_beacon_block(preset),
        ("gloas", "BeaconState") => forks::gloas_beacon_state(preset),
        _ => panic!("unknown {fork} {typ}"),
    }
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
        let schema = schema(preset == "minimal", fork, typ);
        let input = fs::read(path).unwrap();
        let mut expected = [0u8; 32];
        for i in 0..32 {
            expected[i] = u8::from_str_radix(&root_hex[2 * i..2 * i + 2], 16).unwrap();
        }
        let packed = schema.unpack(&input).unwrap_or_else(|e| panic!("unpack {line}: {e:?}"));
        assert_eq!(packed.encode(), input, "encode {line}");
        assert_eq!(packed.hash_tree_root(), expected, "root {line}");
        let value = schema.decode(&input).unwrap_or_else(|e| panic!("decode {line}: {e:?}"));
        assert_eq!(schema.encode(&value).unwrap(), input, "reencode {line}");
        assert_eq!(schema.hash_tree_root(&value).unwrap(), expected, "value root {line}");
        count += 1;
    }
    println!("validated {count} fork fixtures");
}
EOF
rustc --edition 2024 --test --crate-name ssz -C opt-level=2 "$work/lib.rs" -o "$work/check"
"$work/check" fork_fixtures --nocapture --quiet
