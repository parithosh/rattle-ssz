#!/usr/bin/env bash
cd /home/user/workspace/repo/docs/bench-final; touch $HOME/timing.active; taskset -cp 0 $$ >/dev/null
note() { echo "$(date -u +%FT%TZ) $*" >> run.log; }
p() { note "silver pairs $*"; python3 silver/pair.py "$@" 2>> stderr.log && note "silver pairs $1 done" || note "FAILED silver pairs $*"; }
rm -f second-machine/silver-*.raw
p second-machine/silver-blocks.raw 12 fulu-block-live gloas-block-0 gloas-block-2 gloas-block-4 fulu-block-0 fulu-block-2 fulu-block-4
p second-machine/silver-states.raw 8 fulu-state-100k gloas-state-100k fulu-state-sanity gloas-state-sanity
note "runner finished: silver"; rm -f $HOME/timing.active
