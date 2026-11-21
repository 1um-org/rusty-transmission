#!/bin/sh
# resumable: skips scenarios already in the progress file
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A95-gate2
touch ci-logs/gs-A95g-summary.log ci-logs/A95g-gs-progress.txt
while read s; do
  grep -q "^$s load0=" ci-logs/A95g-gs-progress.txt && continue
  a=$(date +%T); l1=$(uptime | sed 's/.*averages: //')
  PROJ=swg2 scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  echo "$s load0=[$l1] rc=$rc" >> ci-logs/A95g-gs-progress.txt
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $r" >> ci-logs/gs-A95g-summary.log
  cp ci-logs/swarm-p4-$s.log scratch/swarm-A95g-$s.log 2>/dev/null
done < ci-logs/B89-gs-scenarios.txt
echo ALLDONE >> ci-logs/gs-A95g-summary.log
echo done > ci-logs/A95g-gs-driver.rc
echo FINISHED
