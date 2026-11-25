#!/usr/bin/env bash
# C120 fdguard runs (scratch, never merged). INSIDE the dev container:
#   scripts/dev.sh bash docs/audit/batches/C115/bug115-C120-fdguard.sh daemon <rounds>
#   scripts/dev.sh bash docs/audit/batches/C115/bug115-C120-fdguard.sh lib 1
# daemon: rw25_daemon, rw31e_daemon and the daemon unit-test binaries, three parallel processes per round, with
# LD_PRELOAD=fdguard.so (daemons inherit it). lib: the libtransmission lib unit-test binary once (10 min cap).
# Any FDGUARD report is resolved with addr2line and printed. Aborts happen only inside this container.
set -u
what="${1:?daemon|lib}"; n="${2:?rounds}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="$(mktemp -d)"
gcc -shared -fPIC -O1 -g -o "$out/fdguard.so" "$here/fdguard/fdguard.c" -ldl -pthread || exit 2
echo "=== shim built; mode=$what rounds=$n head=$(git -C "$here" rev-parse --short HEAD) loadavg: $(cut -d' ' -f1-3 /proc/loadavg)"
pkg=daemon; [ "$what" = lib ] && pkg=libtransmission
cargo test -p "$pkg" --no-run 2> "$out/build.txt" > "$out/build.out"
tail -3 "$out/build.txt"
exe() { grep -E "Executable $1 " "$out/build.txt" | sed -E 's/.*\(([^)]*)\).*/\1/' | head -1; }
resolve() { # resolve every "path(+0xoff)" frame of the report files with addr2line
  for f in "$out"/fdg.*; do
    [ -e "$f" ] || continue
    echo "##### $f"
    while IFS= read -r line; do
      echo "$line"
      m=$(echo "$line" | sed -nE 's/^([^ ]+)\(\+(0x[0-9a-f]+)\).*/\1 \2/p')
      if [ -n "$m" ]; then
        set -- $m
        [ -f "$1" ] && addr2line -f -C -i -e "$1" "$2" | paste -sd' ' | sed 's/^/      => /'
      fi
    done < "$f"
  done
}
hits=0
run_one() { # name exe
  ( cd /w/crates/$pkg || exit 2
    FDG_LOG="$out/fdg.$1" LD_PRELOAD="$out/fdguard.so" timeout 600 "$2" --test-threads=4 > "$out/run-$1.log" 2>&1; echo $? > "$out/run-$1.rc" )
}
if [ "$what" = daemon ]; then
  e25=$(exe "tests/rw25_daemon.rs"); e31=$(exe "tests/rw31e_daemon.rs")
  mapfile -t units < <(grep -E "Executable unittests " "$out/build.txt" | sed -E 's/.*\(([^)]*)\).*/\1/')
  echo "binaries: $e25 $e31 ${units[*]}"
  for r in $(seq 1 "$n"); do
    echo "--- round $r: $(date -u +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
    run_one "r$r-rw25" "/w/$e25" &
    run_one "r$r-rw31e" "/w/$e31" &
    ( k=0; for u in "${units[@]}"; do k=$((k+1)); run_one "r$r-unit$k" "/w/$u"; done ) &
    wait
    for f in "$out"/run-r$r-*.rc; do echo "$(basename "$f" .rc) rc=$(cat "$f")"; done
  done
else
  elib=$(exe "unittests src/lib.rs")
  echo "binary: $elib"
  run_one "lib" "/w/$elib"
  echo "lib rc=$(cat "$out/run-lib.rc")"
fi
echo "=== reports"
ls "$out" | grep -c '^fdg\.' | sed 's/^/report files: /'
grep -h -E "^FDGUARD" "$out"/fdg.* 2>/dev/null | sort | uniq -c
grep -h -c "^LOCK CLOSE" "$out"/fdg.* 2>/dev/null | paste -sd+ | bc 2>/dev/null | sed 's/^/LOCK CLOSE lines: /'
resolve
echo "=== failing runs (tails)"
for f in "$out"/run-*.rc; do
  if [ "$(cat "$f")" != 0 ]; then b="${f%.rc}"; echo "----- $(basename "$b") rc=$(cat "$f")"; grep -E "FAILED|failed|panicked|test result|Aborted" "$b.log" | cut -c1-300 | head -20; fi
done
echo "=== end $(date -u +%T) loadavg: $(cut -d' ' -f1-3 /proc/loadavg)"
exit 0
