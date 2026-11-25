#!/bin/bash
# C115 new-test loop (OWNER D-19078 item 3), modelled on docs/audit/batches/A106/hang-loop-a106.sh.
# Runs INSIDE the Linux dev container (scripts/dev.sh bash docs/audit/batches/C115/newtests-loop.sh <serial|parallel> <N>).
# Runs the libtransmission lib test binary N times filtered to the cell's new tests, one run after the other:
#   serial   = --test-threads=1 ; parallel = default test threads.
# Per-run timeout (default 900 s, env NT_TIMEOUT): over it = hang, killed with SIGKILL (timeout -s KILL).
# Exit rule (HK-51): exit 1 if any run failed or hung, or no test ran; 0 only when all N runs passed.
# Env: NT_TIMEOUT, NT_OUT (failure logs dir, default /w/ci-logs/newtests-fail), CARGO_TARGET_DIR.
set -u
MODE=${1:-}
N=${2:-}
case "$MODE" in serial|parallel) ;; *) echo "usage: $0 serial|parallel N" >&2; exit 2 ;; esac
case "$N" in ''|*[!0-9]*) echo "usage: $0 serial|parallel N" >&2; exit 2 ;; esac
TMO=${NT_TIMEOUT:-900}
OUT=${NT_OUT:-/w/ci-logs/newtests-fail}
mkdir -p "$OUT"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/w/target/linux}
cd /w/crates/libtransmission || exit 97

FILTERS=(tests::bug110_regress tests::bug111_regress tests::bug113_regress tests::c40_regress::bug105 tests::utils_test::bug114 tests::rw20c_regress)

json=$(cargo test -p libtransmission --lib --no-run --message-format=json 2>/dev/null)
line=$(printf '%s\n' "$json" | grep '"reason":"compiler-artifact"' | grep '"profile":{[^}]*"test":true' \
  | grep -E '"kind":\["lib"' | grep -E '"manifest_path":"[^"]*/crates/libtransmission/Cargo.toml"' | grep '"executable":"' | tail -1)
BIN=$(printf '%s\n' "$line" | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/')
case "$(basename "${BIN:-none}")" in libtransmission*) ;; *) echo "binary not resolved (build first): '$BIN'" >&2; exit 2 ;; esac
[ -x "$BIN" ] || { echo "binary not executable: '$BIN'" >&2; exit 2; }

ARGS=("${FILTERS[@]}")
[ "$MODE" = serial ] && ARGS+=(-- --test-threads=1)

echo "newtests-loop start $(date -u +%FT%TZ) mode=$MODE n=$N timeout=${TMO}s bin=$BIN uptime: $(uptime)"
pass=0; fail=0; hang=0
for i in $(seq 1 "$N"); do
  cur=$OUT/cur-$MODE-$i.log
  t0=$(date +%s)
  timeout -s KILL "$TMO" "$BIN" "${ARGS[@]}" > "$cur" 2>&1
  rc=$?
  el=$(( $(date +%s) - t0 ))
  res=$(grep 'test result' "$cur" | tr '\n' ' ')
  if [ "$rc" -eq 137 ] || [ "$rc" -eq 124 ]; then
    hang=$((hang + 1)); echo "$MODE run=$i HANG rc=$rc elapsed=${el}s"
    cp "$cur" "$OUT/hang-$MODE-$i.log"
  elif [ "$rc" -ne 0 ]; then
    fail=$((fail + 1)); echo "$MODE run=$i FAIL rc=$rc elapsed=${el}s [$res]"
    cp "$cur" "$OUT/fail-$MODE-$i.log"
  elif ! grep -qE 'test result: ok\. [1-9][0-9]* passed' "$cur"; then
    fail=$((fail + 1)); echo "$MODE run=$i FAIL rc0-but-zero-tests elapsed=${el}s"
    cp "$cur" "$OUT/fail-$MODE-$i.log"
  else
    pass=$((pass + 1)); echo "$MODE run=$i ok elapsed=${el}s [$res]"
  fi
  rm -f "$cur"
done
echo "newtests-loop end $(date -u +%FT%TZ) mode=$MODE runs=$N pass=$pass fail=$fail hang=$hang uptime: $(uptime)"
[ $((fail + hang)) -eq 0 ] && [ "$pass" -eq "$N" ] || exit 1
exit 0
