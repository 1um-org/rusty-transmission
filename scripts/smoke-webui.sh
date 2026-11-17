#!/usr/bin/env bash
# Phase 3 U2: web UI + RPC + transmission-remote smoke of the Rust daemon, in Docker.
# Usage: scripts/smoke-webui.sh   (re-executes itself inside the dev container)
# Env: PROFILE=debug|release (default debug)
#      BIN_DIR=dir holding prebuilt transmission-daemon/-remote (skips the build; used by scripts/asan.sh)
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "${IN_CONTAINER:-}" ]; then
  exec "$root/scripts/dev.sh" env IN_CONTAINER=1 PROFILE="${PROFILE:-debug}" BIN_DIR="${BIN_DIR:-}" bash /w/scripts/smoke-webui.sh
fi
cd /w
PROFILE="${PROFILE:-debug}"
flag=(); [ "$PROFILE" = release ] && flag=(--release)
fails=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fails=$((fails+1)); }
check() { local d="$1"; shift; if "$@"; then ok "$d"; else bad "$d"; fi; }

if [ -z "${BIN_DIR:-}" ]; then
  timeout 3000 cargo build "${flag[@]}" -p daemon -p utils 2>&1 | tail -3
  [ "${PIPESTATUS[0]}" -eq 0 ] || { echo "FAIL: cargo build failed; not running stale binaries"; exit 1; }
fi
B=${BIN_DIR:-/w/target/linux/$PROFILE}
D=$B/transmission-daemon; R=$B/transmission-remote
[ -x "$D" ] && [ -x "$R" ] || { echo "FAIL: binaries missing in $B"; exit 1; }

W=$(mktemp -d); mkdir -p "$W/cfg" "$W/dl" "$W/web"
cp -r upstream/web/public_html/. "$W/web/"
export TRANSMISSION_WEB_HOME="$W/web"
PORT=9091; U=http://127.0.0.1:$PORT
timeout 600 "$D" -f -g "$W/cfg" -w "$W/dl" -p $PORT -T --no-auth >"$W/daemon.log" 2>&1 &
DPID=$!
up=0
for _ in $(seq 1 100); do
  curl -s -o /dev/null "$U/transmission/web/" && { up=1; break; }; sleep 0.2
done
check "daemon up" test $up = 1

fetch() { # path outfile -> prints "code ctype"
  curl -s -o "$2" -w '%{http_code} %{content_type}' "$U$1"; }
r=$(fetch /transmission/web/ "$W/idx.out")
check "GET /transmission/web/ 200 (got $r)" test "${r%% *}" = 200
check "index.html bytes match upstream" cmp -s "$W/idx.out" upstream/web/public_html/index.html
r=$(fetch /transmission/web "$W/idx2.out"); echo "INFO: GET /transmission/web -> $r"

for a in $(grep -oE '(href|src)="[^"#]+"' upstream/web/public_html/index.html | sed -E 's/^[a-z]+="//; s/"$//' | grep -vE '^(https?:|data:)' | sort -u); do
  r=$(fetch "/transmission/web/$a" "$W/asset.out"); code=${r%% *}; ct=${r#* }
  check "asset $a: $code, $ct" test "$code" = 200
  check "asset $a bytes match" cmp -s "$W/asset.out" "upstream/web/public_html/$a"
  case "$a" in
    *.js) pat='javascript';; *.css) pat='text/css';; *.png) pat='image/png';;
    *.svg) pat='image/svg';; *.ico) pat='icon';; *) pat='.';;
  esac
  check "asset $a content-type matches /$pat/" bash -c "[[ '$ct' =~ $pat ]]"
done

hdr=$(curl -s -D - -o /dev/null -X POST -d '{"method":"session-get"}' "$U/transmission/rpc")
check "POST /rpc without session id -> 409" bash -c "head -1 <<<'$hdr' | grep -q ' 409'"
sid=$(sed -n 's/^[Xx]-[Tt]ransmission-[Ss]ession-[Ii]d: *\([^[:space:]]*\).*/\1/p' <<<"$hdr")
check "409 carries X-Transmission-Session-Id ($sid)" test -n "$sid"
body=$(curl -s -H "X-Transmission-Session-Id: $sid" -X POST -d '{"method":"session-get"}' "$U/transmission/rpc")
check "session-get with id -> success" grep -q '"result":"success"' <<<"$body"

T=/w/upstream/tests/utils/assets/Inner_Sanctum_movie_archive.torrent
rem() { echo "--- transmission-remote $*"; timeout 30 "$R" "$@"; local rc=$?; echo "exit=$rc"; return $rc; }
check "remote -si" rem -si
check "remote -l (empty)" rem -l
check "remote --start-paused -a" rem --start-paused -a "$T"
out=$(timeout 30 "$R" -l); echo "$out"
# a paused torrent first shows "Verifying" for a moment; poll up to ~10 s for "Stopped" instead of racing it
stopped=0
for _ in $(seq 1 20); do
  grep Inner_Sanctum <<<"$(timeout 30 "$R" -l)" | grep -q Stopped && { stopped=1; break; }; sleep 0.5
done
check "remote -l lists torrent, Stopped (paused)" test $stopped = 1
check "remote -t 1 -i" rem -t 1 -i
check "remote -t 1 -r" rem -t 1 -r
out=$(timeout 30 "$R" -l)
check "remote -l empty after remove" bash -c '! grep -q Inner_Sanctum <<<"$0"' "$out"

if [ -n "${KEEP_UP:-}" ]; then # for the headless-browser step
  timeout 30 "$R" -a "$T" --start-paused >/dev/null
  echo "KEEP_UP: daemon left running for ${KEEP_UP}s"; sleep "$KEEP_UP"
fi
kill -TERM $DPID; wait $DPID; rc=$?
check "daemon stopped cleanly on SIGTERM (exit $rc)" test $rc = 0
echo "--- daemon log tail"; tail -5 "$W/daemon.log"
echo "SUMMARY: $fails failure(s)"
exit $((fails>0))
