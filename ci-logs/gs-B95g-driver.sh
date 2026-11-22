#!/bin/sh
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B95g2
: > ci-logs/gs-B95g-summary.log; : > ci-logs/gs-B95g-progress.txt
while read s; do
  a=$(date +%T); l1=$(uptime | sed 's/.*averages: //')
  PROJ=swb scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  echo "$s load0=[$l1] rc=$rc" >> ci-logs/gs-B95g-progress.txt
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $r" >> ci-logs/gs-B95g-summary.log
  cp ci-logs/swarm-p4-$s.log ci-logs/swarm-B95g-$s.log 2>/dev/null
done < /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B95g2/ci-logs/gs-B95g-scenarios.txt
echo ALLDONE >> ci-logs/gs-B95g-summary.log
echo done > ci-logs/gs-B95g-driver.rc
