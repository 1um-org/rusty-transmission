#!/bin/bash
# Cell A91 hang loops, reduced stack form (D-10302/D-19052; adapted from docs/audit/batches/C97/hang-loop.sh).
# Runs INSIDE the Linux dev container. No ptrace, no SYS_PTRACE, no gdb. A run that exceeds its timeout is a hang:
# per thread of the test process group the script saves /proc/<pid>/task/<tid>/{comm,status,wchan,syscall,stack}
# where readable (unreadable ones are listed), plus test name, elapsed time and the last 200 output lines; then SIGKILL
# (only SIGKILL is ever sent) and the loop goes on. A hang stops the landing (an rw13a no-result hang is flagged
# RW13A-NORESULT-HANG in the summary).
#
# Usage (build first with scripts/dev.sh cargo test -p libtransmission --no-run), one foreground docker run per batch:
#   docker run --rm --name swa-hl-<n> -v /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A91-g2:/w \
#     -v rusty-transmission-cargo-registry:/cargo -w /w \
#     --user "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup \
#     -e CARGO_TARGET_DIR=/w/target/linux -e HL_MODE=serial|parallel \
#     -e HL_OUT=/w/ci-logs/hang-A91g-serial|/w/ci-logs/hang-A91g-parallel \
#     rusty-transmission/dev:latest bash /w/docs/audit/batches/A91/hang-loop.sh
#   Bash timeout 600000 per wait, or add -d (drop --rm) and `docker wait swa-hl-<n>`, then `docker logs swa-hl-<n>`,
#   `docker rm swa-hl-<n>`. Exit code = 0 only when no run failed or hung.
# Modes (HL_MODE, required): serial = 60 runs, RUST_TEST_THREADS=1 and --test-threads=1;
#   parallel = 30 runs, default test threads. (As A98: 60 serial + 30 parallel.)
# Split per mode over the four groups (serial/parallel): rw10 15/8, rw13a 15/8, a91_r3 15/7, bug72_regress 15/7.
# Groups (all --lib of libtransmission, name-substring filters): rw10 = webseed golden; rw13a;
#   a91_r3 = tests::a91_r3_bandwidth_share (R3 tests); bug72_regress = tests::bug72_regress (webseed regress R3 touches).
# Environment: HL_OUT (output dir, default /tmp/hl-out), HL_TIMEOUT (seconds per run, default 900),
#   HL_ONLY (space list of group ids to run), HL_RUNS (if set, runs per group, overrides the split).
# Output in HL_OUT: summary.txt (per group runs/pass/fail/hang, rc), runs.log (one line per run),
#   hang-<id>-<n>/ (proc dump per pid/tid, unreadable.txt, meta.txt, output-tail.txt), fail-<id>-<n>.log (full output).

set -u
OUT=${HL_OUT:-/tmp/hl-out}
TMO=${HL_TIMEOUT:-900}
mkdir -p "$OUT"
SUMMARY=$OUT/summary.txt
RUNSLOG=$OUT/runs.log
: > "$RUNSLOG"
CUR=/tmp/hl-run.$$.log

MODE=${HL_MODE:-}
case "$MODE" in
  serial) COL=5; TARGS="--test-threads=1"; export RUST_TEST_THREADS=1 ;;
  parallel) COL=6; TARGS=""; unset RUST_TEST_THREADS ;;
  *) echo "HL_MODE must be serial or parallel" >&2; exit 2 ;;
esac

# id | crate | filter | selector | serial runs | parallel runs | extra env
SPECS=(
  "rw10|libtransmission|rw10|--lib|15|8|"
  "rw13a|libtransmission|rw13a|--lib|15|8|"
  "a91_r3|libtransmission|tests::a91_r3_bandwidth_share|--lib|15|7|"
  "bug72_regress|libtransmission|tests::bug72_regress|--lib|15|7|"
)

resolve_bin() { # crate selector -> path of the test executable (cargo reuses the existing build)
  # shellcheck disable=SC2086
  cargo test -p "$1" $2 --no-run --message-format=json 2>/dev/null \
    | grep -o '"executable":"[^"]*"' | tail -1 | sed 's/"executable":"\(.*\)"/\1/'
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
  el=$(( $(date +%s) - t0 ))
  echo "$ID run=$n rc=$RC elapsed=$el [$(grep 'test result' "$CUR" | tr '\n' ' ')]" >> "$RUNSLOG"
  [ "$RC" -ne 0 ] && cp "$CUR" "$OUT/fail-$ID-$n.log"
  return 0
}

: > "$SUMMARY.flags"
overall=0
{
  echo "hang-loop start $(date -u +%FT%TZ) uptime: $(uptime)"
  echo "reduced stack form (D-10302), mode $MODE: no ptrace; proc files per thread where readable"
  echo "per-run timeout ${TMO}s; id | runs | pass | fail | hang | rc(s) of failures"
} > "$SUMMARY"

for spec in "${SPECS[@]}"; do
  IFS='|' read -r ID CRATE FILTER SEL RS RP XENV <<< "$spec"
  if [ "$MODE" = serial ]; then RUNS=$RS; else RUNS=$RP; fi
  if [ -n "${HL_ONLY:-}" ]; then case " $HL_ONLY " in *" $ID "*) ;; *) continue ;; esac; fi
  [ -n "${HL_RUNS:-}" ] && RUNS=$HL_RUNS
  INCL="$TARGS"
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

cat "$SUMMARY.flags" >> "$SUMMARY"; rm -f "$SUMMARY.flags"
echo "hang-loop end $(date -u +%FT%TZ) overall_rc=$overall uptime: $(uptime)" >> "$SUMMARY"
cat "$SUMMARY"
rm -f "$CUR"
exit $overall
