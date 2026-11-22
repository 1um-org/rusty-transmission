#!/bin/bash
# C97-G2 daemon loops (C87 launch form): 100 serial + 30 parallel iterations x 3 binaries, then race 500, close 300.
# Binaries: daemon lib unit tests (8 tests), rw25_daemon (7), rw31e_daemon (6). No SYS_PTRACE.
B=/w/target/linux/debug/build/daemon
BINS="$B/35d976ed00f2969a/out/daemon-35d976ed00f2969a $B/4863aed172b50ea6/out/rw25_daemon-4863aed172b50ea6 $B/81c2e3ac874f2395/out/rw31e_daemon-81c2e3ac874f2395"
L=/w/ci-logs
LOG=$L/hang-C97g2-daemon.log
cd /w/crates/daemon
echo "START $(date -u +%FT%TZ) $(uptime)" > $LOG
one() { # mode run bin
  local t0=$(date +%s) out=/tmp/o.$1.$2.$(basename $3)
  timeout 900 $3 > $out 2>&1; local rc=$?
  local hang=no; [ $rc = 124 ] && hang=YES
  echo "daemon $1 run=$2 bin=$(basename $3 | cut -c1-14) rc=$rc secs=$(( $(date +%s)-t0 )) hang=$hang [$(grep 'test result' $out | head -1)]" >> $LOG
  [ $rc != 0 ] && cp $out $L/hang-C97g2-daemon-fail-$1-$2-$(basename $3 | cut -c1-14).log
  rm -f $out
}
for i in $(seq 1 100); do for b in $BINS; do one serial $i $b; done; done
echo "SERIAL DONE $(date -u +%FT%TZ) $(uptime)" >> $LOG
for i in $(seq 1 30); do for b in $BINS; do one parallel $i $b & done; wait; done
echo "DAEMON DONE $(date -u +%FT%TZ) $(uptime)" >> $LOG
echo "RACE START $(date -u +%FT%TZ) $(uptime)" >> $LOG
RW31E_RACE_ROUNDS=500 timeout 3000 $B/81c2e3ac874f2395/out/rw31e_daemon-81c2e3ac874f2395 rw31e_session_close_racing_sigterm > $L/race-C97g2.log 2>&1; echo "race rc=$?" >> $L/race-C97g2.log
echo "RACE END $(date -u +%FT%TZ) $(uptime)" >> $LOG
echo "CLOSE START $(date -u +%FT%TZ) $(uptime)" >> $LOG
RW31E_CLOSE_ROUNDS=300 timeout 3000 $B/81c2e3ac874f2395/out/rw31e_daemon-81c2e3ac874f2395 rw31e_session_close_always_answers_200 > $L/close-C97g2.log 2>&1; echo "close rc=$?" >> $L/close-C97g2.log
echo "CLOSE END $(date -u +%FT%TZ) $(uptime)" >> $LOG
