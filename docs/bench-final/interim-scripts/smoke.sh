#!/usr/bin/env bash
# Try the new phases with one sample each into /tmp/smoke, after all timing. Nothing here is a result.
until [[ $(< /home/user/workspace/repo/docs/bench-final/run.log) == *"runner finished: after-root"* ]]; do sleep 5; done
rm -rf /tmp/smoke; mkdir -p /tmp/smoke; cp /home/user/workspace/repo/docs/bench-final/{kinds,pair,summarize}.py /tmp/smoke/
sed -e 's/^samples=10/samples=1/' -e 's/local samples=5/local samples=1/' -e 's/seq 10)/seq 1)/g' -e 's/^    pair \([a-z]*\) [0-9]* /    pair \1 2 /' /home/user/workspace/repo/docs/bench-final/measure.sh > /tmp/smoke/measure.sh
cd /tmp/smoke; ln -sfn $HOME/bins/0ebda3d-avx512 $HOME/bins/main-avx512; ln -sfn $HOME/hist/bin/0ebda3d-portable $HOME/bins/main-portable.new; mkdir -p bins; for f in $HOME/bins/*; do ln -sfn $f bins/; done; ln -sfn $HOME/bins/0ebda3d-avx512 bins/main-avx512; ln -sfn $HOME/hist/bin/0ebda3d-portable bins/main-portable; rm -f $HOME/bins/main-portable.new
OUT=/tmp/smoke BINS=/tmp/smoke/bins VERSION=0ebda3d bash measure.sh rattle typed heldout forks history gloas silver ab > /tmp/smoke/out.log 2>&1; echo "exit $?" >> /tmp/smoke/out.log
python3 summarize.py >> /tmp/smoke/out.log 2>&1; echo SMOKE-DONE >> /tmp/smoke/out.log
