#!/bin/bash
# A106 cell gate hang loops (A114-G4): the C100 standard set (60 serial + 30 parallel = 90 runs, same split as
# docs/audit/batches/C100/hang-loop.sh, which is reused for the resolve_bin form) PLUS the A106 tests (close path,
# timers, hk46 fixture, the nine tr_torrentNew-off-session-thread modules of J1-run-plan.md section 3), each 6 serial + 3 parallel.
# Runs INSIDE the Linux dev container; no ptrace. A run over its timeout is a hang: output tail saved, then SIGKILL only.
# Env: HL_OUT (default /tmp/hl-out), HL_TIMEOUT (per run, default 900), HL_ONLY (space list of ids).
# Spec: id | crate | filter | selector | serial runs | parallel runs | extra env
set -u
OUT=${HL_OUT:-/tmp/hl-out}
TMO=${HL_TIMEOUT:-900}
mkdir -p "$OUT"
SUMMARY=$OUT/summary.txt
RUNSLOG=$OUT/runs.log
: > "$RUNSLOG"

SPECS=(
  "rw31f_t11|libtransmission|t11_cross_thread_arms_each_wake_the_sleeping_loop|--lib|2|1|"
  "rw31f_golden|libtransmission|rw31f_golden --skip t11_cross_thread_arms_each_wake_the_sleeping_loop|--lib|8|4|"
  "timer_test_rw31|libtransmission|RW31_|--lib|7|3|"
  "port02c_timer_regress|libtransmission|port02c_timer_regress|--lib|5|3|"
  "rw31c_bridge_io|libtransmission|rw31c_bridge_io|--lib|5|3|"
  "rw31c_peer_io|libtransmission|rw31c_peer_io|--lib|5|3|"
  "rw31d_conn_core|libtransmission|rw31d_conn_core|--lib|5|3|"
  "rw13a|libtransmission|rw13a|--lib|10|5|"
  "rw31e_daemon|daemon||--test rw31e_daemon|5|3|"
  "close_http|daemon|rw31e_session_close_always_answers_200|--test rw31e_daemon|4|1|RW31E_CLOSE_ROUNDS=50"
  "w22|libtransmission|rw31d_session_close_reply_is_flushed_before_the_server_is_freed|--lib|4|1|"
  "a106_bug99|libtransmission|tests::bug99|--lib|6|3|"
  "a106_bug100|libtransmission|tests::bug100_regress|--lib|6|3|"
  "a106_bug102|libtransmission|tests::bug102_regress|--lib|6|3|"
  "a106_bug102b|libtransmission|tests::bug102b_regress|--lib|6|3|"
  "a106_bug109|libtransmission|tests::bug109_regress|--lib|6|3|"
  "a106_bug112|libtransmission|tests::bug112_regress|--lib|6|3|"
  "a106_bug95|libtransmission|tests::bug95_regress|--lib|6|3|"
  "a106_bug98|libtransmission|tests::bug98|--lib|6|3|"
  "a106_bug103|libtransmission|tests::bug103_regress|--lib|6|3|"
  "a106_timer_test|libtransmission|tests::timer_test::|--lib|6|3|"
  "a106_hk46|libtransmission|tests::hk46_regress|--lib|6|3|"
  "s4_bug54|libtransmission|tests::bug54_regress|--lib|6|3|"
  "s4_c30_tor|libtransmission|tests::c30_tor_regress|--lib|6|3|"
  "s4_resume_test|libtransmission|tests::resume_test::|--lib|6|3|"
  "s4_rw15c|libtransmission|tests::rw15b_regress::rw15c_regress::|--lib|6|3|"
  "s4_phase6|libtransmission|tests::phase6_regress|--lib|6|3|"
  "s4_rw22|libtransmission|tests::rw22_regress|--lib|6|3|"
  "s4_uns18|libtransmission|tests::uns18_regress|--lib|6|3|"
  "s4_rs07b|libtransmission|tests::rs07b_|--lib|6|3|"
  "s4_bug85|libtransmission|tests::bug85_regress|--lib|6|3|"
)

resolve_bin() { # crate selector -> executable of the NAMED test target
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

# one run: id mode n -> writes $OUT/run-<id>-<mode>-<n>.rc ; hang => rc file holds 'hang'
run_one() {
  local id=$1 mode=$2 n=$3 t0 el pid rc cur
  cur=$OUT/cur-$id-$mode-$n.log
  t0=$(date +%s)
  ( [ -n "$XENV" ] && export "$XENV"; cd "/w/crates/$CRATE" || exit 97
    exec setsid "$BIN" $FILTER ) > "$cur" 2>&1 &
  pid=$!
  el=0
  while kill -0 "$pid" 2>/dev/null && [ "$el" -lt "$TMO" ]; do sleep 1; el=$((el + 1)); done
  if kill -0 "$pid" 2>/dev/null; then
    tail -n 200 "$cur" > "$OUT/hang-$id-$mode-$n.tail.txt"
    kill -KILL -- "-$pid" 2>/dev/null; kill -KILL "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
    echo hang > "$OUT/run-$id-$mode-$n.rc"
    echo "$id $mode run=$n HANG elapsed=$el" >> "$RUNSLOG"
    return
  fi
  wait "$pid"; rc=$?
  el=$(( $(date +%s) - t0 ))
  echo "$rc" > "$OUT/run-$id-$mode-$n.rc"
  echo "$id $mode run=$n rc=$rc elapsed=$el [$(grep 'test result' "$cur" | tr '\n' ' ')]" >> "$RUNSLOG"
  # a run with rc 0 must have run at least one test
  if [ "$rc" -eq 0 ] && ! grep -qE 'test result: ok\. [1-9][0-9]* passed' "$cur"; then
    echo "$id $mode run=$n rc0-but-zero-tests" >> "$RUNSLOG"; echo zerotests > "$OUT/run-$id-$mode-$n.rc"
  fi
  [ "$rc" -ne 0 ] && cp "$cur" "$OUT/fail-$id-$mode-$n.log"
  rm -f "$cur"
}

overall=0
{
  echo "hang-loop-a106 start $(date -u +%FT%TZ) uptime: $(uptime)"
  echo "per-run timeout ${TMO}s; id | serial | parallel | pass | fail | hang | failures"
} > "$SUMMARY"

for spec in "${SPECS[@]}"; do
  IFS='|' read -r ID CRATE FILTER SEL SER PAR XENV <<< "$spec"
  if [ -n "${HL_ONLY:-}" ]; then case " $HL_ONLY " in *" $ID "*) ;; *) continue ;; esac; fi
  BIN=$(resolve_bin "$CRATE" "$SEL")
  if [ -z "$BIN" ] || [ ! -x "$BIN" ]; then
    echo "$ID | $SER | $PAR | 0 | 0 | 0 | no test binary resolved" >> "$SUMMARY"; overall=1; continue
  fi
  for n in $(seq 1 "$SER"); do run_one "$ID" serial "$n"; done
  for n in $(seq 1 "$PAR"); do run_one "$ID" parallel "$n" & done
  wait
  pass=0; fail=0; hang=0; rcs=""
  for f in "$OUT"/run-$ID-*.rc; do
    v=$(cat "$f"); b=${f##*/}
    case $v in
      0) pass=$((pass + 1)) ;;
      hang) hang=$((hang + 1)); rcs="$rcs $b:hang" ;;
      *) fail=$((fail + 1)); rcs="$rcs $b:$v" ;;
    esac
  done
  echo "$ID | $SER | $PAR | $pass | $fail | $hang |${rcs:- none}" >> "$SUMMARY"
  [ $((fail + hang)) -ne 0 ] && overall=1
done

echo "hang-loop-a106 end $(date -u +%FT%TZ) overall_rc=$overall uptime: $(uptime)" >> "$SUMMARY"
cat "$SUMMARY"
exit $overall
