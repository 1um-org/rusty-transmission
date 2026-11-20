#!/bin/sh
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/C84-r
: > ci-logs/gs-C84r-summary.log; : > ci-logs/gs-C84r-progress.txt
while read s; do
  a=$(date +%T); l1=$(uptime | sed 's/.*averages: //')
  PROJ=swc scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  echo "$s load0=[$l1] rc=$rc" >> ci-logs/gs-C84r-progress.txt
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $(date +%T) $r" >> ci-logs/gs-C84r-summary.log
  cp ci-logs/swarm-p4-$s.log ci-logs/swarm-C84r-$s.log 2>/dev/null
done < ci-logs/gs-C84r-scenarios.txt
echo ALLDONE >> ci-logs/gs-C84r-summary.log
