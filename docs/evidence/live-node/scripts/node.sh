#!/usr/bin/env bash
# node.sh PHASE SLOT IMPL [NETWORK]: one Lighthouse and its mock execution client, pinned.
# SLOT x = physical cores 0-1 (cpus 0-3), y = cores 2-3 (cpus 4-7), z = cores 4-5 (cpus 8-11). IMPL plain|swap|shadow.
set -euo pipefail
phase=$1 slot=$2 impl=$3 net=${4:-hoodi}
case $slot in x) cpus=0-3 n=1;; y) cpus=4-7 n=2;; z) cpus=8-11 n=3;; esac
# Shadow mode hashes the whole state again at each root, so it gets two more cores.
[ $impl = shadow ] && cpus=$cpus,8-11
case $net in
  hoodi) urls=(https://checkpoint-sync.hoodi.ethpandaops.io https://beaconstate-hoodi.chainsafe.io https://hoodi.checkpoint.sigp.io); g=1742213400
     times="--shanghai-time $g --cancun-time $g --prague-time $((g+2048*384)) --osaka-time $((g+50688*384)) --amsterdam-time $((g+143616*384))";;
  mainnet) urls=(https://mainnet.checkpoint.sigp.io https://sync-mainnet.beaconcha.in https://beaconstate-mainnet.chainsafe.io https://beaconstate.ethstaker.cc)
     times="--shanghai-time 1681338455 --cancun-time 1710338135 --prague-time 1746612311 --osaka-time 1764798551";;
esac
bin=~/bin/lighthouse-swap; [ $impl = plain ] && bin=~/bin/lighthouse-plain; [ $impl = release ] && bin=~/bin/lighthouse-release
d=~/live/$phase-$slot-$impl; mkdir -p "$d/beacon/network"
# A slot keeps its network identity across phases, so the two versions trade it along with the cores.
key=~/live/key-$net-$slot
[ -f "$key" ] && [ ! -f "$d/beacon/network/key" ] && cp "$key" "$d/beacon/network/key"
if [ $impl = shadow ]; then export RATTLE_SSZ=shadow RATTLE_SSZ_LOG=$d/compared.fifo; fi
el=$((8550+n)); http=$((5050+n)); met=$((5150+n)); port=$((9000+100*n))
taskset -c 12-15 ~/bin/lcli mock-el --jwt-output-path "$d/jwt" --listen-port $el $times > "$d/mock.log" 2>&1 &
mock=$! bn= tally=
trap 'kill $mock $bn $tally 2>/dev/null || true; wait' EXIT TERM INT
if [ $impl = shadow ]; then
  [ -p "$d/compared.fifo" ] || mkfifo "$d/compared.fifo"
  taskset -c 12-15 python3 "$(dirname "$0")/tally.py" "$d/compared.fifo" "$d/compared.json" & tally=$!
fi
sleep 2
start() { # a checkpoint provider
taskset -c $cpus $bin --network $net bn --datadir "$d" --execution-jwt "$d/jwt" --execution-endpoint http://127.0.0.1:$el \
  $1 --http --http-port $http --metrics --metrics-port $met --port $port --target-peers ${PEERS:-50} --disable-upnp \
  --debug-level info --logfile-debug-level debug --logfile-max-size 200 --logfile-max-number 3 >> "$d/node.log" 2>&1 &
bn=$!
echo $bn > "$d/pid"
}
if [ -d "$d/beacon/chain_db" ] && [ ! -f "$d/fresh" ]; then start ""; else
  # A provider may refuse a connection: a node that is gone within 40 s starts again with the next one.
  touch "$d/fresh"
  for url in "${urls[@]}" "${urls[@]}"; do
    rm -rf "$d/beacon/chain_db" "$d/beacon/freezer_db" "$d/beacon/blobs_db"
    start "--checkpoint-sync-url $url --checkpoint-sync-url-timeout 600"
    for i in $(seq 40); do sleep 1; kill -0 $bn 2>/dev/null || continue 2; done
    break
  done
  rm "$d/fresh"
fi
( sleep 60; [ -f "$key" ] || cp "$d/beacon/network/key" "$key" ) &
wait $bn; echo "exit $? $(date -u +%FT%TZ)" >> "$d/exits"
