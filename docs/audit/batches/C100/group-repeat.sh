#!/bin/bash
# C104-R2: repeat the whole rw31f group (libtransmission lib filter rw31f + daemon lib filter rw31f) W workers x N iterations
# in parallel inside one container. Runs INSIDE the Linux dev container (see hk38-repeat.sh for the docker form).
# Env: GR_OUT (output dir), GR_WORKERS (default 4), GR_ITERS (default 75), GR_TIMEOUT (seconds per binary run, default 600).
set -u
OUT=${GR_OUT:-/tmp/gr-out}; W=${GR_WORKERS:-4}; N=${GR_ITERS:-75}; TMO=${GR_TIMEOUT:-600}
mkdir -p "$OUT"; : > "$OUT/k.txt"; : > "$OUT/runs.log"; : > "$OUT/failed-tests.txt"; : > "$OUT/passed-tests.txt"
resolve() { # crate -> lib test executable
  cargo test -p "$1" --lib --no-run --message-format=json 2>/dev/null | grep '"reason":"compiler-artifact"' \
    | grep '"profile":{[^}]*"test":true' | grep '"kind":\["lib"' | grep -E "/crates/$1/Cargo.toml" \
    | grep '"executable":"' | tail -1 | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/'
}
LIB=$(resolve libtransmission); DMN=$(resolve daemon)
[ -x "$LIB" ] && [ -x "$DMN" ] || { echo "binaries not resolved: '$LIB' '$DMN'"; exit 2; }
echo "start $(date -u +%FT%TZ) uptime: $(uptime)" > "$OUT/summary.txt"; echo "lib=$LIB daemon=$DMN workers=$W iters=$N" >> "$OUT/summary.txt"
worker() {
  local w=$1 i id rc passed failed names tmp=$OUT/.w$1.tmp
  for i in $(seq 1 "$N"); do
    id=w$w-i$i; : > "$tmp"
    ( cd /w/crates/libtransmission && timeout "$TMO" "$LIB" rw31f > "$tmp.lib" 2>&1 ); local rl=$?
    ( cd /w/crates/daemon && timeout "$TMO" "$DMN" rw31f > "$tmp.dmn" 2>&1 ); local rd=$?
    cat "$tmp.lib" "$tmp.dmn" > "$tmp"
    grep -h '^rw31f k=' "$tmp" | sed "s/^/$id /" >> "$OUT/k.txt"   # C108-R2: k and overshoot of every run
    rc="lib=$rl,daemon=$rd"
    passed=$(grep -h 'test result' "$tmp" | sed -n 's/.* \([0-9][0-9]*\) passed.*/\1/p' | tr '\n' '+' | sed 's/+$//')
    failed=$(grep -h '^test .* \.\.\. FAILED' "$tmp" | sed 's/^test \(.*\) \.\.\. FAILED/\1/' | sort -u)
    echo "$id rc=$rc passed=$passed failed=$(echo "$failed" | grep -c .) [$(echo $failed | tr ' ' ';')]" >> "$OUT/runs.log"
    grep -h '^test .* \.\.\. ok' "$tmp" | sed 's/^test \(.*\) \.\.\. ok/\1/' | sort -u >> "$OUT/passed-tests.txt"
    if [ "$rl" -ne 0 ] || [ "$rd" -ne 0 ]; then
      cp "$tmp" "$OUT/fail-$id.log"
      [ -n "$failed" ] && echo "$failed" | sed "s/^/$id /" >> "$OUT/failed-tests.txt"
      [ -z "$failed" ] && echo "$id (no FAILED line; rc $rc, timeout 124 = hang)" >> "$OUT/failed-tests.txt"
    fi
  done
  rm -f "$tmp" "$tmp.lib" "$tmp.dmn"
}
for w in $(seq 1 "$W"); do worker "$w" & done
wait
{
  echo "end $(date -u +%FT%TZ) uptime: $(uptime)"
  echo "group runs: $(wc -l < "$OUT/runs.log"); runs with failure: $(grep -vc 'rc=lib=0,daemon=0' "$OUT/runs.log"); runs with no passed count: $(grep -c 'passed= ' "$OUT/runs.log")"
  echo "test name | failures/runs | panic line(s)"
  sort -u "$OUT/passed-tests.txt" "$OUT/failed-tests.txt" >/dev/null
  { awk '{print $2}' "$OUT/failed-tests.txt"; } | sort | uniq -c | sort -rn | while read -r c t; do
    echo "$t | $c/$(wc -l < "$OUT/runs.log") | $(grep -h -A1 "thread '$t' .*panicked" "$OUT"/fail-*.log | grep -v '^--' | grep -v "panicked at" | sort | uniq -c | sort -rn | head -3 | tr '\n' ' ')"
  done
  echo "tests seen passing at least once: $(sort -u "$OUT/passed-tests.txt" | wc -l)"
} >> "$OUT/summary.txt"
cat "$OUT/summary.txt"
