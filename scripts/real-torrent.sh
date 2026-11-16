#!/usr/bin/env bash
# Standing acceptance test (OWNER, D-167): the Rust daemon, in its Docker container, downloads a real multi-file torrent
# to 100 %, verifies it, and its files are cross-checked (SHA-256) against the C++ reference daemon downloading the same
# torrent and, when given, against the publisher's checksums. The last line is `REAL-TORRENT PASS` or
# `REAL-TORRENT FAIL: <reason>` (exit 0 / 1; a missing image, a wrong info-hash, a timeout or Ctrl-C is a FAIL).
# Log: ci-logs/real-torrent-<tag>.log.
#
# Public acceptance test, one command from the repo root (the user runs it; it CONTACTS THE PUBLIC NETWORK):
#   scripts/real-torrent.sh                 default torrent (below), Rust and reference daemons, SHA-256 cross-check
#   scripts/real-torrent.sh <image>         Phase 5: the Rust daemon runs from <image> (same as IMAGE=<image>)
# Default torrent: "Sintel" (Blender Foundation, Creative Commons Attribution 3.0), 11 files, 129 302 391 bytes
#   (Sintel.mp4 129 MB, ten subtitle files, poster.jpg), piece 128 KiB, info-hash 08ada5a7a6183aae1e09d831df6748d566095a10.
#   Source: https://webtorrent.io/torrents/sintel.torrent (committed copy tools/realtorrent/sintel.torrent, sha256
#   4c8fdad0414b4767546a0f92fe3d660a66edc32471874e7a1cfa97120317b84a, checked before use). Licence and project:
#   https://durian.blender.org/. Web seed https://webtorrent.io/torrents/ (HTTP, every file checked present with its exact
#   size), tracker udp://tracker.leechers-paradise.org:6969 (from the torrent), DHT and PEX peers (DHT=1 PEX=1 UTP=1).
#   The info-hash was computed from that .torrent; a web search did not find an independent second source for it, so the
#   check guards the committed file, not the publisher. No publisher checksum list for this file exists: the cross-check
#   is SHA-256 of the Rust download against the reference download (plus RPC and per-file size checks).
#   Cost: about 129 MB downloaded per implementation (reference, then Rust), a few minutes each with the web seed; at most
#   about 260 MB of Docker volumes at a time; containers, volumes and network are removed on exit (KEEP=1 keeps them).
# Own torrent: TORRENT_URL=https://... EXPECT_INFOHASH=<40 hex> [EXPECT_CHECKSUMS=files.txt] scripts/real-torrent.sh
#   (or TORRENT_FILE=/path/x.torrent; EXPECT_INFOHASH is then required). Local, no network beyond Docker:
#   scripts/real-torrent.sh --local-selftest [--variant both|seeder|webseed]
#
# Env (inputs):
#   TORRENT_URL | TORRENT_FILE   the .torrent (URL is fetched on the host with curl, 60 s limit). Default: tools/realtorrent/sintel.torrent
#   EXPECT_INFOHASH              40 hex digits, checked before anything is added. Default: the Sintel info-hash (only when
#                                no TORRENT_URL/TORRENT_FILE is given); required otherwise, unless --local-selftest
#   EXPECT_CHECKSUMS             optional file of `<algo> <hash> <path>` lines (sha256, sha1, md5, crc32, ...; path relative to
#                                the torrent's top directory; blank lines and # comments allowed)
#   IMPL=rust|ref|both           what to test (default both; the cross-check needs both)
#   BIN_DIR                      directory with the Rust transmission-daemon (default target/linux/release), mounted
#                                read-only into RS_RUN_IMAGE
#   IMAGE | first argument       a runtime image that contains `transmission-daemon` (Phase 5): the Rust daemon is run from
#                                it and BIN_DIR is ignored (the argument wins over IMAGE=)
#   NETWORK                      Docker network to attach everything to (default: a fresh normal bridge, removed at the end)
#   DEADLINE=1800                seconds each implementation may take to reach 100 %
#   KEEP=0                       1 = leave containers, volumes and network behind (remove them yourself)
#   TAG                          log name suffix (default: timestamp, or selftest-<variant>)
#   REF_IMAGE (rusty-transmission/reference:4.1.4)  C++ reference daemon image (also tracker/web seed/driver in the selftest)
#   RS_RUN_IMAGE (rusty-transmission/dev:latest)    image the BIN_DIR binary runs in
#   DRIVER_IMAGE (= REF_IMAGE)   image with python3 and coreutils `timeout` for the helper (tools/realtorrent/rt_driver.py)
#   DHT=1 PEX=1 LPD=0 UTP=1      peer-discovery settings of the daemons in a real run (forced to 0 in the selftest)
# Selftest: --local-selftest [--variant both|seeder|webseed]   (both = seeder and web seed, default; seeder = no web seed;
#   webseed = no seeder). Needs the images above and Docker; everything stays on an internal Docker network `ua-net`.
# Names: containers ua-*, volumes ua-*, helper files target/real-torrent/<tag>/.
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

SELFTEST=0; VARIANT=both; POS_IMAGE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --local-selftest) SELFTEST=1 ;;
    --variant) VARIANT="${2:-}"; shift ;;
    -h|--help) awk 'NR==1{next} /^#/{sub(/^# ?/,""); print; next} {exit}' "$0"; exit 0 ;;
    -*) echo "unknown argument $1 (see --help)"; exit 2 ;;
    *) [ -z "$POS_IMAGE" ] || { echo "only one image argument is allowed (got $POS_IMAGE and $1)"; exit 2; }
       POS_IMAGE="$1" ;;
  esac
  shift
done
# Default torrent (public acceptance test): Blender's Sintel, see the header. Its file hash is checked before use.
DEFAULT_INFOHASH=08ada5a7a6183aae1e09d831df6748d566095a10
DEFAULT_TORRENT_SHA256=4c8fdad0414b4767546a0f92fe3d660a66edc32471874e7a1cfa97120317b84a
case "$VARIANT" in both|seeder|webseed) ;; *) echo "bad --variant $VARIANT"; exit 2 ;; esac
IMPL="${IMPL:-both}"; case "$IMPL" in rust|ref|both) ;; *) echo "bad IMPL=$IMPL"; exit 2 ;; esac
DEADLINE="${DEADLINE:-1800}"
KEEP="${KEEP:-0}"
REF_IMAGE="${REF_IMAGE:-rusty-transmission/reference:4.1.4}"
RS_RUN_IMAGE="${RS_RUN_IMAGE:-rusty-transmission/dev:latest}"
DRIVER_IMAGE="${DRIVER_IMAGE:-$REF_IMAGE}"
BIN_DIR="${BIN_DIR:-target/linux/release}"
IMAGE="${POS_IMAGE:-${IMAGE:-}}"
DHT="${DHT:-1}"; PEX="${PEX:-1}"; LPD="${LPD:-0}"; UTP="${UTP:-1}"
if [ "$SELFTEST" = 1 ]; then
  DHT=0; PEX=0; LPD=0; UTP=0
  TAG="${TAG:-selftest-$VARIANT$([ "$IMPL" = both ] || echo "-$IMPL")}"
else
  TAG="${TAG:-$(date +%Y%m%d-%H%M%S)}"
fi
LOG="$root/ci-logs/real-torrent-$TAG.log"
WORK="$root/target/real-torrent/$TAG"
mkdir -p "$root/ci-logs"; rm -rf "$WORK"; mkdir -p "$WORK"; : >"$LOG"
exec > >(tee -a "$LOG") 2>&1

say() { echo "$(date -u +%H:%M:%S) $*"; }
CONTAINERS=(); VOLUMES=(); NET_CREATED=""; FAILS=()
fail() { FAILS+=("$1"); say "FAILURE: $1"; }

cleanup() {
  if [ "$KEEP" = 1 ]; then say "KEEP=1: leaving containers ${CONTAINERS[*]:-} volumes ${VOLUMES[*]:-} network ${NET_CREATED:-} behind"; return 0; fi
  [ ${#CONTAINERS[@]} -gt 0 ] && docker rm -f -v "${CONTAINERS[@]}" >/dev/null 2>&1
  [ ${#VOLUMES[@]} -gt 0 ] && docker volume rm -f "${VOLUMES[@]}" >/dev/null 2>&1
  [ -n "$NET_CREATED" ] && docker network rm "$NET_CREATED" >/dev/null 2>&1
  return 0
}
final() {   # final <exit-code>
  trap - EXIT
  cleanup
  if [ "$KEEP" != 1 ]; then
    local left; left=$(docker ps -a --format '{{.Names}}' 2>/dev/null | grep '^ua-' | tr '\n' ' ')
    [ -z "$left" ] || say "WARNING: leftover ua- containers: $left"
  fi
  sleep 1   # let the tee of the log drain, so that the verdict is the last line of the output
  if [ ${#FAILS[@]} -eq 0 ] && [ "$1" = 0 ]; then echo "REAL-TORRENT PASS"; else
    local IFS=';'; echo "REAL-TORRENT FAIL: ${FAILS[*]:-aborted (exit $1)}"; fi
  sleep 1
  [ ${#FAILS[@]} -eq 0 ] && [ "$1" = 0 ] && exit 0 || exit 1
}
trap 'final $?' EXIT
trap 'fail "interrupted (SIGINT)"; exit 130' INT
trap 'fail "terminated (SIGTERM)"; exit 143' TERM
trap 'fail "hangup (SIGHUP)"; exit 129' HUP
die() { fail "$1"; exit 1; }
track_c() { CONTAINERS+=("$1"); }
track_v() { VOLUMES+=("$1"); }

# ---------------------------------------------------------------- preflight
command -v docker >/dev/null || die "docker not found"
command -v python3 >/dev/null || die "python3 not found on the host (needed for torrent parsing and the result comparison)"
for img in "$REF_IMAGE" "$DRIVER_IMAGE"; do docker image inspect "$img" >/dev/null 2>&1 || die "image $img not found"; done
if [ -n "$IMAGE" ]; then
  docker image inspect "$IMAGE" >/dev/null 2>&1 || die "IMAGE $IMAGE not found"
  RS_DESC="image $IMAGE"
else
  case "$BIN_DIR" in /*) ;; *) BIN_DIR="$root/$BIN_DIR" ;; esac
  if [ "$IMPL" != ref ]; then
    [ -x "$BIN_DIR/transmission-daemon" ] || die "$BIN_DIR/transmission-daemon missing (scripts/dev.sh cargo build --release -p daemon -p utils)"
    docker image inspect "$RS_RUN_IMAGE" >/dev/null 2>&1 || die "image $RS_RUN_IMAGE not found"
  fi
  RS_DESC="$BIN_DIR/transmission-daemon ($(ls -l "$BIN_DIR/transmission-daemon" 2>/dev/null | awk '{print $5, $6, $7, $8}')) in $RS_RUN_IMAGE"
fi
leftover=$(docker ps -a --format '{{.Names}}' | grep -E '^ua-(tracker|web|seeder|ref|rs|rust|gen|drv)' | tr '\n' ' ')
[ -z "$leftover" ] || die "leftover containers $leftover from an earlier run (docker rm -f them)"
say "# real-torrent tag=$TAG selftest=$SELFTEST variant=$VARIANT impl=$IMPL deadline=${DEADLINE}s keep=$KEEP"
say "# git $(git rev-parse --short HEAD 2>/dev/null)  rust: $RS_DESC  reference: $REF_IMAGE ($(docker image inspect -f '{{.Id}}' "$REF_IMAGE" | cut -c1-19))"

# ---------------------------------------------------------------- network
if [ -n "${NETWORK:-}" ]; then
  NET="$NETWORK"
  docker network inspect "$NET" >/dev/null 2>&1 || die "NETWORK $NET does not exist"
elif [ "$SELFTEST" = 1 ]; then
  NET=ua-net
  docker network inspect "$NET" >/dev/null 2>&1 && die "network $NET already exists (earlier run? docker network rm ua-net)"
  docker network create --internal "$NET" >/dev/null || die "cannot create network $NET"
  NET_CREATED="$NET"
else
  NET="ua-real-$TAG"
  docker network create "$NET" >/dev/null || die "cannot create network $NET"
  NET_CREATED="$NET"
fi
INTERNAL=$(docker network inspect -f '{{.Internal}}' "$NET")
say "# network $NET internal=$INTERNAL created_by_script=$([ -n "$NET_CREATED" ] && echo yes || echo no)"
if [ "$SELFTEST" = 1 ] && [ "$INTERNAL" != true ]; then die "selftest network must be internal"; fi

# ---------------------------------------------------------------- helpers
HELPER="$root/tools/realtorrent/rt_driver.py"
host_py() { python3 -I "$HELPER" "$@"; }
DRV_MOUNTS=()
# drv NAME TIMEOUT args...: run the helper in a container on $NET (/work = $WORK, /payload = ua-payload in the selftest)
drv() {
  local name="ua-drv-$1" to="$2"; shift 2
  track_c "$name"
  local extra=(); [ "$SELFTEST" = 1 ] && extra=(-v ua-payload:/payload:ro)
  docker run --rm --name "$name" --network "$NET" -v "$WORK:/work" -v "$root/tools/realtorrent:/rtt:ro" \
    ${extra[@]+"${extra[@]}"} ${DRV_MOUNTS[@]+"${DRV_MOUNTS[@]}"} \
    --entrypoint timeout "$DRIVER_IMAGE" "$to" python3 -I /rtt/rt_driver.py "$@"
}
jget() { python3 -c 'import json,sys; print(json.loads(sys.argv[1])[sys.argv[2]])' "$1" "$2"; }

# ---------------------------------------------------------------- selftest environment
WEBSTATS=""
if [ "$SELFTEST" = 1 ]; then
  say "# selftest: generating payload and torrents"
  track_v ua-payload; docker volume create ua-payload >/dev/null
  track_c ua-gen
  gen=$(docker run --rm --name ua-gen --network "$NET" -v ua-payload:/payload -v "$WORK:/work" -v "$root/tools/realtorrent:/rtt:ro" \
        --entrypoint python3 "$REF_IMAGE" -I /rtt/rt_driver.py gen --payload /payload --out /work \
        --tracker http://ua-tracker:6969/announce --webseed http://ua-web:8080/) || die "payload generation failed"
  say "# generated: $gen"
  EXPECT_INFOHASH=$(jget "$gen" infohash)
  EXPECT_CHECKSUMS="$WORK/expect-checksums.txt"
  # negative test hook: UA_BAD_CHECKSUM=1 corrupts the first expected hash, the run must then FAIL
  [ "${UA_BAD_CHECKSUM:-0}" = 1 ] && sed -i.bak '2s/^sha256 ./sha256 x/' "$EXPECT_CHECKSUMS"
  if [ "$VARIANT" = seeder ]; then TORRENT_FILE="$WORK/noweb.torrent"; else TORRENT_FILE="$WORK/web.torrent"; fi
  track_c ua-tracker
  docker run -d --name ua-tracker --network "$NET" -v "$root/tools/swarm:/swarm:ro" -e TRACKER_INTERVAL=10 \
    --entrypoint python3 "$REF_IMAGE" /swarm/tracker.py >/dev/null || die "tracker did not start"
  if [ "$VARIANT" != seeder ]; then
    rate=0; [ "$VARIANT" = both ] && rate=400000   # both: slow web seed so that the seeder's peer connection carries data too
    track_c ua-web
    docker run -d --name ua-web --network "$NET" -v "$root/tools/swarm:/swarm:ro" -v ua-payload:/payload:ro \
      -e WEBSEED_ROOT=/payload -e WEBSEED_RATE=$rate --entrypoint python3 "$REF_IMAGE" /swarm/webseed.py >/dev/null || die "web seed server did not start"
    WEBSTATS="http://ua-web:8080"
  fi
  drv wait 90 wait http://ua-tracker:6969/stats ${WEBSTATS:+$WEBSTATS/_stats} || die "tracker/web seed not answering"
  if [ "$VARIANT" != webseed ]; then
    host_py settings --base "$root/docker/swarm/settings.json" --out "$WORK/settings-seeder.json" || die "settings"
    track_c ua-seeder; track_v ua-seeder-cfg
    docker run -d --name ua-seeder --network "$NET" -v ua-seeder-cfg:/cfg -v ua-payload:/dl -v "$WORK:/work:ro" \
      --entrypoint sh "$REF_IMAGE" -c 'mkdir -p /cfg && cp /work/settings-seeder.json /cfg/settings.json && exec transmission-daemon -f -g /cfg --log-level=info' >/dev/null \
      || die "seeder did not start"
    drv seed 200 seed --host ua-seeder --torrent "/work/$(basename "$TORRENT_FILE")" --tracker ua-tracker:6969 || die "seeder did not become ready"
  fi
else
  if [ -z "${TORRENT_URL:-}" ] && [ -z "${TORRENT_FILE:-}" ]; then
    TORRENT_FILE="$root/tools/realtorrent/sintel.torrent"
    [ -f "$TORRENT_FILE" ] || die "default torrent $TORRENT_FILE missing"
    got_sha=$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$TORRENT_FILE") \
      || die "cannot hash $TORRENT_FILE"
    [ "$got_sha" = "$DEFAULT_TORRENT_SHA256" ] || die "default torrent file sha256 $got_sha differs from the recorded $DEFAULT_TORRENT_SHA256"
    : "${EXPECT_INFOHASH:=$DEFAULT_INFOHASH}"
    say "# default torrent: Sintel (CC BY 3.0), $TORRENT_FILE"
  fi
  if [ -n "${TORRENT_URL:-}" ]; then
    command -v curl >/dev/null || die "curl not found (needed for TORRENT_URL)"
    say "# fetching $TORRENT_URL"
    curl -fsSL --max-time 60 -o "$WORK/input.torrent" "$TORRENT_URL" || die "cannot fetch TORRENT_URL"
    TORRENT_FILE="$WORK/input.torrent"
  fi
  [ -n "${TORRENT_FILE:-}" ] && [ -f "$TORRENT_FILE" ] || die "give TORRENT_URL or TORRENT_FILE (or --local-selftest)"
  [ -n "${EXPECT_INFOHASH:-}" ] || die "EXPECT_INFOHASH is required for TORRENT_URL/TORRENT_FILE"
fi

# ---------------------------------------------------------------- the torrent: info-hash first
cp "$TORRENT_FILE" "$WORK/the.torrent"
info=$(host_py info "$WORK/the.torrent") || die "cannot parse $TORRENT_FILE as a .torrent"
GOT_IH=$(jget "$info" infohash)
say "# torrent: $(python3 -c 'import json,sys; t=json.loads(sys.argv[1]); print("infohash=%s name=%r files=%d total=%d bytes piece=%d announce=%s webseeds=%d" % (t["infohash"], t["name"], len(t["files"]), t["total"], t["piece_length"], t["announce"] or "-", len(t["url_list"])))' "$info")"
EXPECT_IH_LC=$(echo "${EXPECT_INFOHASH:-}" | tr 'A-F' 'a-f')
[ "$GOT_IH" = "$EXPECT_IH_LC" ] || die "info-hash $GOT_IH differs from EXPECT_INFOHASH $EXPECT_IH_LC (nothing was added)"
say "# info-hash matches EXPECT_INFOHASH"
EXPECT_ARG=()
if [ -n "${EXPECT_CHECKSUMS:-}" ]; then
  [ -f "$EXPECT_CHECKSUMS" ] || die "EXPECT_CHECKSUMS $EXPECT_CHECKSUMS not found"
  cp "$EXPECT_CHECKSUMS" "$WORK/expect.txt"; EXPECT_ARG=(--expect-checksums /work/expect.txt)
  say "# EXPECT_CHECKSUMS: $(grep -cv '^[[:space:]]*\(#\|$\)' "$WORK/expect.txt") entries"
fi

# ---------------------------------------------------------------- one implementation
RESULTS=()
run_impl() {   # run_impl rust|ref
  local impl="$1" c="ua-$1" image daemon mounts=() env=() rc ec
  local cfgv="ua-$1-cfg" dlv="ua-$1-dl"
  say "# ==== $impl"
  host_py settings --base "$root/docker/swarm/settings.json" --out "$WORK/settings-$impl.json" \
    --dht "$DHT" --pex "$PEX" --lpd "$LPD" --utp "$UTP" || { fail "$impl: settings"; return; }
  if [ "$impl" = rust ]; then
    env=(-e RUST_BACKTRACE=1)
    if [ -n "$IMAGE" ]; then image="$IMAGE"; daemon=transmission-daemon
    else image="$RS_RUN_IMAGE"; daemon=/rt/transmission-daemon; mounts=(-v "$BIN_DIR:/rt:ro"); fi
  else image="$REF_IMAGE"; daemon=transmission-daemon; fi
  track_c "$c"; track_v "$cfgv"; track_v "$dlv"
  docker volume create "$dlv" >/dev/null; docker volume create "$cfgv" >/dev/null
  if [ "$impl" = rust ] && [ -n "$IMAGE" ]; then
    # P5-U2: a non-root image (USER 1000:1000) cannot write to fresh root-owned named volumes: hand them to the image's user
    local iu; iu=$(docker image inspect -f '{{.Config.User}}' "$image" 2>/dev/null)
    case "$iu" in ""|0|0:*|root|root:*) ;; *)
      docker run --rm --user 0:0 -v "$cfgv:/cfg" -v "$dlv:/dl" --entrypoint chown "$image" "$iu" /cfg /dl >/dev/null \
        || { fail "$impl: cannot prepare the volumes for $image (user $iu)"; return; } ;;
    esac
  fi
  docker run -d --name "$c" --network "$NET" -v "$cfgv:/cfg" -v "$dlv:/dl" -v "$WORK:/work:ro" \
    ${mounts[@]+"${mounts[@]}"} ${env[@]+"${env[@]}"} -e DAEMON="$daemon" --entrypoint sh "$image" \
    -c 'mkdir -p /cfg && cp /work/settings-'"$impl"'.json /cfg/settings.json && exec "$DAEMON" -f -g /cfg --log-level=info' >/dev/null \
    || { fail "$impl: container did not start"; return; }
  DRV_MOUNTS=(-v "$dlv:/dl:ro")
  drv "$impl" $((DEADLINE + 900)) run --host "$c" --label "$impl" --torrent /work/the.torrent --out "/work/result-$impl.json" \
    --deadline "$DEADLINE" --expect-infohash "$EXPECT_IH_LC" ${EXPECT_ARG[@]+"${EXPECT_ARG[@]}"} \
    ${WEBSTATS:+--webstats "$WEBSTATS"}
  rc=$?
  DRV_MOUNTS=()
  [ $rc = 0 ] && [ -f "$WORK/result-$impl.json" ] && RESULTS+=("/work/result-$impl.json")
  [ $rc = 0 ] || fail "$impl: download/verify checks failed (driver exit $rc, see the CHECK FAIL lines above)"
  # graceful stop: SIGTERM to the daemon (PID 1), exit code must be 0
  docker stop -t 60 "$c" >/dev/null 2>&1
  ec=$(docker inspect -f '{{.State.ExitCode}}' "$c" 2>/dev/null)
  say "daemon $impl exit code after SIGTERM: $ec (oom=$(docker inspect -f '{{.State.OOMKilled}}' "$c" 2>/dev/null))"
  [ "$ec" = 0 ] || fail "$impl: daemon exit code $ec after SIGTERM (expected 0)"
  say "---- $impl daemon log (last 40 lines)"; docker logs "$c" 2>&1 | tail -40; say "---- end of $impl daemon log"
  docker rm -f -v "$c" >/dev/null 2>&1; docker volume rm -f "$cfgv" "$dlv" >/dev/null 2>&1
}

case "$IMPL" in rust) order=(rust) ;; ref) order=(ref) ;; both) order=(ref rust) ;; esac
for i in "${order[@]}"; do run_impl "$i"; done

# ---------------------------------------------------------------- compare
if [ ${#order[@]} = 2 ] && [ ${#RESULTS[@]} = 2 ]; then
  say "# ==== compare"
  out=$(host_py compare "$WORK/result-ref.json" "$WORK/result-rust.json"); crc=$?
  say "$out"
  [ $crc = 0 ] || fail "SHA-256 of the downloaded files differs between the reference and the Rust daemon"
elif [ ${#order[@]} = 2 ]; then
  fail "cannot compare: an implementation did not complete"
fi
exit 0
