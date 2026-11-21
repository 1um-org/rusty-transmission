#!/bin/sh
# resumable: skips scenarios already in progress file; stops starting new ones after 420 s
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B94-gate2
touch scratch/gs-B94-summary.log scratch/gs-B94-progress.txt
t0=$(date +%s)
while read s; do
  grep -q "^$s load0=" scratch/gs-B94-progress.txt && continue
  [ $(( $(date +%s) - t0 )) -gt 100000 ] && { echo PAUSED; exit 0; }
  a=$(date +%T); l1=$(uptime | sed 's/.*averages: //')
  PROJ=swb scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  echo "$s load0=[$l1] rc=$rc" >> scratch/gs-B94-progress.txt
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $r" >> scratch/gs-B94-summary.log
  cp ci-logs/swarm-p4-$s.log scratch/swarm-B94-$s.log 2>/dev/null
done < /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B94-gate2/ci-logs/B89-gs-scenarios.txt
echo ALLDONE >> scratch/gs-B94-summary.log
echo done > scratch/gs-B94-driver.rc
echo FINISHED
