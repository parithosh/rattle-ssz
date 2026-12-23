#!/usr/bin/env bash
# The native structs over a custom preset beside dynamic-ssz over the same file: run.sh DYNAMIC_SSZ_CHECKOUT [RUNS [SEED]]
# Needs Go and dynamic-ssz at v1.4.0, whose generator writes the code of its spec tests' types here.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); repo=$(cd "$here/../../.." && pwd)
dz=$(realpath "${1:?pass a checkout of dynamic-ssz}"); t=$dz/tests/spectests
cases=$(mktemp); trap 'rm -f "$cases"' EXIT
"$repo/tools/check-presets.sh" "${2:-200}" "${3:-1}" "$here/whole-bytes.yaml" "$cases"
mkdir -p "$t/presets-check"
python3 - "$here/main.go" "$t/codegen/types.go" "$repo/tools/presets/check/shapes.rs" "$t/presets-check/main.go" <<'PY'
import re, sys
main, types, shapes, out = sys.argv[1:]
have = set(re.findall(r'^type (\w+) struct', open(types).read(), re.M))
forks = ['phase0', 'altair', 'bellatrix', 'capella', 'deneb', 'electra', 'fulu', 'gloas']
table = []
for fork, name in re.findall(r'^        \((\w+), (\w+)(?:, threads)?\)$', open(shapes).read(), re.M):
    # A type of the spec tests has the name of the fork that last changed it; phase0's have none.
    for f in reversed(forks[:forks.index(fork) + 1]):
        go = ('' if f == 'phase0' else f.capitalize()) + name
        if go in have:
            table.append(f'"{fork} {name}": codegen.{go}{{}}')
            break
open(out, 'w').write(open(main).read().replace('map[string]any{TYPES}', 'map[string]any{\n' + ',\n'.join(table) + ',\n}'))
PY
cd "$t"
[ -f codegen/gen_ssz.go ] || bash codegen/generate.sh
go vet ./presets-check
go run ./presets-check "$here/whole-bytes.yaml" "$cases"
MODE=reflection go run ./presets-check "$here/whole-bytes.yaml" "$cases"
