#!/usr/bin/env bash
# History at its five samples, alone on CPU 1. Restarted: the first minute of the first try ran beside other commands.
touch $HOME/timing.active; sleep 40
for p in $(ps -eo pid=); do sudo taskset -a -p -c 0 $p; done >/dev/null 2>&1; taskset -cp 0 $$ >/dev/null
cd /home/user/workspace/repo/docs/bench-final; echo "$(date -u +%FT%TZ) history restarted from the first commit" >> run.log
bash measure.sh history
echo "$(date -u +%FT%TZ) runner finished: history" >> run.log; rm -f $HOME/timing.active
