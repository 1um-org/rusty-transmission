#!/bin/bash
# in container (root, SYS_PTRACE). Runs lib loops, daemon loops, race. Logs to /logs (= C87-gate/ci-logs).
B=/w/target/linux/debug/build
LIBBIN=$B/libtransmission/492f3d6a9331dbd2/out/libtransmission-492f3d6a9331dbd2
DBIN=$B/daemon/35d976ed00f2969a/out/daemon-35d976ed00f2969a
R25=$B/daemon/4863aed172b50ea6/out/rw25_daemon-4863aed172b50ea6
R31=$B/daemon/81c2e3ac874f2395/out/rw31e_daemon-81c2e3ac874f2395
B89=$B/daemon/0fe060e00a37d537/out/bug89_daemon-0fe060e00a37d537
STOPF=/w/STOP-rw13a

# run_one SERIES MODE I STALL BIN [args...] ; sets RC, HANG
run_one() {
  local S=$1 M=$2 I=$3 STALL=$4; shift 4
  local OUT=/logs/hang-B95g-$S.log
  local t0=$(date +%s) last=0 stall=0 t=0
  "$@" > /tmp/run.log 2>&1 & local pid=$!
  while kill -0 $pid 2>/dev/null && [ $t -lt 1500 ]; do
    sleep 5; t=$((t+5)); local sz=$(stat -c %s /tmp/run.log)
    if [ "$sz" != "$last" ]; then last=$sz; stall=0; else stall=$((stall+5)); fi
    [ $stall -ge $STALL ] && break
  done
  HANG=no
  if kill -0 $pid 2>/dev/null; then
    HANG=yes
    local L=/logs/hang-B95g-$S-fail-$M-$I
    { echo "== gdb test binary $pid"; gdb -p $pid -batch -ex 'thread apply all bt 30' 2>&1
      for c in $(pgrep -f 'transmission[-_]daemon'); do echo "== gdb child $c: $(tr '\0' ' ' </proc/$c/cmdline)"; gdb -p $c -batch -ex 'thread apply all bt 30' 2>&1; done
      for p in $pid $(pgrep -f 'transmission[-_]daemon'); do echo "== /proc/$p tasks"; for tk in /proc/$p/task/*; do echo "-- $tk"; cat $tk/stat; grep -E 'Name|State|SigBlk|SigCgt' $tk/status; done; done
    } > $L-stacks.log 2>&1
    cp /tmp/run.log $L-run.log
    echo "$S $M run=$I HANG t=$t stall=$stall" >> $OUT
    kill -9 $pid $(pgrep -f 'transmission[-_]daemon') 2>/dev/null; wait $pid 2>/dev/null
    RC=hang
    if grep -q rw13a $L-stacks.log || grep -E '^test .*rw13a' /tmp/run.log | grep -vqE '\.\.\. (ok|FAILED|ignored)'; then
      echo "RW13A-NORESULT-HANG $S $M run=$I" >> $OUT; touch $STOPF
    fi
    return
  fi
  wait $pid; RC=$?
  echo "$S $M run=$I rc=$RC secs=$(( $(date +%s)-t0 )) hang=no [$(grep 'test result' /tmp/run.log | tr '\n' ' ')]" >> $OUT
  if [ $RC -ne 0 ]; then
    cp /tmp/run.log /logs/hang-B95g-$S-fail-$M-$I.log
    echo "   FAILED: $(grep -E '^test .* FAILED' /tmp/run.log | tr '\n' ';')" >> $OUT
    grep -E 'panicked|did not answer' /tmp/run.log | head -5 >> $OUT
  fi
}

lib_loop() { # MODE FROM TO
  cd /w/crates/libtransmission
  unset RUST_TEST_THREADS; [ "$1" = serial ] && export RUST_TEST_THREADS=1
  for i in $(seq $2 $3); do
    [ -e $STOPF ] && return
    run_one lib $1 $i 300 $LIBBIN rw10 rw13a
  done
}
daemon_loop() { # MODE THREADS FROM TO
  cd /w/crates/daemon
  export RUST_TEST_THREADS=$2
  for i in $(seq $3 $4); do
    for b in "$DBIN" "$R25" "$R31" "$B89"; do
      [ -e $STOPF ] && return
      run_one daemon $1 $i 120 $b
      [ "$HANG" = yes ] && echo "   (hung binary: $(basename $b))" >> /logs/hang-B95g-daemon.log
    done
  done
}

rm -f $STOPF
echo "START $(date -u +%FT%TZ) $(uptime)" | tee -a /logs/hang-B95g-lib.log >> /logs/hang-B95g-daemon.log
lib_loop serial 1 60
lib_loop parallel 1 30
echo "LIB DONE $(date -u +%FT%TZ) $(uptime)" >> /logs/hang-B95g-lib.log
[ -e $STOPF ] && exit 0
daemon_loop serial 1 1 100
daemon_loop parallel 4 1 30
echo "DAEMON DONE $(date -u +%FT%TZ) $(uptime)" >> /logs/hang-B95g-daemon.log
[ -e $STOPF ] && exit 0
cd /w/crates/daemon
echo "RACE START $(date -u +%FT%TZ) $(uptime)" > /logs/race-B95g.log
unset RUST_TEST_THREADS
RW31E_RACE_ROUNDS=500 $R31 rw31e_session_close_racing_sigterm --nocapture >> /logs/race-B95g.log 2>&1
echo "RACE rc=$? END $(date -u +%FT%TZ) $(uptime)" >> /logs/race-B95g.log
RW31E_CLOSE_ROUNDS=300 $R31 rw31e_session_close_always_answers_200 --nocapture > /logs/close-B95g.log 2>&1
echo "CLOSE rc=$? END $(date -u +%FT%TZ) $(uptime)" >> /logs/close-B95g.log
echo ALLDONE > /w/.b95g-alldone
