#!/usr/bin/env bash
# Phase 5 (P5-U6): build the daemon image for each platform and smoke-test it. Local only: never pushes.
# Last line `DOCKER-CI PASS` or `DOCKER-CI FAIL: <which>`; exit 0 / 1. Log: ci-logs/docker-ci-p5.log.
#
#   scripts/docker-ci.sh
#   PLATFORMS="linux/arm64" scripts/docker-ci.sh        default "linux/arm64 linux/amd64" (amd64 is emulated on an arm64 host)
#
# Per platform: scripts/docker-build.sh <arch> (-> rusty-transmission/transmission:<arch>), then
# IMAGE=rusty-transmission/transmission:<arch> PLATFORM=<platform> scripts/docker-smoke.sh.
# A failed build skips that platform's smoke test (reported as "build"). The platforms run one after the other, all of
# them even after a failure. Per-step logs: ci-logs/docker-build-p5-<arch>.log, ci-logs/docker-smoke-p5-<arch>.log.
# Also asserts image label commit == HEAD and image source hash == host hash (else FAIL: stale image). NO_CACHE=1 passes --no-cache.
# One image name (HK-36): REPO = IMAGE_REPO or IMAGE (default rusty-transmission/transmission); both set and different is refused.
# The same REPO goes to docker-build.sh (as IMAGE, TAG_PREFIX cleared), the stale check and the smoke. Tagging the product
# image rusty-transmission/transmission:* needs ALLOW_PRODUCT_TAG=1 (else refused, exit 2). DRY_RUN=1 prints the resolved
# names and tags, builds nothing, does not touch the log.
# Env: IMAGE_REPO (default rusty-transmission/transmission), BUILD_TIMEOUT (secs, default 3000), SMOKE_TIMEOUT (default 2400).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

PLATFORMS="${PLATFORMS:-linux/arm64 linux/amd64}"
PRODUCT_REPO=rusty-transmission/transmission
if [ -n "${IMAGE_REPO:-}" ] && [ -n "${IMAGE:-}" ] && [ "$IMAGE_REPO" != "$IMAGE" ]; then
  echo "docker-ci: IMAGE_REPO=$IMAGE_REPO and IMAGE=$IMAGE differ; set one of them (one image name for build, check and smoke)" >&2
  echo "DOCKER-CI FAIL: IMAGE and IMAGE_REPO differ"; exit 2
fi
REPO="${IMAGE_REPO:-${IMAGE:-$PRODUCT_REPO}}"
if [ "$REPO" = "$PRODUCT_REPO" ] && [ "${ALLOW_PRODUCT_TAG:-}" != 1 ] && [ "${DOCKER_CI_CHECK_ONLY:-}" != 1 ]; then
  echo "docker-ci: refusing to tag the product image $PRODUCT_REPO:* (set ALLOW_PRODUCT_TAG=1 to do it on purpose, or IMAGE_REPO=<other-repo>)" >&2
  echo "DOCKER-CI FAIL: product tag not allowed"; exit 2
fi
BUILD_TIMEOUT="${BUILD_TIMEOUT:-3000}"
SMOKE_TIMEOUT="${SMOKE_TIMEOUT:-2400}"
LOG="${DOCKER_CI_LOG:-$root/ci-logs/docker-ci-p5.log}"
[ "${DRY_RUN:-}" = 1 ] && [ -z "${DOCKER_CI_LOG:-}" ] && LOG=/dev/null
mkdir -p "$root/ci-logs"; : >"$LOG"
exec > >(tee -a "$LOG") 2>&1

say() { echo "$(date -u +%H:%M:%S) $*"; }

verdict() {   # verdict <failed-list...>: print the final line once the tee has drained, then exit
  sleep 1
  if [ "$#" -eq 0 ]; then echo "DOCKER-CI PASS"; sleep 1; exit 0; fi
  local IFS=';'; echo "DOCKER-CI FAIL: $*"; sleep 1; exit 1
}

PLATS=()
for p in ${PLATFORMS//,/ }; do
  case "${p#linux/}" in
    amd64|arm64) PLATS+=("linux/${p#linux/}") ;;
    *) echo "docker-ci: unsupported platform '$p' (linux/amd64 or linux/arm64)"; verdict "bad PLATFORMS=$PLATFORMS" ;;
  esac
done
[ ${#PLATS[@]} -gt 0 ] || verdict "no platform given"
command -v docker >/dev/null || verdict "docker not found"

# Source hash and dirty flag over the shared COPY-source list (docker/daemon/copy-sources.txt), same command as in the Dockerfile.
if command -v sha256sum >/dev/null; then SHA=(sha256sum); else SHA=(shasum -a 256); fi
copy_sources() { grep -v '^#' "$root/docker/daemon/copy-sources.txt"; }
hash_sources() { copy_sources | grep -v -e '^tools$' -e '^upstream/third-party$'; }   # trees the dockerignore trims are not hashed
host_hash() { find $(hash_sources) -type f -not -path '*/transmission-test-*' -not -path '*/target/*' -not -path '*/__pycache__/*' \
  | LC_ALL=C sort | xargs "${SHA[@]}" | "${SHA[@]}" | cut -d' ' -f1; }
# clean|dirty: uncommitted or untracked changes in the copied paths, or in the upstream submodule
tree_dirty() { if [ -z "$(git status --porcelain -- $(copy_sources) 2>/dev/null)" ] && [ -z "$(git -C upstream status --porcelain 2>/dev/null)" ]; then echo clean; else echo dirty; fi; }
# check_image <image> <head> <host-hash>: 0 if label commit == head and image source hash == host hash
check_image() {
  local lc ih
  lc=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.git-commit"}}' "$1" 2>/dev/null)
  ih=$(docker run --rm --platform "$4" --entrypoint cat "$1" /usr/share/doc/transmission/source-hash.txt 2>/dev/null | tr -d '[:space:]')
  say "image $1 label-commit=$lc head=$2 image-source-hash=$ih host-source-hash=$3"
  [ "$lc" = "$2" ] && [ -n "$ih" ] && [ "$ih" = "$3" ]
}
HEAD_COMMIT=$(git rev-parse HEAD); HOST_HASH=$(host_hash)
DIRTY=$(tree_dirty)
say "# commit=$HEAD_COMMIT dirty=$DIRTY source-hash=$HOST_HASH"
if [ "${DOCKER_CI_CHECK_ONLY:-}" = 1 ]; then   # negative-check hook: only assert for $CHECK_IMAGE
  HOST_HASH="${FORCE_HOST_HASH:-$HOST_HASH}"
  check_image "$CHECK_IMAGE" "$HEAD_COMMIT" "$HOST_HASH" "${CHECK_PLATFORM:-linux/arm64}" || { echo "DOCKER-CI FAIL: stale image"; exit 1; }
  echo "DOCKER-CI PASS"; exit 0
fi

if [ "${DRY_RUN:-}" = 1 ]; then
  say "# DRY_RUN repo=$REPO allow_product_tag=${ALLOW_PRODUCT_TAG:-0} platforms=${PLATS[*]}"
  for plat in "${PLATS[@]}"; do
    say "DRY_RUN $plat: docker-build IMAGE=$REPO TAG_PREFIX= -> $REPO:${plat#linux/}; stale check and smoke on $REPO:${plat#linux/}"
  done
  say "DRY_RUN docker-build would tag $REPO:latest to the host-native arch image"
  verdict
fi

say "# docker-ci platforms=${PLATS[*]} repo=$REPO git=$(git rev-parse --short HEAD 2>/dev/null) host=$(uname -m)"
FAILED=(); ROWS=()
for plat in "${PLATS[@]}"; do
  arch="${plat#linux/}"; image="$REPO:$arch"
  HEAD_COMMIT=$(git rev-parse HEAD); HOST_HASH=$(host_hash)   # per platform: other work may commit between builds
  say "== $plat: build (commit=$HEAD_COMMIT source-hash=$HOST_HASH)"
  t0=$(date +%s)
  IMAGE="$REPO" TAG_PREFIX= bounded "$BUILD_TIMEOUT" "$root/scripts/docker-build.sh" "$arch"; brc=$?
  bsecs=$(( $(date +%s) - t0 ))
  if [ $brc != 0 ]; then
    say "FAIL: build of $plat (exit $brc, see ci-logs/docker-build-p5-$arch.log)"
    FAILED+=("$plat build"); ROWS+=("$plat|FAIL (${bsecs}s)|skipped"); continue
  fi
  if ! check_image "$image" "$HEAD_COMMIT" "$HOST_HASH" "$plat"; then
    say "FAIL: stale image $plat"; FAILED+=("stale image $plat"); ROWS+=("$plat|ok (${bsecs}s)|stale"); continue
  fi
  say "== $plat: smoke"
  t1=$(date +%s)
  IMAGE="$image" PLATFORM="$plat" bounded "$SMOKE_TIMEOUT" "$root/scripts/docker-smoke.sh"; src=$?
  ssecs=$(( $(date +%s) - t1 ))
  last=$(tail -1 "$root/ci-logs/docker-smoke-p5-$arch.log" 2>/dev/null)
  if [ $src = 0 ] && [ "$last" = "DOCKER-SMOKE PASS" ]; then
    ROWS+=("$plat|ok (${bsecs}s)|PASS (${ssecs}s)")
  else
    say "FAIL: smoke test of $plat (exit $src): $last"
    FAILED+=("$plat smoke"); ROWS+=("$plat|ok (${bsecs}s)|FAIL (${ssecs}s)")
  fi
done

say "== summary"
{ printf '%-14s %-14s %s\n' PLATFORM BUILD SMOKE
  for r in "${ROWS[@]}"; do IFS='|' read -r a b c <<<"$r"; printf '%-14s %-14s %s\n' "$a" "$b" "$c"; done; } | while IFS= read -r l; do say "$l"; done
verdict ${FAILED[@]+"${FAILED[@]}"}
