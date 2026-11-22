#!/bin/bash
# HK-41 repeat (part a C104-H41a, part b C108-H41b): copy of hk42-repeat.sh with SPECS for the HK-41 coalesce test
# ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations; hk41_alone: the test alone, --exact; hk41_module: the
# whole ev_loop_unit module, parallel test threads. Part b: hk41b_set = the five tests changed by part b (L6, T6, T7, T8, T9;
# libtest name filters, parallel threads, TR_TEST_DEADLINE_SCALE unset so the calibration is the one tested), hk41b_all = the
# whole rw31f lib set (100+ tests in parallel threads: the load). Every run appends the `rw31f k=<k>` line it printed to
# hk41-k.txt and the result line of each changed test to hk41b-lines.txt; the summary ends with counts per test and per k. Every run appends the test's result line to hk41-lines.txt and every
# "HK-41: wakes never coalesced" panic line to hk41-nocoalesce.txt; the summary ends with ok/FAILED/no-coalesce counts.
# Part c (C108-H41c): hk41c_pair = ev_loop_wakes_at_most_one_per_poll_return and T8 together (parallel threads, --nocapture,
# env unset); result lines to hk41c-lines.txt, the "T8:" and "wakes-per-poll:" lines to hk41c-values.txt.
# Part d (C108-H41d): hk41d_alone = the rewritten coalesce test (held loop, exact bound 0 wakes) alone, --exact, 300 runs.
# RW-31f hang loops, reduced stack form (D-10302 under D-19029 (4), D-19052 (c); design RW-31f sec. 5).
# Runs INSIDE the Linux dev container. No ptrace, no SYS_PTRACE, no gdb. A run that exceeds its timeout is a hang:
# per thread of the test process group the script saves /proc/<pid>/task/<tid>/{comm,status,wchan,syscall,stack}
# where readable (unreadable ones are listed), plus test name, elapsed time and the last 200 output lines; then SIGKILL
# (only SIGKILL is ever sent) and the loop goes on. A hang stops the landing (D-19029 (5): an rw13a no-result hang is
# flagged RW13A-NORESULT-HANG in the summary).
#
# Usage (COORD's gate worker; build first with scripts/dev.sh cargo test -p libtransmission -p daemon --no-run):
#   docker run --rm --name swc-hl-<n> -v <worktree>:/w -v rusty-transmission-cargo-registry:/cargo -w /w \
#     --user "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup \
#     -e CARGO_TARGET_DIR=/w/target/linux -e HL_OUT=/w/ci-logs/hang-<tag> \
#     rusty-transmission/dev:latest bash /w/docs/audit/batches/C100/hang-loop.sh
#   foreground (Bash timeout 600000 per wait), or add -d (drop --rm) and `docker wait swc-hl-<n>`, then
#   `docker logs swc-hl-<n>`, `docker rm swc-hl-<n>`. Exit code = 0 only when no run failed or hung.
# Environment: HL_OUT (output dir, default /tmp/hl-out), HL_TIMEOUT (seconds per run, default 900),
#   HL_ONLY (space list of test ids to run), HL_RUNS (if set, runs per test, overrides the split),
#   HL_INCLUDE_IGNORED=1 (pass --include-ignored), HL_CLOSE_ROUNDS (RW31E_CLOSE_ROUNDS for close-http, default 50).
# Output in HL_OUT: summary.txt (per test runs/pass/fail/hang, rc), runs.log (one line per run),
#   hang-<id>-<n>/ (proc dump per pid/tid, unreadable.txt, meta.txt, output-tail.txt), fail-<id>-<n>.log (full output).
#
# Split of the 90 runs (design RW-31f sec. 5; one row per test group):
#   rw31f goldens 15 (rw31f_t11 3 + rw31f_golden rest 12), timer_test RW31_* 10, port02c_timer_regress 8,
#   rw31c_bridge_io 8, rw31c_peer_io 8, rw31d_conn_core 8, rw13a 15, rw31e_daemon 8, close_http 5, w22 5.   Total 90.
# Filters are lib-test name substrings (module paths tests::rw31f_golden::{loop_cases,thread_cases,ev_loop_unit}::...,
# tests::timer_test::..., tests::port02c_timer_regress::...). A filter may carry extra libtest args (--skip).

set -u
OUT=${HL_OUT:-/tmp/hl-out}
TMO=${HL_TIMEOUT:-900}
mkdir -p "$OUT"
SUMMARY=$OUT/summary.txt
RUNSLOG=$OUT/runs.log
: > "$RUNSLOG"
CUR=/tmp/hl-run.$$.log

# id | crate | filter (empty = whole binary) | selector (--lib or --test NAME) | runs | extra env
SPECS=(
  "hk41_alone|libtransmission|tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations --exact|--lib|200|"
  "hk41_module|libtransmission|rw31f_golden::ev_loop_unit|--lib|100|"
  "hk41b_set|libtransmission|l6_loopexit_from_another t6_timer_started t7_watch_added t8_repeating t9_queue_from_another|--lib|300|"
  "hk41b_all|libtransmission|rw31f|--lib|40|"
  "hk41c_pair|libtransmission|ev_loop_wakes_at_most_one_per_poll_return t8_repeating --nocapture|--lib|300|"
  "hk41d_alone|libtransmission|tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations --exact|--lib|300|"
)

resolve_bin() { # crate selector -> path of the test executable of the NAMED target (cargo reuses the existing build)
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

capture() { # pgid id n elapsed -> dump dir
  local pg=$1 id=$2 n=$3 el=$4 d=$OUT/hang-$2-$3
  mkdir -p "$d"
  {
    echo "test: $id (crate $CRATE, filter '$FILTER', binary $BIN)"
    echo "run: $n"
    echo "elapsed_s: $el (timeout $TMO)"
    echo "captured: $(date -u +%FT%TZ)"
    echo "user: $(id -u) caps: $(grep CapEff /proc/self/status)"
  } > "$d/meta.txt"
  tail -n 200 "$CUR" > "$d/output-tail.txt" 2>/dev/null
  : > "$d/unreadable.txt"
  local st pid tid f
  for st in /proc/[0-9]*/stat; do
    pid=${st#/proc/}; pid=${pid%/stat}
    # field 5 of stat is the process group (comm may hold spaces: cut after the last ')')
    [ "$(sed 's/.*) //' "$st" 2>/dev/null | cut -d' ' -f4)" = "$pg" ] || continue
    for tid in /proc/$pid/task/*; do
      tid=${tid##*/}
      local td=$d/pid$pid-tid$tid
      mkdir -p "$td"
      for f in comm status wchan syscall stack; do
        if cat "/proc/$pid/task/$tid/$f" > "$td/$f" 2>"$td/$f.err"; then
          rm -f "$td/$f.err"
        else
          echo "pid $pid tid $tid $f: $(cat "$td/$f.err" 2>/dev/null)" >> "$d/unreadable.txt"
          rm -f "$td/$f" "$td/$f.err"
        fi
      done
    done
    echo "pid $pid cmdline: $(tr '\0' ' ' < /proc/$pid/cmdline 2>/dev/null)" >> "$d/meta.txt"
  done
}

run_one() { # n -> sets RC (0 ok, >0 fail rc, 'hang')
  local n=$1 t0 el pid
  t0=$(date +%s)
  # setsid: the test and its children (daemon tests spawn transmission-daemon) share one process group
  # shellcheck disable=SC2086
  ( [ -n "$XENV" ] && export "$XENV"; cd "/w/crates/$CRATE" || exit 97
    exec setsid "$BIN" $FILTER $INCL ) > "$CUR" 2>&1 &
  pid=$!
  el=0
  while kill -0 "$pid" 2>/dev/null && [ "$el" -lt "$TMO" ]; do
    sleep 1; el=$((el + 1))
  done
  if kill -0 "$pid" 2>/dev/null; then
    capture "$pid" "$ID" "$n" "$el"
    kill -KILL -- "-$pid" 2>/dev/null; kill -KILL "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
    RC=hang
    echo "$ID run=$n HANG elapsed=$el dump=hang-$ID-$n" >> "$RUNSLOG"
    if [ "$ID" = rw13a ] || grep -E '^test .*rw13a' "$CUR" | grep -vqE '\.\.\. (ok|FAILED|ignored)'; then
      echo "RW13A-NORESULT-HANG $ID run=$n" >> "$SUMMARY.flags"
    fi
    return
  fi
  wait "$pid"; RC=$?
  grep -E '^test .*ev_loop_waker_coalesces_cross_thread_activations \.\.\. ' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41-lines.txt"
  grep -o 'rw31f k=[0-9]* (env [0-9]*, overshoot [0-9]* ms)' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41-k.txt"
  grep -E '^test .*(l6_loopexit_from_another|t6_timer_started|t7_watch_added|t8_repeating|t9_queue_from_another)[a-z0-9_]* \.\.\. ' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41b-lines.txt"
  grep 'HK-41: wakes never coalesced' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41-nocoalesce.txt"
  grep -E '^test .*(ev_loop_wakes_at_most_one_per_poll_return|t8_repeating_timer_does_not_drift) \.\.\. ' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41c-lines.txt"
  grep -oE 'T8: .*|wakes-per-poll: .*' "$CUR" | sed "s/^/$ID run=$n /" >> "$OUT/hk41c-values.txt"
  el=$(( $(date +%s) - t0 ))
  echo "$ID run=$n rc=$RC elapsed=$el [$(grep 'test result' "$CUR" | tr '\n' ' ')]" >> "$RUNSLOG"
  [ "$RC" -ne 0 ] && cp "$CUR" "$OUT/fail-$ID-$n.log"
  return 0
}

: > "$SUMMARY.flags"
overall=0
{
  echo "hang-loop start $(date -u +%FT%TZ) uptime: $(uptime)"
  echo "reduced stack form (D-10302): no ptrace; proc files per thread where readable"
  echo "per-run timeout ${TMO}s; id | runs | pass | fail | hang | rc(s) of failures"
} > "$SUMMARY"

for spec in "${SPECS[@]}"; do
  IFS='|' read -r ID CRATE FILTER SEL RUNS XENV <<< "$spec"
  if [ -n "${HL_ONLY:-}" ]; then case " $HL_ONLY " in *" $ID "*) ;; *) continue ;; esac; fi
  [ -n "${HL_RUNS:-}" ] && RUNS=$HL_RUNS
  INCL=""; [ "${HL_INCLUDE_IGNORED:-0}" = 1 ] && INCL="--include-ignored"
  BIN=$(resolve_bin "$CRATE" "$SEL")
  if [ -z "$BIN" ] || [ ! -x "$BIN" ]; then
    echo "$ID | $RUNS | 0 | 0 | 0 | no test binary resolved (build first)" >> "$SUMMARY"; overall=1; continue
  fi
  pass=0; fail=0; hang=0; rcs=""
  for n in $(seq 1 "$RUNS"); do
    run_one "$n"
    case $RC in
      0) pass=$((pass + 1)) ;;
      hang) hang=$((hang + 1)); rcs="$rcs hang#$n" ;;
      *) fail=$((fail + 1)); rcs="$rcs rc$RC#$n" ;;
    esac
  done
  echo "$ID | $RUNS | $pass | $fail | $hang |${rcs:- none}" >> "$SUMMARY"
  [ $((fail + hang)) -ne 0 ] && overall=1
done

touch "$OUT/hk41-lines.txt" "$OUT/hk41-nocoalesce.txt" "$OUT/hk41-k.txt" "$OUT/hk41b-lines.txt" "$OUT/hk41c-lines.txt" "$OUT/hk41c-values.txt"
for tn in ev_loop_wakes_at_most_one_per_poll_return t8_repeating_timer_does_not_drift; do
  echo "HK-41c test $tn: ok $(grep -c "::$tn \.\.\. ok" "$OUT/hk41c-lines.txt"), FAILED $(grep -c "::$tn \.\.\. FAILED" "$OUT/hk41c-lines.txt")" >> "$SUMMARY"
done
t=ev_loop_waker_coalesces_cross_thread_activations
echo "HK-41 test $t: ok $(grep -c "::$t \.\.\. ok" "$OUT/hk41-lines.txt"), FAILED $(grep -c "::$t \.\.\. FAILED" "$OUT/hk41-lines.txt"), no-coalesce panics $(grep -c . "$OUT/hk41-nocoalesce.txt")" >> "$SUMMARY"
for tn in l6_loopexit_from_another t6_timer_started t7_watch_added t8_repeating t9_queue_from_another; do
  echo "HK-41b test $tn: ok $(grep -c "$tn[a-z0-9_]* \.\.\. ok" "$OUT/hk41b-lines.txt"), FAILED $(grep -c "$tn[a-z0-9_]* \.\.\. FAILED" "$OUT/hk41b-lines.txt")" >> "$SUMMARY"
done
echo "k seen per run (spec, k, overshoot-line count):" >> "$SUMMARY"
sed 's/ run=[0-9]* / /; s/ (env.*//' "$OUT/hk41-k.txt" | sort | uniq -c >> "$SUMMARY"
echo "worst overshoot seen: $(sed 's/.*overshoot \([0-9]*\) ms.*/\1/' "$OUT/hk41-k.txt" | sort -n | tail -1) ms" >> "$SUMMARY"
cat "$SUMMARY.flags" >> "$SUMMARY"; rm -f "$SUMMARY.flags"
echo "hang-loop end $(date -u +%FT%TZ) overall_rc=$overall uptime: $(uptime)" >> "$SUMMARY"
cat "$SUMMARY"
rm -f "$CUR"
exit $overall
