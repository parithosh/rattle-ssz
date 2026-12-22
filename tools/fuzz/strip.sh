#!/usr/bin/env bash
# Writes the library with its contracts stripped, as a plain rustc crate, to OUT/src.
#   tools/fuzz/strip.sh OUT
# With SMALL=1, two size thresholds shrink, so that small inputs reach the code for large ones: the copy that `unpack`
# makes above 1 MiB, and the hash planner's windows of 4,096 jobs.
set -euo pipefail
mkdir -p "${1:?output directory}/src/structs" "$1/src/packed"
root=$(realpath "$1"); out=$root/src
cd "$(dirname "$0")/../../src"
# The one definition of the stripping rules is check-host.sh's.
eval "$(sed -n '/^strip_contracts() {$/,/^}$/p' ../tools/check-host.sh)"
strip() { strip_contracts "$1" | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/'; }
for f in *.rt packed/*.rt structs/*.rt; do strip "$f" > "$out/${f%.rt}.rs"; done
cp ./*.rs "$out/"
{ echo '#![feature(portable_simd)]'; cat "$out/lib.rs"; } > "$out/lib.tmp"
mv "$out/lib.tmp" "$out/lib.rs"
cat > "$root/Cargo.toml" <<'TOML'
[package]
name = "ssz"
version = "0.0.0"
edition = "2024"
[lib]
path = "src/lib.rs"
[lints.rust]
warnings = "allow"
[lints.clippy]
all = "allow"
TOML
if [ "${SMALL:-}" = 1 ]; then
    sed -i 's/^const SHARED_LIMIT: usize = 1 << 20;$/const SHARED_LIMIT: usize = 64;/' "$out/packed.rs"
    sed -i 's/^const WINDOW: usize = 4096;$/const WINDOW: usize = 40;/' "$out/packed/hash.rs"
    grep -q 'SHARED_LIMIT: usize = 64' "$out/packed.rs" && grep -q 'WINDOW: usize = 40' "$out/packed/hash.rs"
fi
# Private code that the harnesses reach: both root kernels, the views' field names and the example schemas.
sed 's/pub(crate)/pub/' view_names.rs > "$out/names.rs"
sed -i 's/^pub(crate) fn schema_/pub fn schema_/' "$out/structs/examples.rs"
cat >> "$out/lib.rs" <<'RS'
pub mod names;
pub fn root_with_kernel(packed: &Packed<'_>, wide: bool) -> Root { packed.root_with(wide) }
RS
