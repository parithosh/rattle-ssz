#!/usr/bin/env bash
# Lighthouse on rattle-ssz, from scratch: client-swap/setup.sh DIR
# Then, in DIR/lighthouse, use cargo as usual, on stable Rust.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "${1:?pass a directory to work in}"
cd "$1"
fetch() { # name, repository, revision
    git init -q "$1"
    git -C "$1" fetch -q --depth 1 "$2" "$3"
    git -C "$1" checkout -q FETCH_HEAD
    git -C "$1" apply "$here/$1.patch"
}
fetch lighthouse https://github.com/sigp/lighthouse 57c2abc13078bf949e4d19df6178a644b064c32c
# The same revision unmodified, for compare/baseline.
git -C lighthouse worktree add -q ../lighthouse-upstream FETCH_HEAD
fetch ssz_types https://github.com/sigp/ssz_types 8955d22edc7633f26fe3b5ac933facb5121d717a
"$here/../tools/package-crate.sh" rattle-ssz
# ethereum_ssz, tree_hash and their derives by name; the code is rattle-ssz's client crate.
cp -r "$here/shims" shims
# milhouse's interface over our lists: three files are milhouse's own.
cp -r "$here/milhouse" milhouse
for f in any_list serde context_deserialize; do
    curl -sSfL "https://raw.githubusercontent.com/sigp/milhouse/d67aabd2a7c405b3c16f4aaff159b137dc5b5e38/src/$f.rs" -o "milhouse/src/$f.rs"
done
cp -r "$here/compare" compare
