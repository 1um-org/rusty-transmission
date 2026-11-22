#!/bin/bash
# HK-43 repeat (C104-H43): copy of group-repeat.sh (C104-R2) restricted to the libtransmission lib filter rw31f_s4 (all S4a..S4d
# tests in parallel test threads, among them the dht test and the two S4b session tests), W workers x N iterations in parallel
# inside one container. Runs INSIDE the Linux dev container:
#   docker run -d --name swc-hk43 -v <worktree>:/w -v rusty-transmission-cargo-registry:/cargo -w /w --user "$(id -u):$(id -g)" \
#     -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup -e CARGO_TARGET_DIR=/w/target/linux \
#     -e GR_OUT=/w/ci-logs/C104-H43-repeat rusty-transmission/dev:latest bash /w/docs/audit/batches/C100/hk43-repeat.sh
#   then `docker wait swc-hk43`, `docker logs swc-hk43`, `docker rm swc-hk43`.
# Env: GR_OUT (output dir), GR_WORKERS (default 4), GR_ITERS (default 75), GR_TIMEOUT (seconds per binary run, default 600),
#   GR_FILTER (default rw31f_s4).
# Added for HK-43: the summary ends with ok/FAILED counts of the three HK-43 tests.
set -u
OUT=${GR_OUT:-/tmp/gr-out}; W=${GR_WORKERS:-4}; N=${GR_ITERS:-75}; TMO=${GR_TIMEOUT:-600}; FILTER=${GR_FILTER:-rw31f_s4}
mkdir -p "$OUT"; : > "$OUT/runs.log"; : > "$OUT/failed-tests.txt"; : > "$OUT/passed-tests.txt"; : > "$OUT/hk43-lines.txt"
resolve() { # crate -> lib test executable
  cargo test -p "$1" --lib --no-run --message-format=json 2>/dev/null | grep '"reason":"compiler-artifact"' \
    | grep '"profile":{[^}]*"test":true' | grep '"kind":\["lib"' | grep -E "/crates/$1/Cargo.toml" \
    | grep '"executable":"' | tail -1 | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/'
}
LIB=$(resolve libtransmission)
[ -x "$LIB" ] || { echo "binary not resolved: '$LIB'"; exit 2; }
echo "start $(date -u +%FT%TZ) uptime: $(uptime)" > "$OUT/summary.txt"; echo "lib=$LIB filter=$FILTER workers=$W iters=$N" >> "$OUT/summary.txt"
worker() {
  local w=$1 i id rl passed failed tmp=$OUT/.w$1.tmp
  for i in $(seq 1 "$N"); do
    id=w$w-i$i
    ( cd /w/crates/libtransmission && timeout "$TMO" "$LIB" "$FILTER" > "$tmp" 2>&1 ); rl=$?
    passed=$(grep -h 'test result' "$tmp" | sed -n 's/.* \([0-9][0-9]*\) passed.*/\1/p')
    failed=$(grep -h '^test .* \.\.\. FAILED' "$tmp" | sed 's/^test \(.*\) \.\.\. FAILED/\1/' | sort -u)
    echo "$id rc=$rl passed=$passed failed=$(echo "$failed" | grep -c .) [$(echo $failed | tr ' ' ';')]" >> "$OUT/runs.log"
    grep -h '^test .* \.\.\. ok' "$tmp" | sed 's/^test \(.*\) \.\.\. ok/\1/' | sort -u >> "$OUT/passed-tests.txt"
    grep -hE '^test .*(rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns|rw31f_s4b_session_udp_watch_drains_the_socket|rw31f_s4b_lpd_watch_reads_a_bt_search_datagram) \.\.\. ' "$tmp" | sed "s/^/$id /" >> "$OUT/hk43-lines.txt"
    if [ "$rl" -ne 0 ]; then
      cp "$tmp" "$OUT/fail-$id.log"
      [ -n "$failed" ] && echo "$failed" | sed "s/^/$id /" >> "$OUT/failed-tests.txt"
      [ -z "$failed" ] && echo "$id (no FAILED line; rc $rl, timeout 124 = hang)" >> "$OUT/failed-tests.txt"
    fi
  done
  rm -f "$tmp"
}
for w in $(seq 1 "$W"); do worker "$w" & done
wait
{
  echo "end $(date -u +%FT%TZ) uptime: $(uptime)"
  echo "runs: $(wc -l < "$OUT/runs.log"); runs with failure: $(grep -vc ' rc=0 ' "$OUT/runs.log")"
  echo "test name | failures/runs"
  awk '{print $2}' "$OUT/failed-tests.txt" | sort | uniq -c | sort -rn | while read -r c t; do echo "$t | $c/$(wc -l < "$OUT/runs.log")"; done
  for t in rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns rw31f_s4b_session_udp_watch_drains_the_socket rw31f_s4b_lpd_watch_reads_a_bt_search_datagram; do
    echo "HK-43 test $t: ok $(grep -c "::$t \.\.\. ok" "$OUT/hk43-lines.txt"), FAILED $(grep -c "::$t \.\.\. FAILED" "$OUT/hk43-lines.txt")"
  done
  echo "tests seen passing at least once: $(sort -u "$OUT/passed-tests.txt" | wc -l)"
} >> "$OUT/summary.txt"
cat "$OUT/summary.txt"
