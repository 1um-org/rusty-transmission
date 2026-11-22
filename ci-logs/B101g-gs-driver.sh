#!/bin/sh
cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B101-gate2
mkdir -p scratch
echo "GS start $(date +%T) $(uptime)" >> ci-logs/B101g2-load.txt
: > ci-logs/gs-B101g-summary.log
while read s; do
  a=$(date +%T)
  PROJ=swb scripts/swarm.sh "$s" < /dev/null > /dev/null 2>&1; rc=$?
  b=$(date +%T)
  r=$(grep -h 'RESULT scenario' ci-logs/swarm-p4-$s.log 2>/dev/null | tail -1)
  echo "$a $b rc=$rc $r" >> ci-logs/gs-B101g-summary.log
  cp ci-logs/swarm-p4-$s.log ci-logs/swarm-B101g-$s.log 2>/dev/null
done < ci-logs/B89-gs-scenarios.txt
echo "GS end $(date +%T) $(uptime)" >> ci-logs/B101g2-load.txt
echo ALLDONE >> ci-logs/gs-B101g-summary.log
