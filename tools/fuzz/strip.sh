#!/usr/bin/env bash
# Writes the library with its contracts stripped, as a plain rustc crate, to OUT/src.
#   tools/fuzz/strip.sh OUT
# With SMALL=1, size thresholds shrink, so that small inputs reach the code for large ones: the copy that `unpack`
# makes above 1 MiB, and the hash planner's windows, parts and order of a large plan's jobs. It also takes the
# way that a build for AVX-512 takes.
set -euo pipefail
mkdir -p "${1:?output directory}/src/structs" "$1/src/packed" "$1/src/cached" "$1/src/borrowed"
root=$(realpath "$1"); out=$root/src
cd "$(dirname "$0")/../../src"
# The one definition of the stripping rules is check-host.sh's.
eval "$(sed -n '/^strip_contracts() {$/,/^}$/p' ../tools/check-host.sh)"
strip() { strip_contracts "$1" | sed 's/std::lang::rust::native::BTreeMap/std::collections::BTreeMap/'; }
for f in *.rt packed/*.rt structs/*.rt cached/*.rt borrowed/*.rt; do strip "$f" > "$out/${f%.rt}.rs"; done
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
    while read file name old new; do
        grep -q "^const $name: usize = $old;$" "$out/$file" || { echo "$file: no $name = $old" >&2; exit 1; }
        sed -i "s/^const $name: usize = $old;$/const $name: usize = $new;/" "$out/$file"
    done <<'TABLE'
packed.rs SHARED_LIMIT 1\ <<\ 20 64
packed/hash.rs WINDOW 4096 40
packed/hash.rs LARGE 1\ <<\ 16 512
packed/hash.rs LEVELS 256 9
packed/hash.rs PART 1\ <<\ 16 64
packed/hash.rs ROWS 4096 3
packed/hash.rs FEW 256 5
cached.rs PART 1\ <<\ 15 8
TABLE
    # And the code for the wide kernels, whose bodies are plain Rust here.
    sed -i 's/^pub(crate) const WIDE: bool = false;$/pub(crate) const WIDE: bool = true;/' "$out/lanes.rs"
fi
# Private code that the harnesses reach: both root kernels, the views' field names and the example schemas.
sed 's/pub(crate)/pub/' view_names.rs > "$out/names.rs"
sed -i 's/^pub(crate) fn schema_/pub fn schema_/' "$out/structs/examples.rs"
# Each borrowed view's getters, in order, for a harness to read every one.
{
    echo '#[macro_export] macro_rules! each_view { ($do:ident) => {'
    for f in deneb electra fulu gloas; do
        awk -v f="$f" '/^impl<.a> View<.a, [A-Za-z0-9]*Fields> \{/ { sub(/.*, /, ""); sub(/>.*/, ""); printf "%s$do!(%s %s", (n++ ? ");\n" : ""), f, $0; next }
            /^    pub fn [a-z0-9_]*\(&self\)/ && !/ to_struct\(/ { sub(/^    pub fn /, ""); sub(/\(.*/, ""); printf " %s", $0 }
            END { print ");" }' "$out/borrowed/$f.rs"
    done
    echo '} }'
} > "$out/getters.rs"
cat >> "$out/lib.rs" <<'RS'
#[macro_use]
pub mod getters;
pub mod names;
pub fn root_with_kernel(packed: &Packed<'_>, wide: bool) -> Root { packed.root_with(wide) }
RS
