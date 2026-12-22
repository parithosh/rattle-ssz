#!/usr/bin/env bash
# Times the given measure.sh phases. ~/timing.active exists while it runs; the keep-alive plugin holds its lease that long.
out=/home/user/workspace/repo/docs/bench-final
touch $HOME/timing.active
taskset -cp 0 $$ >/dev/null
bash $out/measure.sh "$@"
echo "$(date -u +%FT%TZ) runner finished: $*" >> $out/run.log
rm -f $HOME/timing.active
