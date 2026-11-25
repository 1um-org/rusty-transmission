#!/usr/bin/env bash
# HK-58: repeat chosen libtransmission lib tests N times with a fixed thread count. Runs INSIDE the Linux dev container:
#   scripts/dev.sh bash docs/audit/batches/C121/h58-repeat.sh <N> <threads> <filter> [filter ...]
# One run after the other, per-run timeout 300 s (SIGKILL). Prints one line per run and the failing assertion lines; exit 1 on any failure.
set -u
N=${1:?N}
THREADS=${2:?threads}
shift 2
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/w/target/linux}
cd /w/crates/libtransmission || exit 97
json=$(cargo test -p libtransmission --lib --no-run --message-format=json 2>/dev/null)
line=$(printf '%s\n' "$json" | grep '"reason":"compiler-artifact"' | grep '"profile":{[^}]*"test":true' \
  | grep -E '"kind":\["lib"' | grep -E '"manifest_path":"[^"]*/crates/libtransmission/Cargo.toml"' | grep '"executable":"' | tail -1)
BIN=$(printf '%s\n' "$line" | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/')
[ -x "${BIN:-none}" ] || { echo "binary not resolved: '$BIN'" >&2; exit 2; }
echo "h58-repeat start $(date -u +%FT%TZ) n=$N threads=$THREADS bin=$BIN filters=$*"
pass=0; fail=0
for i in $(seq 1 "$N"); do
  cur=/w/target/h58-cur.log
  timeout -s KILL 300 "$BIN" "$@" --test-threads="$THREADS" > "$cur" 2>&1
  rc=$?
  res=$(grep 'test result' "$cur" | tr '\n' ' ')
  if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "run=$i ok [$res]"
  else
    fail=$((fail+1)); echo "run=$i FAIL rc=$rc [$res]"
    grep -E 'Failure|Expected|actual|panicked|^test .*FAILED' "$cur" | head -12
  fi
done
echo "=== $N runs, $pass passed, $fail failed"
[ "$fail" -eq 0 ]
