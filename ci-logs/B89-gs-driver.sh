#!/bin/sh
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B89-gate
: > ci-logs/gs-B89-summary.log; : > ci-logs/B89-gs-progress.txt
while read s; do
  a=$(date +%T); l1=$(uptime | sed 's/.*averages: //')
  PROJ=swb scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  echo "$s load0=[$l1] rc=$rc" >> ci-logs/B89-gs-progress.txt
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $r" >> ci-logs/gs-B89-summary.log
  cp ci-logs/swarm-p4-$s.log ci-logs/swarm-B89-$s.log 2>/dev/null
done < /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B89-gate/ci-logs/B89-gs-scenarios.txt
echo ALLDONE >> ci-logs/gs-B89-summary.log
echo done > ci-logs/gs-B89-driver.rc
