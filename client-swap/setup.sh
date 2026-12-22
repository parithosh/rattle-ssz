#!/usr/bin/env bash
# Lighthouse with its SSZ on rattle-ssz, from scratch: client-swap/setup.sh DIR
# Then, in DIR/lighthouse with RUSTC_BOOTSTRAP=rattle_ssz set, use cargo as usual. At run time RATTLE_SSZ picks
# upstream, shadow or swap (the default); see the head of rattle.rs.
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
fetch lighthouse https://github.com/sigp/lighthouse 2ffb26de8fee53ce092ea8ef9dbb6c6bd71b15b7 # v8.4.0-rc.2
fetch ethereum_ssz https://github.com/sigp/ethereum_ssz 974f78f421fbf70cba4e8f84e0fa28c23ad54f34
fetch tree_hash https://github.com/sigp/tree_hash e5ea1875edddf12438506c3751cbb313f9c52d08
cp "$here/rattle.rs" lighthouse/consensus/types/src/rattle.rs
"$here/../tools/package-crate.sh" rattle-ssz
# milhouse's interface over our lists: three files are milhouse's own.
cp -r "$here/milhouse" milhouse
for f in any_list serde context_deserialize; do
    curl -sSfL "https://raw.githubusercontent.com/sigp/milhouse/d67aabd2a7c405b3c16f4aaff159b137dc5b5e38/src/$f.rs" -o "milhouse/src/$f.rs"
done
cp -r "$here/compare" compare
