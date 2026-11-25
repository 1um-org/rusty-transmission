#!/bin/bash
# C100 daemon loops (C87 launch form, from ci-logs/C97g2-loops.sh): 100 serial + 30 parallel iterations x 3 daemon test
# binaries, then race 500, close 300, then W22 50/50. Runs INSIDE the Linux dev container (same docker run form as
# hang-loop.sh, bash /w/docs/audit/batches/C100/loops.sh). The three binaries (daemon lib unit tests, rw25_daemon,
# rw31e_daemon) are resolved at run time from /w/target/linux; build first. No SYS_PTRACE. Env: TAG (default C104c).
TAG=${TAG:-C104c}
L=/w/ci-logs
LOG=$L/hang-$TAG-daemon.log
cd /w/crates/daemon || exit 97
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/w/target/linux}
resolve_bin_c() { # crate selector -> path of the test executable of the NAMED target (cargo reuses the existing build)
  # Selects the compiler-artifact line whose target is the requested test (or the crate's lib) with profile test:true.
  # Never "last executable": for --test X cargo also lists the crate's bin (e.g. transmission-daemon). Guard exits 2.
  local crate=$1 sel=$2 want kindre json line exe base
  case "$sel" in
    "--lib") want=${crate//-/_}; kindre='"kind":\["lib"' ;;
    "--test "*) want=${sel#--test }; kindre='"kind":\["test"\]' ;;
    *) echo "resolve_bin: unsupported selector '$sel'" >&2; exit 2 ;;
  esac
  # shellcheck disable=SC2086
  json=$(cargo test -p "$crate" $sel --no-run --message-format=json 2>/dev/null)
  line=$(printf '%s\n' "$json" | grep '"reason":"compiler-artifact"' | grep '"profile":{[^}]*"test":true' \
    | grep -E "$kindre" | grep -E "\"manifest_path\":\"[^\"]*/crates/$crate/Cargo.toml\"" | grep '"executable":"' | tail -1)
  exe=$(printf '%s\n' "$line" | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/')
  base=$(basename "${exe:-none}")
  case "$base" in "$want"*) ;; *) echo "resolve_bin: resolved '$exe' does not match target '$want' (crate $crate, selector $sel)" >&2; exit 2 ;; esac
  printf '%s\n' "$exe"
}
resolve_bin() { resolve_bin_c daemon "$1"; }
B1=$(resolve_bin --lib); B2=$(resolve_bin "--test rw25_daemon"); B3=$(resolve_bin "--test rw31e_daemon")
for x in "$B1" "$B2" "$B3"; do [ -n "$x" ] && [ -x "$x" ] || { echo "binary not resolved (build first): '$x'" > "$LOG"; exit 1; }; done
BINS="$B1 $B2 $B3"
echo "START $(date -u +%FT%TZ) $(uptime) bins: $BINS" > $LOG
: > $LOG.fail   # HK-51: failed/hung runs are recorded here (parallel runs are subshells); the script exits 1 if non-empty
one() { # mode run bin
  local t0=$(date +%s) out=/tmp/o.$1.$2.$(basename $3)
  timeout 900 $3 > $out 2>&1; local rc=$?
  local hang=no; [ $rc = 124 ] && hang=YES
  echo "daemon $1 run=$2 bin=$(basename $3 | cut -c1-14) rc=$rc secs=$(( $(date +%s)-t0 )) hang=$hang [$(grep 'test result' $out | head -1)]" >> $LOG
  [ $rc != 0 ] && { echo "$1 $2 $(basename $3) rc=$rc" >> $LOG.fail; cp $out $L/hang-$TAG-daemon-fail-$1-$2-$(basename $3 | cut -c1-14).log; }
  rm -f $out
}
for i in $(seq 1 100); do for b in $BINS; do one serial $i $b; done; done
echo "SERIAL DONE $(date -u +%FT%TZ) $(uptime)" >> $LOG
for i in $(seq 1 30); do for b in $BINS; do one parallel $i $b & done; wait; done
echo "DAEMON DONE $(date -u +%FT%TZ) $(uptime)" >> $LOG
echo "RACE START $(date -u +%FT%TZ) $(uptime)" >> $LOG
RW31E_RACE_ROUNDS=500 timeout 3000 $B3 rw31e_session_close_racing_sigterm > $L/race-$TAG.log 2>&1; rc=$?; echo "race rc=$rc" >> $L/race-$TAG.log; [ $rc != 0 ] && echo "race rc=$rc" >> $LOG.fail
echo "RACE END $(date -u +%FT%TZ) $(uptime)" >> $LOG
echo "CLOSE START $(date -u +%FT%TZ) $(uptime)" >> $LOG
RW31E_CLOSE_ROUNDS=300 timeout 3000 $B3 rw31e_session_close_always_answers_200 > $L/close-$TAG.log 2>&1; rc=$?; echo "close rc=$rc" >> $L/close-$TAG.log; [ $rc != 0 ] && echo "close rc=$rc" >> $LOG.fail
echo "CLOSE END $(date -u +%FT%TZ) $(uptime)" >> $LOG
echo "W22 START $(date -u +%FT%TZ) $(uptime)" >> $LOG
cd /w || exit 97
RW31D_CLOSE_ROUNDS=50 timeout 3000 cargo test -p libtransmission --lib rw31d_session_close_reply_is_flushed_before_the_server_is_freed -- --test-threads=1 > $L/w22-$TAG.log 2>&1; rc=$?; echo "w22 rc=$rc" > $L/w22-$TAG.log.rc; [ $rc != 0 ] && echo "w22 rc=$rc" >> $LOG.fail
echo "W22 END $(date -u +%FT%TZ) $(uptime)" >> $LOG
[ -s $LOG.fail ] && { echo "FAILED runs: $(wc -l < $LOG.fail) (see $LOG.fail)" >&2; exit 1; }
exit 0
