#!/usr/bin/env bash
# Phase 4 U4: on-disk compatibility between the C++ reference daemon (rusty-transmission/reference:4.1.4) and the
# Rust daemon (target/linux/release, run from the dev image), both directions. Everything runs in Docker on a
# network created with --internal; DHT, LPD, PEX and port forwarding are disabled; local fixtures only.
#
# Stages (each stays under 10 minutes; see docs/phase4/U4-disk.md):
#   prep     fixtures (content + .torrent files), initial config dirs
#   A        populate the rich state on the reference and on the Rust daemon, stop with SIGTERM, snapshot
#   B        start each implementation on a copy of each snapshot (4 runs), views, stop, snapshot
#   C        round trip: start the writer-of-A on the dir the other implementation rewrote in B
#   cold     cold cases: settings.json only (both directions), a settings variant, torrents/ only (no resume), a damaged dir
#   compare  structural comparison of all files and RPC views -> ci-logs/disk-compat-p4.log
#   all      prep A B C cold compare (about 6 minutes)
# Env: BUILD=1 build the Rust daemon first; STOP_TIMEOUT=seconds for docker stop (default 40)
# Files: tools/diskcompat/{scenario.py,compare.py,settings-initial.json}  target/disk-compat/  ci-logs/disk-compat-p4.log
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
REF_IMG=rusty-transmission/reference:4.1.4
DEV_IMG=rusty-transmission/dev:latest
W="$root/target/disk-compat"
T="$root/tools/diskcompat"
BIN="$root/target/linux/release"
STOP_TIMEOUT="${STOP_TIMEOUT:-40}"
net="diskcompat-net"
cmd="${1:-all}"; shift || true
mkdir -p "$W" "$root/ci-logs"

if [ "${BUILD:-}" = 1 ]; then
  "$root/scripts/dev.sh" cargo build --release -p daemon -p utils 2>&1 | tail -3
fi
[ -x "$BIN/transmission-daemon" ] || { echo "FAIL: $BIN/transmission-daemon missing (BUILD=1)"; exit 1; }

ensure_net() {
  if ! docker network inspect "$net" >/dev/null 2>&1; then
    docker network create --internal "$net" >/dev/null || exit 1
  fi
  [ "$(docker network inspect -f '{{.Internal}}' "$net")" = true ] || { echo "FAIL: network is not internal"; exit 1; }
}

# run_daemon LABEL IMPL(ref|rust) STATEDIR KIND(populate|views) [extra scenario.py args]
#   STATEDIR holds cfg/ dl/ dl2/ (and data/ for populate). Output goes to $W/LABEL/.
run_daemon() {
  local label=$1 impl=$2 st=$3 kind=$4; shift 4
  local out="$W/$label" c="dc-$label"
  rm -rf "$out"; mkdir -p "$out"
  docker rm -f "$c" >/dev/null 2>&1
  if [ "$impl" = ref ]; then
    docker create --name "$c" --network "$net" "$REF_IMG" transmission-daemon -f -g /cfg >/dev/null || return 1
  else
    docker create --name "$c" --network "$net" -e RUST_BACKTRACE=1 -v "$BIN":/rt:ro "$DEV_IMG" \
      /rt/transmission-daemon -f -g /cfg >/dev/null || return 1
  fi
  docker cp "$st/cfg" "$c":/cfg && docker cp "$st/dl" "$c":/dl && docker cp "$st/dl2" "$c":/dl2 || return 1
  [ -d "$st/data" ] && docker cp "$st/data" "$c":/data
  docker start "$c" >/dev/null || return 1
  docker run --rm --network "$net" -v "$root/tools":/tools:ro -v "$W/data":/data:ro -v "$out":/out "$REF_IMG" \
    timeout 400 python3 -I /tools/diskcompat/scenario.py "$kind" --host "$c" --out /out/views.json "$@" >"$out/scenario.txt" 2>&1
  echo "scenario rc=$?" >>"$out/scenario.txt"
  # clean stop: SIGTERM (docker stop), bounded
  docker stop -t "$STOP_TIMEOUT" "$c" >/dev/null 2>&1
  docker inspect -f '{{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} started={{.State.StartedAt}} finished={{.State.FinishedAt}}' "$c" >"$out/exit.txt"
  docker logs "$c" >"$out/daemon.log" 2>&1
  docker cp "$c":/cfg "$out/cfg" >/dev/null 2>&1
  docker cp "$c":/dl "$out/dl" >/dev/null 2>&1
  docker cp "$c":/dl2 "$out/dl2" >/dev/null 2>&1
  docker rm -f "$c" >/dev/null 2>&1
  echo "[$label] $impl $kind: $(cat "$out/exit.txt")"; tail -n 3 "$out/scenario.txt"
}

cleanup() { :; }

do_prep() {
  if [ ! -f "$W/data/torrents/rust-created.torrent" ]; then
    rm -rf "$W/data"; mkdir -p "$W/data"
    docker run --rm -v "$root/tools/rpcdiff":/t:ro -v "$W/data":/o "$REF_IMG" \
      python3 -I /t/gen_fixtures.py /o /usr/local/bin/transmission-create >/dev/null || exit 1
    docker run --rm -v "$root/tools/rpcdiff":/t:ro -v "$W/data":/o -v "$BIN":/rt:ro "$DEV_IMG" \
      python3 -I /t/gen_fixtures.py /o /rt/transmission-create rust >/dev/null || exit 1
  fi
  rm -rf "$W/init"; mkdir -p "$W/init/cfg/blocklists" "$W/init/dl2"
  mkdir -p "$W/init/dl"; cp -R "$W/data/content/." "$W/init/dl/"
  # partial data of torrent `web` in the incomplete dir: the first 20000 bytes of its single file (piece 0 valid, piece 1 cut)
  mkdir -p "$W/init/dl/incomplete/web"; head -c 20000 "$W/data/content/web/w.bin" >"$W/init/dl/incomplete/web/w.bin"
  mkdir -p "$W/init/data"; cp -R "$W/data/torrents" "$W/init/data/torrents"
  # initial settings.json: the keys no RPC can set, plus a plaintext rpc-password (hashed on save)
  python3 -I - "$T/settings-initial.json" "$W/init/cfg/settings.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1]))
s["rpc-password"] = "secret"
json.dump(s, open(sys.argv[2], "w"), indent=4)
PY
  # a local blocklist (P2P plaintext format); the daemon converts it to blocklists/rd-list.bin
  printf 'Test range one:1.2.3.4-1.2.3.10\nTest range two:10.9.0.0-10.9.0.255\nv6 range:2001:db8::1-2001:db8::ff\n' >"$W/init/cfg/blocklists/rd-list"
  echo "prep done: $W/init"
}

do_A() {
  ensure_net
  run_daemon A-ref ref "$W/init" populate --data /data
  run_daemon A-rust rust "$W/init" populate --data /data
}

do_B() {
  ensure_net
  for src in ref rust; do
    for impl in ref rust; do
      run_daemon "B-$src-by-$impl" "$impl" "$W/A-$src" views
    done
  done
}

do_C() {
  ensure_net
  # A-ref was rewritten by rust in B-ref-by-rust; start the reference on it. And the other way round.
  run_daemon C-ref-rust-ref ref "$W/B-ref-by-rust" views
  run_daemon C-rust-ref-rust rust "$W/B-rust-by-ref" views
}

# cold-state builders: statedir with only cfg/settings.json (+ dl, dl2)
mk_state() { # NAME -> $W/NAME with cfg dl dl2
  rm -rf "$W/$1"; mkdir -p "$W/$1/cfg" "$W/$1/dl2"; cp -R "$W/init/dl" "$W/$1/dl"
}

do_cold() {
  ensure_net
  # cold1: only settings.json, written by the other side (A-ref's by rust, A-rust's by ref), and by itself
  for src in ref rust; do
    mk_state "cold1-$src"; cp "$W/A-$src/cfg/settings.json" "$W/cold1-$src/cfg/settings.json"
    for impl in ref rust; do run_daemon "cold1-$src-by-$impl" "$impl" "$W/cold1-$src" views; done
  done
  # cold2: variant of the reference's settings.json: schedule on, random port on start, alt speeds off
  mk_state cold2; python3 -I - "$W/A-ref/cfg/settings.json" "$W/cold2/cfg/settings.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1]))
s["alt-speed-time-enabled"] = True
s["alt-speed-enabled"] = False
s["peer-port-random-on-start"] = True
json.dump(s, open(sys.argv[2], "w"), indent=4)
PY
  for impl in ref rust; do run_daemon "cold2-by-$impl" "$impl" "$W/cold2" views; done
  # cold3: torrents/ only (.torrent, .magnet, garbage), no resume, no queue file; a minimal settings.json
  mk_state cold3; mkdir -p "$W/cold3/cfg/torrents"
  python3 -I - "$T/settings-initial.json" "$W/cold3/cfg/settings.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1]))
s["rpc-whitelist-enabled"] = False
json.dump(s, open(sys.argv[2], "w"), indent=4)
PY
  cp "$W/data/torrents/multi.torrent" "$W/cold3/cfg/torrents/multi.torrent"
  cp "$W/data/torrents/single.torrent" "$W/cold3/cfg/torrents/single.torrent"
  cp "$W/data/torrents/uni.torrent" "$W/cold3/cfg/torrents/zz-uni.torrent"
  cp "$W/data/torrents/garbage.torrent" "$W/cold3/cfg/torrents/garbage.torrent"
  printf 'magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=rd-magnet&tr=http%%3A%%2F%%2Frd-tracker.invalid%%3A6969%%2Fannounce' >"$W/cold3/cfg/torrents/rd-magnet.magnet"
  for impl in ref rust; do run_daemon "cold3-by-$impl" "$impl" "$W/cold3" views; done
}

do_cold4() {
  # cold4: damaged config dir (copy of A-ref): orphan resume (its .torrent removed), truncated resume, garbage
  # stats.json and bandwidth-groups.json, no queue.json, a stray garbage .resume and a stray .torrent without resume
  ensure_net
  rm -rf "$W/cold4"; mkdir -p "$W/cold4/dl2"; cp -R "$W/A-ref/dl" "$W/cold4/dl"; cp -R "$W/A-ref/cfg" "$W/cold4/cfg"
  c="$W/cold4/cfg"
  # the hard-coded names below must exist, or rm/head silently test something else (A15-B9)
  for f in "$W/A-ref/cfg/resume/2237bcf7e2e19a70c7fd5e98e8f31b07528a1069.resume" "$c/torrents/948d529a426adde2d0b7c2c0408433a57c47b34c.torrent"; do
    [ -f "$f" ] || { echo "FAIL: cold4 fixture missing: $f"; exit 1; }
  done
  rm -f "$c/torrents/948d529a426adde2d0b7c2c0408433a57c47b34c.torrent"
  head -c 300 "$W/A-ref/cfg/resume/2237bcf7e2e19a70c7fd5e98e8f31b07528a1069.resume" >"$c/resume/2237bcf7e2e19a70c7fd5e98e8f31b07528a1069.resume"
  printf '{ not json' >"$c/stats.json"; printf '[1,2' >"$c/bandwidth-groups.json"; rm -f "$c/queue.json"
  printf 'garbage' >"$c/resume/ffffffffffffffffffffffffffffffffffffffff.resume"
  cp "$W/data/torrents/web.torrent" "$c/torrents/aaaa-stray.torrent"
  for impl in ref rust; do run_daemon "cold4-by-$impl" "$impl" "$W/cold4" views; done
}

do_compare() {
  python3 -I "$T/compare.py" --root "$W" --out "$root/ci-logs/disk-compat-p4.log" --json "$root/ci-logs/disk-compat-p4-results.json"
}

case "$cmd" in
prep) do_prep ;;
A) do_A ;;
B) do_B ;;
C) do_C ;;
cold) do_cold; do_cold4 ;;
compare) do_compare ;;
all) do_prep; do_A; do_B; do_C; do_cold; do_cold4; do_compare ;;
*) echo "usage: $0 [prep|A|B|C|cold|compare|all]"; exit 2 ;;
esac
