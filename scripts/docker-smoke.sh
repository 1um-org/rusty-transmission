#!/usr/bin/env bash
# Phase 5 (P5-U2): CI smoke test of one daemon image. Last line `DOCKER-SMOKE PASS` or `DOCKER-SMOKE FAIL: <reason>`
# (exit 0 / 1). Log: ci-logs/docker-smoke-p5-<tag>.log (<tag> = the image tag).
#
#   scripts/docker-smoke.sh [IMAGE]        default rusty-transmission/transmission:latest (or IMAGE=<ref> in the env)
#   PLATFORM=linux/amd64|linux/arm64       optional: passed to every `docker run --platform`, and the image architecture must match
#
# Steps (each prints `STEP n ...` and `ok` / `FAIL` lines):
#   1 image: runs as uid 1000 (not root), architecture equals PLATFORM when given
#   1b SBOM: label org.rusty-transmission.sbom-file, /usr/share/doc/transmission/sbom.cdx.json is CycloneDX 1.5 JSON, lists daemon and libc, component counts
#   2 a fresh `docker run` with the three volumes (/config /downloads /watch) becomes `healthy` within 120 s
#   3 web UI: GET /transmission/web/ is 200 with Transmission's index.html, a JS asset is 200 (from a helper container)
#   4 `transmission-remote -l` and `-si` answer inside the container and from a second container of the image on the network
#   5 env: TR_SETTING_* overrides are visible via session-get; TRANSMISSION_RPC_USERNAME/PASSWORD -> unauthenticated RPC
#     401, wrong password 401, authenticated 200, the container stays healthy
#   5b more image cases: a wrong-typed TR_SETTING_* value stops the container with a clear message; a mounted settings.json
#     (authentication in the file only) keeps working, healthy, with env overrides on top; `--user 4242:4242` runs healthy
#   5c PUID/PGID guard: -e PUID=4242 -e PGID=4242 as the default user exits 1 with a message pointing to --user; PUID=1000 PGID=1000
#     is healthy; --user 4242:4242 -e PUID=4242 -e PGID=4242 is healthy
#   6 `docker stop` -> exit code 0 within 10 s, settings.json (with a changed setting) persisted on the volume, a new
#     container on the same volumes is healthy again and still has the setting
#   7 download: IMAGE=<image> IMPL=both scripts/real-torrent.sh --local-selftest must print REAL-TORRENT PASS
#   8 seed-on: the image container (fresh volumes) seeds a generated multi-file torrent on an internal network; a C++
#     reference daemon (leecher) downloads it completely from it alone (no web seed, no other peer), its files' SHA-256
#     equal the payload's, and the image daemon's uploadedEver covers the whole payload
#   9 image to image: a second image container, fresh volumes, its own entrypoint and default settings (no overrides), gets the
#     torrent via RPC and downloads it from the image seeder into its default download-dir; checksums verified, files owned by 1000
# Everything runs on an internal Docker network. Names: p5-smoke-<run>-* (<run> is unique per run); containers, volumes and
# network are removed on every exit path. On a failure (or KEEP=1) the work dir (torrents, results, driver output) is
# copied to ci-logs/docker-smoke-p5-<tag>.work/. Helpers (python3, tracker, reference daemon) come from REF_IMAGE
# (rusty-transmission/reference:4.1.4). SKIP_SELFTEST=1 skips step 7 (debugging only; the run is then a FAIL).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

IMAGE="${1:-${IMAGE:-rusty-transmission/transmission:latest}}"
PLATFORM="${PLATFORM:-}"
REF_IMAGE="${REF_IMAGE:-rusty-transmission/reference:4.1.4}"
SKIP_SELFTEST="${SKIP_SELFTEST:-0}"
case "$PLATFORM" in ""|linux/amd64|linux/arm64) ;; *) echo "bad PLATFORM=$PLATFORM (linux/amd64 or linux/arm64)"; exit 2 ;; esac
PLAT=(); [ -n "$PLATFORM" ] && PLAT=(--platform "$PLATFORM")
tag="${IMAGE##*/}"; case "$tag" in *:*) tag="${tag##*:}" ;; *) tag=latest ;; esac
tag=$(printf '%s' "$tag" | tr -c 'A-Za-z0-9._-' '_')
RUN="$(date +%H%M%S)$$"
P="p5-smoke-$RUN"
LBL="p5-smoke-run=$RUN"
LOG="$root/ci-logs/docker-smoke-p5-$tag.log"
WORK="$root/target/docker-smoke/$RUN"
KEEPDIR="$root/ci-logs/docker-smoke-p5-$tag.work"
mkdir -p "$root/ci-logs" "$WORK"; : >"$LOG"
exec > >(tee -a "$LOG") 2>&1

say() { echo "$(date -u +%H:%M:%S) $*"; }
FAILS=(); NET=""
fail() { FAILS+=("$1"); say "FAIL: $1"; }
okay() { say "ok: $1"; }
die() { fail "$1"; exit 1; }

cleanup() {
  local ids
  ids=$(docker ps -aq --filter "label=$LBL" 2>/dev/null); [ -z "$ids" ] || docker rm -f -v $ids >/dev/null 2>&1
  ids=$(docker ps -aq --filter "name=^${P}-" 2>/dev/null); [ -z "$ids" ] || docker rm -f -v $ids >/dev/null 2>&1
  ids=$(docker volume ls -q --filter "label=$LBL" 2>/dev/null); [ -z "$ids" ] || docker volume rm -f $ids >/dev/null 2>&1
  [ -z "$NET" ] || docker network rm "$NET" >/dev/null 2>&1
  rm -rf "$KEEPDIR" 2>/dev/null
  if [ ${#FAILS[@]} -gt 0 ] || [ "${KEEP:-0}" = 1 ]; then mkdir -p "$KEEPDIR" && cp -R "$WORK"/. "$KEEPDIR"/ 2>/dev/null; fi
  rm -rf "$WORK" 2>/dev/null
  return 0
}
final() {   # final <exit-code>
  trap - EXIT
  cleanup
  local left; left=$(docker ps -a --format '{{.Names}}' 2>/dev/null | grep "^${P}-" | tr '\n' ' ')
  left="$left$(docker volume ls -q 2>/dev/null | grep "^${P}-" | tr '\n' ' ')$(docker network ls --format '{{.Name}}' 2>/dev/null | grep "^${P}-" | tr '\n' ' ')"
  [ -z "${left// /}" ] || { say "WARNING: left behind: $left"; FAILS+=("cleanup left $left"); }
  sleep 1   # let the tee of the log drain, so that the verdict is the last line of the output
  if [ ${#FAILS[@]} -eq 0 ] && [ "$1" = 0 ]; then echo "DOCKER-SMOKE PASS"; sleep 1; exit 0; fi
  local IFS=';'; echo "DOCKER-SMOKE FAIL: ${FAILS[*]:-aborted (exit $1)}"; sleep 1; exit 1
}
trap 'final $?' EXIT
trap 'fail "interrupted (SIGINT)"; exit 130' INT
trap 'fail "terminated (SIGTERM)"; exit 143' TERM
trap 'fail "hangup (SIGHUP)"; exit 129' HUP

# docker run for the image under test; every long-lived container carries the run label
img_run() { docker run ${PLAT[@]+"${PLAT[@]}"} --label "$LBL" "$@"; }
# helper (reference image: python3, timeout) on the test network: HTTP/RPC probes
helper() {   # helper <timeout-secs> <smoke_http.py args...>
  local to="$1"; shift
  docker run --rm --label "$LBL" --network "$NET" -v "$root/tools/realtorrent:/rtt:ro" -v "$root/upstream/web/public_html:/ui:ro" \
    --entrypoint timeout "$REF_IMAGE" "$to" python3 -I /rtt/smoke_http.py "$@"
}
DRV_ARGS=()
drv() {      # drv <name> <timeout> <rt_driver args...>; extra docker args in DRV_ARGS
  local name="$P-drv-$1" to="$2"; shift 2
  docker run --rm --name "$name" --label "$LBL" --network "$NET" -v "$WORK:/work" -v "$root/tools/realtorrent:/rtt:ro" \
    ${DRV_ARGS[@]+"${DRV_ARGS[@]}"} --entrypoint timeout "$REF_IMAGE" "$to" python3 -I /rtt/rt_driver.py "$@"
}
health() { docker inspect -f '{{if .State.Health}}{{.State.Health.Status}}{{else}}nohealth{{end}}' "$1" 2>/dev/null; }
running() { [ "$(docker inspect -f '{{.State.Running}}' "$1" 2>/dev/null)" = true ]; }
wait_healthy() {   # wait_healthy <container> -> 0 when healthy within 120 s
  local c="$1" i st=""
  for i in $(seq 1 60); do
    st=$(health "$c")
    [ "$st" = healthy ] && { say "$c healthy after ~$((i * 2 - 2)) s"; return 0; }
    running "$c" || { say "$c is not running (health=$st)"; return 1; }
    sleep 2
  done
  say "$c not healthy after 120 s (health=$st)"; return 1
}
rpc() {      # rpc <container> <method> [smoke_http.py rpc options...]   (against http://<container>:9091)
  local c="$1" m="$2"; shift 2
  helper 60 rpc "http://$c:9091" "$m" "$@"
}
vol() { docker volume create --label "$LBL" "$1" >/dev/null; }
logs_tail() { say "---- $1 log (last 25 lines)"; docker logs "$1" 2>&1 | tail -25; say "---- end of $1 log"; }

# ---------------------------------------------------------------- preflight
command -v docker >/dev/null || die "docker not found"
command -v python3 >/dev/null || die "python3 not found on the host"
command -v jq >/dev/null || die "jq not found on the host"
docker image inspect "$IMAGE" >/dev/null 2>&1 || die "image $IMAGE not found"
docker image inspect "$REF_IMAGE" >/dev/null 2>&1 || die "helper image $REF_IMAGE not found"
say "# docker-smoke image=$IMAGE platform=${PLATFORM:-native} run=$RUN git=$(git rev-parse --short HEAD 2>/dev/null)"
say "# image id $(docker image inspect -f '{{.Id}}' "$IMAGE" | cut -c1-19) size $(docker image inspect -f '{{.Size}}' "$IMAGE") bytes; host $(uname -m)"
NET="$P-net"
docker network create --internal --label "$LBL" "$NET" >/dev/null || die "cannot create network $NET"

# ---------------------------------------------------------------- 1 non-root, architecture
say "STEP 1 non-root user, architecture"
iuser=$(docker image inspect -f '{{.Config.User}}' "$IMAGE")
iarch=$(docker image inspect -f '{{.Architecture}}' "$IMAGE")
say "image Config.User=$iuser Architecture=$iarch"
uid=$(img_run --rm "$IMAGE" id -u 2>&1); gid=$(img_run --rm "$IMAGE" id -g 2>&1)
if [ "$uid" = 1000 ] && [ "$gid" = 1000 ]; then okay "docker run IMAGE id -> uid=$uid gid=$gid"; else fail "step 1: image runs as uid=$uid gid=$gid, expected 1000:1000"; fi
case "$iuser" in 1000|1000:1000|transmission|transmission:transmission) okay "Config.User is $iuser" ;; *) fail "step 1: Config.User is '$iuser', not a fixed non-root user" ;; esac
march=$(img_run --rm "$IMAGE" uname -m 2>&1)
if [ -n "$PLATFORM" ]; then
  want="${PLATFORM#linux/}"
  case "$want" in amd64) wantm=x86_64 ;; arm64) wantm=aarch64 ;; esac
  if [ "$iarch" = "$want" ]; then okay "image architecture $iarch equals PLATFORM $PLATFORM"; else fail "step 1: image architecture $iarch differs from PLATFORM $PLATFORM"; fi
  if [ "$march" = "$wantm" ]; then okay "uname -m inside the container: $march"; else fail "step 1: uname -m is '$march', expected $wantm"; fi
else
  okay "no PLATFORM given: image architecture $iarch, uname -m $march"
fi

# ---------------------------------------------------------------- 1b SBOM (HK-16)
say "STEP 1b CycloneDX SBOM: file, label, content"
sbomf=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.sbom-file"}}' "$IMAGE" 2>/dev/null)
if [ "$sbomf" = /usr/share/doc/transmission/sbom.cdx.json ]; then okay "label org.rusty-transmission.sbom-file=$sbomf"; else fail "step 1b: label org.rusty-transmission.sbom-file is '$sbomf'"; fi
sbom=$(img_run --rm --entrypoint cat "$IMAGE" /usr/share/doc/transmission/sbom.cdx.json 2>/dev/null)
if [ -n "$sbom" ]; then okay "SBOM file exists in the image ($(printf '%s' "$sbom" | wc -c | tr -d ' ') bytes)"; else fail "step 1b: /usr/share/doc/transmission/sbom.cdx.json missing or empty"; fi
if printf '%s' "$sbom" | jq -e '.bomFormat == "CycloneDX" and .specVersion == "1.5"' >/dev/null 2>&1; then okay "SBOM is CycloneDX 1.5 JSON"; else fail "step 1b: SBOM is not CycloneDX 1.5 JSON"; fi
if printf '%s' "$sbom" | jq -e '[.components[].name] as $n | ($n | index("daemon")) != null and ($n | index("libc")) != null' >/dev/null 2>&1; then okay "SBOM lists daemon and a dependency crate (libc)"; else fail "step 1b: SBOM lacks daemon or libc"; fi
ncrate=$(printf '%s' "$sbom" | jq '[.components[] | select(((.purl // "") | startswith("pkg:deb/")) | not)] | length' 2>/dev/null)
ndeb=$(printf '%s' "$sbom" | jq '[.components[] | select((.purl // "") | startswith("pkg:deb/"))] | length' 2>/dev/null)
say "SBOM components: $ncrate Rust crates (incl. workspace), $ndeb Debian packages"
if [ "${ncrate:-0}" -ge 10 ] && [ "${ndeb:-0}" -ge 10 ]; then okay "SBOM component count plausible (crates >= 10, Debian packages >= 10)"; else fail "step 1b: SBOM component count implausible (crates=$ncrate deb=$ndeb)"; fi
if printf '%s' "$sbom" | jq -e '[.components[]["bom-ref"]] | (length > 0) and (length == (unique | length))' >/dev/null 2>&1; then okay "all bom-refs are unique (keyed by package id)"; else fail "step 1b: duplicate bom-refs"; fi

# ---------------------------------------------------------------- 2 healthy with the three volumes
say "STEP 2 fresh run with /config /downloads /watch becomes healthy"
C1="$P-main"
for v in cfg dl watch; do vol "$P-$v"; done
img_run -d --name "$C1" --network "$NET" -v "$P-cfg:/config" -v "$P-dl:/downloads" -v "$P-watch:/watch" "$IMAGE" >/dev/null \
  || die "step 2: container did not start"
if wait_healthy "$C1"; then okay "step 2: healthy"; else logs_tail "$C1"; die "step 2: $C1 did not become healthy"; fi
if [ "$(docker exec "$C1" id -u)" = 1000 ]; then okay "running container: id -u = 1000"; else fail "step 1: container user is not uid 1000"; fi
if [ "$(docker exec "$C1" sh -c 'stat -c %u /proc/1')" = 1000 ]; then okay "PID 1 (entrypoint/daemon) owned by uid 1000"; else fail "step 1: PID 1 is not owned by uid 1000"; fi
if docker exec "$C1" sh -c 'test -s /config/settings.json && test -d /downloads && test -d /watch'; then okay "settings.json written to /config"; else fail "step 2: settings.json missing in /config"; fi

# ---------------------------------------------------------------- 3 web UI
say "STEP 3 web UI"
out=$(helper 90 webui "http://$C1:9091" --ui /ui 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ]; then okay "step 3: web UI index.html and a JS asset served (200)"; else fail "step 3: web UI check failed"; fi

# ---------------------------------------------------------------- 4 transmission-remote
say "STEP 4 transmission-remote"
out=$(docker exec "$C1" transmission-remote 127.0.0.1:9091 -l 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ] && grep -q '^ *ID ' <<<"$out" && grep -q '^Sum:' <<<"$out"; then okay "in container: -l answers"; else fail "step 4: transmission-remote -l inside the container (rc $rc)"; fi
out=$(docker exec "$C1" transmission-remote 127.0.0.1:9091 -si 2>&1); rc=$?; echo "$out" | head -12
if [ $rc = 0 ] && grep -q 'Daemon version' <<<"$out"; then okay "in container: -si answers"; else fail "step 4: transmission-remote -si inside the container (rc $rc)"; fi
out=$(img_run --rm --network "$NET" "$IMAGE" transmission-remote "$C1:9091" -l 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ] && grep -q '^ *ID ' <<<"$out"; then okay "second container: -l against $C1 answers"; else fail "step 4: transmission-remote -l from a second container (rc $rc)"; fi
out=$(img_run --rm --network "$NET" "$IMAGE" transmission-remote "$C1:9091" -si 2>&1); rc=$?; echo "$out" | head -4
if [ $rc = 0 ] && grep -q 'Daemon version' <<<"$out"; then okay "second container: -si against $C1 answers"; else fail "step 4: transmission-remote -si from a second container (rc $rc)"; fi

# ---------------------------------------------------------------- 5 env handling
say "STEP 5 environment: TR_SETTING_*, TRANSMISSION_RPC_USERNAME/PASSWORD"
C2="$P-env"; PW="s3cret-$RUN"
for v in cfg2 dl2 watch2; do vol "$P-$v"; done
img_run -d --name "$C2" --network "$NET" -v "$P-cfg2:/config" -v "$P-dl2:/downloads" -v "$P-watch2:/watch" \
  -e TR_SETTING_SPEED_LIMIT_DOWN=123 -e TR_SETTING_PEER_LIMIT_GLOBAL=77 -e TR_SETTING_DHT_ENABLED=false \
  -e TRANSMISSION_RPC_USERNAME=smoke -e "TRANSMISSION_RPC_PASSWORD=$PW" "$IMAGE" >/dev/null || die "step 5: env container did not start"
if wait_healthy "$C2"; then okay "step 5: env container healthy (authentication on)"; else logs_tail "$C2"; fail "step 5: env container not healthy"; fi
out=$(rpc "$C2" session-get --expect-status 401 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ]; then okay "unauthenticated RPC -> 401"; else fail "step 5: unauthenticated RPC did not answer 401 ($out)"; fi
out=$(rpc "$C2" session-get --user smoke --pw wrong --expect-status 401 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ]; then okay "wrong password -> 401"; else fail "step 5: wrong password did not answer 401 ($out)"; fi
out=$(rpc "$C2" session-get --user smoke --pw "$PW" 2>&1); rc=$?; echo "$out" | head -1
if [ $rc = 0 ]; then okay "authenticated RPC -> 200"; else fail "step 5: authenticated RPC failed"; fi
for kv in speed-limit-down=123 peer-limit-global=77 dht-enabled=false; do
  k="${kv%%=*}"; want="${kv#*=}"
  got=$(rpc "$C2" session-get --user smoke --pw "$PW" --key "$k" 2>&1 | sed -n 2p)
  if [ "$got" = "$want" ]; then okay "session-get $k = $got"; else fail "step 5: session-get $k is '$got', expected $want"; fi
done
# the authentication settings are not part of session-get for clients: read them from settings.json on the volume
sj=$(docker exec "$C2" cat /config/settings.json 2>&1)
if jq -e '(.["rpc-authentication-required"] // .rpc_authentication_required) == true and (.["rpc-username"] // .rpc_username) == "smoke"' <<<"$sj" >/dev/null 2>&1; then
  okay "settings.json: rpc-authentication-required true, rpc-username smoke"
else fail "step 5: settings.json lacks the authentication settings"; fi
out=$(docker exec -e "TR_AUTH=smoke:$PW" "$C2" transmission-remote 127.0.0.1:9091 -ne -si 2>&1); rc=$?
grep -i 'limit' <<<"$out" | head -4
if [ $rc = 0 ] && grep -q 'Download speed limit' <<<"$out"; then okay "transmission-remote -ne -si works with credentials"; else echo "$out" | head -20; fail "step 5: transmission-remote -ne -si (rc $rc)"; fi
out=$(docker exec "$C2" transmission-remote 127.0.0.1:9091 -l 2>&1); rc=$?
if [ $rc != 0 ] && grep -qi '401\|nauthorized' <<<"$out"; then okay "transmission-remote without credentials is refused (401)"; else fail "step 5: transmission-remote without credentials was not refused (rc $rc: $out)"; fi
# healthcheck.sh derives its credentials from TRANSMISSION_RPC_* in the container env: right ones pass, wrong ones fail (401 is
# only tolerated when no credentials are known at all)
if docker exec "$C2" /usr/local/bin/healthcheck.sh >/dev/null 2>&1; then okay "healthcheck.sh with the derived credentials exits 0"; else fail "step 5: healthcheck.sh failed with the derived credentials"; fi
if docker exec -e TRANSMISSION_RPC_PASSWORD=wrong "$C2" /usr/local/bin/healthcheck.sh >/dev/null 2>&1; then fail "step 5: healthcheck.sh passed with a wrong password (vacuous check)"; else okay "healthcheck.sh with a wrong password exits non-zero"; fi
if docker exec -e TR_AUTH=smoke:wrong "$C2" /usr/local/bin/healthcheck.sh >/dev/null 2>&1; then fail "step 5: healthcheck.sh passed with a wrong TR_AUTH"; else okay "healthcheck.sh with a wrong TR_AUTH exits non-zero"; fi
if docker exec -e TRANSMISSION_RPC_USERNAME= -e TRANSMISSION_RPC_PASSWORD= "$C2" /usr/local/bin/healthcheck.sh >/dev/null 2>&1; then okay "healthcheck.sh without credentials: 401 counts as alive"; else fail "step 5: healthcheck.sh without credentials failed on a 401"; fi
pwv=$(docker exec "$C2" jq -r '.["rpc-password"] // .rpc_password' /config/settings.json 2>&1)
case "$pwv" in "$PW") fail "step 5: rpc-password stored in plain text in settings.json" ;; "{"*) okay "rpc-password is stored salted-hashed" ;; *) fail "step 5: unexpected rpc-password value in settings.json" ;; esac
sleep 3
if [ "$(health "$C2")" = healthy ]; then okay "still healthy"; else fail "step 5: $C2 no longer healthy"; fi
docker rm -f -v "$C2" >/dev/null 2>&1

# ---------------------------------------------------------------- 5b more image cases
say "STEP 5b wrong-typed env value, mounted settings.json, --user override"
bounded() { perl -e 'alarm shift; exec @ARGV' "$@"; }
for e in "TR_SETTING_DHT_ENABLED=no|TR_SETTING_DHT_ENABLED: expects a boolean" "TR_SETTING_PEER_LIMIT_GLOBAL=abc|TR_SETTING_PEER_LIMIT_GLOBAL: expects a number"; do
  out=$(bounded 60 docker run ${PLAT[@]+"${PLAT[@]}"} --label "$LBL" --rm -e "${e%%|*}" "$IMAGE" 2>&1); rc=$?
  if [ $rc = 1 ] && grep -q "${e#*|}" <<<"$out"; then okay "${e%%|*}: container refuses to start (exit 1, message names the variable)"
  else fail "step 5b: ${e%%|*} was not refused (rc $rc: $(head -c 300 <<<"$out"))"; fi
done
# a volume that already holds a settings.json (authentication in the file only), made writable for uid 1000
for v in cfg3 dl3 watch3; do vol "$P-$v"; done
img_run --rm --user 0:0 -v "$P-cfg3:/config" -v "$P-dl3:/downloads" -v "$P-watch3:/watch" --entrypoint sh "$IMAGE" -c \
  'printf "%s" "{\"rpc-authentication-required\":true,\"rpc-username\":\"mnt\",\"rpc-password\":\"mntpw\",\"rpc-whitelist-enabled\":false,\"rpc-bind-address\":\"0.0.0.0\",\"speed-limit-down\":11,\"speed-limit-down-enabled\":true}" > /config/settings.json && chown -R 1000:1000 /config /downloads /watch' \
  || die "step 5b: cannot prepare the mounted-settings volume"
C3="$P-mounted"
img_run -d --name "$C3" --network "$NET" -v "$P-cfg3:/config" -v "$P-dl3:/downloads" -v "$P-watch3:/watch" -e TR_SETTING_SPEED_LIMIT_DOWN=55 "$IMAGE" >/dev/null \
  || die "step 5b: mounted-settings container did not start"
if wait_healthy "$C3"; then okay "mounted settings.json with authentication in the file: healthy (401 counts as alive)"; else logs_tail "$C3"; fail "step 5b: mounted-settings container not healthy"; fi
out=$(rpc "$C3" session-get --expect-status 401 2>&1); rc=$?
if [ $rc = 0 ]; then okay "mounted settings.json: unauthenticated RPC -> 401"; else fail "step 5b: mounted settings.json authentication not in force ($out)"; fi
out=$(rpc "$C3" session-get --user mnt --pw mntpw --key speed-limit-down 2>&1 | sed -n 2p)
if [ "$out" = 55 ]; then okay "mounted settings.json: login from the file works, TR_SETTING_SPEED_LIMIT_DOWN (55) beats the file's 11"; else fail "step 5b: mounted settings.json: speed-limit-down is '$out', expected 55"; fi
docker rm -f -v "$C3" >/dev/null 2>&1
# --user override with volumes owned by that uid (a file first: Docker re-initialises the owner of an empty volume at every mount)
for v in cfg4 dl4 watch4; do vol "$P-$v"; done
img_run --rm --user 0:0 -v "$P-cfg4:/config" -v "$P-dl4:/downloads" -v "$P-watch4:/watch" --entrypoint sh "$IMAGE" \
  -c 'touch /config/.k /downloads/.k /watch/.k && chown -R 4242:4242 /config /downloads /watch' \
  || die "step 5b: cannot prepare the --user volumes"
C4="$P-user"
img_run -d --name "$C4" --user 4242:4242 --network "$NET" -v "$P-cfg4:/config" -v "$P-dl4:/downloads" -v "$P-watch4:/watch" "$IMAGE" >/dev/null \
  || die "step 5b: --user container did not start"
if wait_healthy "$C4"; then okay "--user 4242:4242 with volumes owned by 4242: healthy"; else logs_tail "$C4"; fail "step 5b: --user container not healthy"; fi
if [ "$(docker exec "$C4" id -u)" = 4242 ] && docker exec "$C4" sh -c 'test -s /config/settings.json'; then okay "--user: runs as 4242, settings.json written"; else fail "step 5b: --user container is not uid 4242 or has no settings.json"; fi
docker rm -f -v "$C4" >/dev/null 2>&1

# ---------------------------------------------------------------- 5c PUID/PGID guard (HK-15)
say "STEP 5c PUID/PGID: different from the running user -> exit 1 pointing to --user; equal -> accepted"
out=$(bounded 60 docker run ${PLAT[@]+"${PLAT[@]}"} --label "$LBL" --rm -e PUID=4242 -e PGID=4242 "$IMAGE" 2>&1); rc=$?
if [ $rc = 1 ] && grep -q 'PUID/PGID' <<<"$out" && grep -q -e '--user' <<<"$out"; then okay "PUID=4242 PGID=4242 as the default user: exit 1, message points to --user"
else fail "step 5c: PUID=4242/PGID=4242 was not refused with a --user message (rc $rc: $(head -c 300 <<<"$out"))"; fi
for v in cfg5 dl5 watch5; do vol "$P-$v"; done
C5="$P-puid"
img_run -d --name "$C5" --network "$NET" -v "$P-cfg5:/config" -v "$P-dl5:/downloads" -v "$P-watch5:/watch" -e PUID=1000 -e PGID=1000 "$IMAGE" >/dev/null \
  || die "step 5c: PUID=1000 container did not start"
if wait_healthy "$C5"; then okay "PUID=1000 PGID=1000 (equal to the image user): healthy"; else logs_tail "$C5"; fail "step 5c: PUID=1000/PGID=1000 container not healthy"; fi
docker rm -f -v "$C5" >/dev/null 2>&1
for v in cfg6 dl6 watch6; do vol "$P-$v"; done
img_run --rm --user 0:0 -v "$P-cfg6:/config" -v "$P-dl6:/downloads" -v "$P-watch6:/watch" --entrypoint sh "$IMAGE" \
  -c 'touch /config/.k /downloads/.k /watch/.k && chown -R 4242:4242 /config /downloads /watch' \
  || die "step 5c: cannot prepare the --user volumes"
C6="$P-puid-user"
img_run -d --name "$C6" --user 4242:4242 --network "$NET" -v "$P-cfg6:/config" -v "$P-dl6:/downloads" -v "$P-watch6:/watch" -e PUID=4242 -e PGID=4242 "$IMAGE" >/dev/null \
  || die "step 5c: --user 4242 + PUID=4242 container did not start"
if wait_healthy "$C6"; then okay "--user 4242:4242 with PUID=4242 PGID=4242: healthy"; else logs_tail "$C6"; fail "step 5c: --user 4242 + PUID/PGID container not healthy"; fi
docker rm -f -v "$C6" >/dev/null 2>&1

# ---------------------------------------------------------------- 6 clean stop, persistence, restart
say "STEP 6 clean stop, persistence, restart on the same volumes"
out=$(rpc "$C1" session-set --args '{"speed-limit-up":321,"speed-limit-up-enabled":true}' 2>&1); rc=$?; echo "$out"
if [ $rc = 0 ]; then okay "session-set speed-limit-up=321"; else fail "step 6: session-set failed"; fi
t0=$(date +%s); docker stop -t 10 "$C1" >/dev/null 2>&1; t1=$(date +%s)
ec=$(docker inspect -f '{{.State.ExitCode}}' "$C1"); oom=$(docker inspect -f '{{.State.OOMKilled}}' "$C1")
say "docker stop: exit code $ec, $((t1 - t0)) s, oom=$oom"
if [ "$ec" = 0 ]; then okay "exit code 0 after docker stop"; else fail "step 6: exit code $ec after docker stop (expected 0)"; logs_tail "$C1"; fi
if [ $((t1 - t0)) -le 10 ]; then okay "stopped within 10 s ($((t1 - t0)) s)"; else fail "step 6: docker stop took $((t1 - t0)) s"; fi
sj=$(img_run --rm -v "$P-cfg:/config:ro" "$IMAGE" sh -c 'cat /config/settings.json' 2>&1)
if jq -e '(.["speed-limit-up"] // .speed_limit_up) == 321 and ((.["speed-limit-up-enabled"] // .speed_limit_up_enabled) == true)' <<<"$sj" >/dev/null 2>&1; then
  okay "settings.json on the volume holds speed-limit-up 321 (enabled)"
else fail "step 6: settings.json on the volume lacks the saved setting"; echo "$sj" | head -40; fi
docker rm -f -v "$C1" >/dev/null 2>&1
C1B="$P-again"
img_run -d --name "$C1B" --network "$NET" -v "$P-cfg:/config" -v "$P-dl:/downloads" -v "$P-watch:/watch" "$IMAGE" >/dev/null \
  || fail "step 6: restart container did not start"
if wait_healthy "$C1B"; then okay "step 6: restarted on the same volumes, healthy"; else logs_tail "$C1B"; fail "step 6: restart not healthy"; fi
v=$(rpc "$C1B" session-get --key speed-limit-up 2>&1); echo "$v"
if grep -qx 321 <<<"$v"; then okay "restarted daemon reports speed-limit-up 321"; else fail "step 6: setting not kept after restart ($v)"; fi
docker rm -f -v "$C1B" >/dev/null 2>&1

# ---------------------------------------------------------------- 7 real-torrent selftest
say "STEP 7 scripts/real-torrent.sh --local-selftest with this image (IMPL=both)"
if [ "$SKIP_SELFTEST" = 1 ]; then
  fail "step 7 skipped (SKIP_SELFTEST=1)"
else
  rtlog="$WORK/real-torrent.out"
  IMAGE="$IMAGE" IMPL=both TAG="docker-smoke-p5-$tag" perl -e 'alarm shift; exec @ARGV' 1500 "$root/scripts/real-torrent.sh" --local-selftest >"$rtlog" 2>&1
  rrc=$?
  grep -E 'CHECK|RESULT|SHA-256|REAL-TORRENT|exit code' "$rtlog" | tail -45
  last=$(tail -1 "$rtlog")
  if [ $rrc = 0 ] && [ "$last" = "REAL-TORRENT PASS" ]; then okay "step 7: $last (log ci-logs/real-torrent-docker-smoke-p5-$tag.log)"
  else fail "step 7: real-torrent selftest failed (rc $rrc): $last"; tail -30 "$rtlog"; fi
fi

# ---------------------------------------------------------------- 8 seed-on
say "STEP 8 seed-on: reference leecher downloads from the image container only"
TR="$P-tracker"; SEED="$P-seed"; LEECH="$P-leech"; PAY="$P-payload"
vol "$PAY"; for v in scfg sdl swatch lcfg ldl; do vol "$P-$v"; done
gen=$(docker run --rm --label "$LBL" --network "$NET" -v "$PAY:/payload" -v "$WORK:/work" -v "$root/tools/realtorrent:/rtt:ro" \
      --entrypoint python3 "$REF_IMAGE" -I /rtt/rt_driver.py gen --payload /payload --out /work \
      --tracker "http://$TR:6969/announce" --webseed "http://$P-noweb.invalid/") || die "step 8: payload generation failed"
say "generated: $gen"
TORRENT=/work/noweb.torrent      # no web seed: the image daemon is the only source of data
docker run -d --name "$TR" --label "$LBL" --network "$NET" -v "$root/tools/swarm:/swarm:ro" -e TRACKER_INTERVAL=10 \
  --entrypoint python3 "$REF_IMAGE" /swarm/tracker.py >/dev/null || die "step 8: tracker did not start"
DRV_ARGS=()
drv wait 90 wait "http://$TR:6969/stats" || die "step 8: tracker not answering"
# payload -> the image's own /downloads/complete (copied by the image user, so ownership is right)
img_run --rm -v "$P-sdl:/downloads" -v "$PAY:/payload:ro" --entrypoint sh "$IMAGE" \
  -c 'mkdir -p /downloads/complete && cp -R /payload/ua-selftest /downloads/complete/' \
  || die "step 8: cannot place the payload in the image's /downloads volume"
img_run -d --name "$SEED" --network "$NET" -v "$P-scfg:/config" -v "$P-sdl:/downloads" -v "$P-swatch:/watch" \
  -e TR_SETTING_DHT_ENABLED=false -e TR_SETTING_PEX_ENABLED=false -e TR_SETTING_LPD_ENABLED=false \
  -e TR_SETTING_UTP_ENABLED=false -e TR_SETTING_PORT_FORWARDING_ENABLED=false "$IMAGE" >/dev/null || die "step 8: image seeder did not start"
wait_healthy "$SEED" || { logs_tail "$SEED"; die "step 8: image seeder not healthy"; }
drv seed 200 seed --host "$SEED" --torrent "$TORRENT" --tracker "$TR:6969" --download-dir /downloads/complete \
  || { logs_tail "$SEED"; die "step 8: the image daemon did not become a seeder listed by the tracker"; }
okay "step 8: image daemon seeds the payload, tracker lists it"
python3 -I "$root/tools/realtorrent/rt_driver.py" settings --base "$root/docker/swarm/settings.json" --out "$WORK/settings-leech.json" \
  || die "step 8: leecher settings"
docker run -d --name "$LEECH" --label "$LBL" --network "$NET" -v "$P-lcfg:/cfg" -v "$P-ldl:/dl" -v "$WORK:/work:ro" \
  --entrypoint sh "$REF_IMAGE" -c 'mkdir -p /cfg && cp /work/settings-leech.json /cfg/settings.json && exec transmission-daemon -f -g /cfg --log-level=info' >/dev/null \
  || die "step 8: reference leecher did not start"
ih=$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["infohash"])' "$gen")
nfiles=$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["files"])' "$gen")
DRV_ARGS=(-v "$P-ldl:/dl:ro")
lout="$WORK/leech.out"
drv leech 600 run --host "$LEECH" --label leecher --torrent "$TORRENT" --out /work/result-leech.json --deadline 300 \
  --expect-infohash "$ih" --expect-checksums /work/expect-checksums.txt >"$lout" 2>&1; lrc=$?
DRV_ARGS=()
grep -E 'CHECK|RESULT|SHA256' "$lout" | tail -40
if [ $lrc = 0 ] && grep -q "CHECK ok   expected-checksums: $nfiles matched, 0 mismatched" "$lout" && grep -q 'CHECK ok   reached-100-percent' "$lout"; then
  okay "step 8: leecher reached 100 %, $nfiles files match the payload's SHA-256, verified"
else fail "step 8: leecher did not download the payload completely/correctly (driver exit $lrc)"; tail -20 "$lout"; logs_tail "$LEECH"; logs_tail "$SEED"; fi
up=$(rpc "$SEED" torrent-get --args '{"ids":["'"$ih"'"],"fields":["uploadedEver","totalSize"]}' 2>&1 | sed -n 2p)
say "image daemon torrent-get: $up"
if python3 -I -c 'import json,sys; t=json.loads(sys.argv[1])["torrents"][0]; sys.exit(0 if t["uploadedEver"]>=t["totalSize"]>0 else 1)' "$up" 2>/dev/null; then
  okay "step 8: the image daemon uploaded the whole payload (uploadedEver >= totalSize)"
else fail "step 8: the image daemon's uploadedEver does not cover the payload ($up)"; fi

# ---------------------------------------------------------------- 9 image to image, defaults only
say "STEP 9 image leecher (own entrypoint, default settings, no overrides) downloads from the image seeder"
IL="$P-imgleech"
for v in icfg idl iwatch; do vol "$P-$v"; done
img_run -d --name "$IL" --network "$NET" -v "$P-icfg:/config" -v "$P-idl:/downloads" -v "$P-iwatch:/watch" "$IMAGE" >/dev/null \
  || die "step 9: image leecher did not start"
wait_healthy "$IL" || { logs_tail "$IL"; die "step 9: image leecher not healthy"; }
DRV_ARGS=(-v "$P-idl:/dl:ro")
iout="$WORK/imgleech.out"
drv imgleech 600 run --host "$IL" --label image-leecher --torrent "$TORRENT" --out /work/result-imgleech.json --deadline 300 \
  --expect-infohash "$ih" --expect-checksums /work/expect-checksums.txt --download-dir "" --check-dir /dl/complete >"$iout" 2>&1; irc=$?
DRV_ARGS=()
grep -E 'CHECK|RESULT|SHA256' "$iout" | tail -40
if [ $irc = 0 ] && grep -q "CHECK ok   expected-checksums: $nfiles matched, 0 mismatched" "$iout" && grep -q 'CHECK ok   reached-100-percent' "$iout"; then
  okay "step 9: the image daemon (default settings) downloaded the payload from the image seeder, $nfiles files verified in /downloads/complete"
else fail "step 9: image leecher did not download the payload completely/correctly (driver exit $irc)"; tail -20 "$iout"; logs_tail "$IL"; logs_tail "$SEED"; fi
if [ "$(docker exec "$IL" sh -c 'stat -c %u /downloads/complete/ua-selftest/a.bin' 2>/dev/null)" = 1000 ]; then okay "downloaded files are owned by uid 1000"; else fail "step 9: downloaded files are not owned by uid 1000"; fi
docker stop -t 10 "$IL" >/dev/null 2>&1; ec=$(docker inspect -f '{{.State.ExitCode}}' "$IL")
if [ "$ec" = 0 ]; then okay "image leecher exit code 0 after docker stop"; else fail "step 9: image leecher exit code $ec after docker stop"; fi
docker stop -t 10 "$SEED" >/dev/null 2>&1; ec=$(docker inspect -f '{{.State.ExitCode}}' "$SEED")
if [ "$ec" = 0 ]; then okay "seeder container exit code 0 after docker stop"; else fail "step 8: seeder exit code $ec after docker stop"; fi

say "# done: ${#FAILS[@]} failure(s)"
exit 0
