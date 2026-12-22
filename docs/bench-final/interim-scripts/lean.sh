#!/usr/bin/env bash
cd /home/user/workspace/repo/docs/bench-final; touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null; sm=second-machine
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
p() { note "pairs $1 $2 rounds: ${*:3}"; python3 silver/pair2.py "$@" 2>> stderr.log && note "pairs done $1" || note "FAILED pairs $1"; }
rm -f $sm/silver-roots.raw $sm/lean-*.raw
R=HashTreeRoot D=Unmarshal E=Marshal
p $sm/silver-roots.raw 12 0ebda3d:$R,0ebda3d-structs:$R,libssz-noavx:$R,silver:Root fulu-block-live gloas-block-0 gloas-block-2 gloas-block-4 fulu-block-0 fulu-block-2 fulu-block-4
p $sm/silver-roots.raw 8 0ebda3d:$D,0ebda3d-structs:$D,libssz-noavx:$D,0ebda3d:$R,0ebda3d-structs:$R,libssz-noavx:$R,silver:LoadRoot,silver:LoadBlsRoot fulu-state-100k gloas-state-100k fulu-state-sanity gloas-state-sanity
note "SILVER-ROOTS-DONE"
p $sm/lean-roots.raw 12 0ebda3d:$R,0ebda3d-structs:$R,bc903aa:$R,bc903aa-structs:$R,libssz-noavx:$R state-mainnet state-minimal block-mainnet electra-block-{0..4} electra-state-0 electra-state-1 gloas-block-{0..4} gloas-state-{0..4} gloas-state-big
for op in $D $E; do
p $sm/lean-codec.raw 12 0ebda3d:$op,0ebda3d-structs:$op,bc903aa:$op,bc903aa-structs:$op,libssz-native:$op,libssz-noavx:$op state-mainnet state-minimal electra-state-0 electra-state-1 gloas-state-0 gloas-state-1 gloas-state-big
done
note "runner finished: lean"; rm -f $HOME/timing.active
