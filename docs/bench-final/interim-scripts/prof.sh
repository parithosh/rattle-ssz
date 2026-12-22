#!/usr/bin/env bash
# prof.sh NAME BIN DIR CASE [STRUCTS]: cpu-clock profile at 4999 Hz of the final timed batch only, ns/op next to it
n=$1 b=$2 d=$3 c=$4; [ -n "$5" ] && export SSZ_STRUCTS=1; o=/tmp/prof/$n-$c; r=$(jq -r .htr $d/$c-meta.json)
l=$(taskset -c 1 perf record -q -e cpu-clock -F 4999 -o $o.data $b $d $c $r HashTreeRoot 2>/dev/null | grep ns/op); set -- $l
end=$(perf script -i $o.data -F time 2>/dev/null | tail -1 | tr -d ' :'); st=$(awk -v e=$end -v n=$2 -v t=$3 'BEGIN{printf "%.6f",e-n*t/1e9}')
echo "== $n $c: $3 ns per root, $2 roots in the sampled batch"; perf report -i $o.data --time $st,$end --sort symbol --stdio 2>/dev/null | grep -vE '^#|^$' | head -${TOP:-14} | awk -v t=$3 '{p=$1; sub(/%/,"",p); $1=""; printf "%6.2f%% %12.0f ns %s\n",p,p*t/100,$0}'
