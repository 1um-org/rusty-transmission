#!/usr/bin/env bash
# Build the daemon image per platform (Phase 5, P5-U4). Local only: this script never pushes.
#
# Usage: scripts/docker-build.sh [amd64|arm64 ...]
#        PLATFORMS="amd64 arm64" scripts/docker-build.sh
# Default: both architectures. Accepts "linux/amd64" spelling too.
#
# Env:
#   IMAGE       repository name (default rusty-transmission/transmission)
#   TAG_PREFIX  prepended to the repository name (default empty)
#   ALLOW_PRODUCT_TAG=1  required to tag the product image rusty-transmission/transmission:* (HK-36); without it the
#               script refuses, so a gate or cell build never retags the product image by accident
#   DRY_RUN=1   print the resolved repository, tags and :latest decision, build nothing, tag nothing
#
# One `docker buildx build --platform <p> --load` per architecture (the local image store cannot hold
# a multi-platform manifest list). Images are tagged <repo>:<arch>; :latest is tagged to the
# host-native arch when that image exists. Logs: ci-logs/docker-build-p5-<arch>.log.
# Exits non-zero on the first failed build.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

REPO="${TAG_PREFIX:-}${IMAGE:-rusty-transmission/transmission}"
PRODUCT_REPO=rusty-transmission/transmission
if [ "$REPO" = "$PRODUCT_REPO" ] && [ "${ALLOW_PRODUCT_TAG:-}" != 1 ]; then
  echo "docker-build: refusing to tag the product image $PRODUCT_REPO:* (set ALLOW_PRODUCT_TAG=1 to build it on purpose, or IMAGE=<other-repo>)" >&2
  exit 2
fi
DOCKERFILE=docker/daemon/Dockerfile
LOGDIR=ci-logs

if [ "$#" -gt 0 ]; then
  requested="$*"
elif [ -n "${PLATFORMS:-}" ]; then
  requested="$PLATFORMS"
else
  requested="amd64 arm64"
fi

ARCHES=""
for p in ${requested//,/ }; do
  a="${p#linux/}"
  case "$a" in
    amd64|arm64) ;;
    *) echo "docker-build: unsupported platform '$p' (use amd64 or arm64)" >&2; exit 2 ;;
  esac
  case " $ARCHES " in *" $a "*) ;; *) ARCHES="$ARCHES $a" ;; esac
done
ARCHES="${ARCHES# }"
[ -n "$ARCHES" ] || { echo "docker-build: no platform given" >&2; exit 2; }

if [ "${DRY_RUN:-}" = 1 ]; then
  HOSTA=""; case "$(uname -m)" in x86_64|amd64) HOSTA=amd64 ;; arm64|aarch64) HOSTA=arm64 ;; esac
  echo "docker-build: DRY_RUN repo=$REPO allow_product_tag=${ALLOW_PRODUCT_TAG:-0}"
  for arch in $ARCHES; do echo "docker-build: DRY_RUN would build linux/$arch -> $REPO:$arch"; done
  echo "docker-build: DRY_RUN would tag $REPO:latest from $REPO:${HOSTA:-?} (if that image exists)"
  exit 0
fi

mkdir -p "$LOGDIR"

for arch in $ARCHES; do
  log="$LOGDIR/docker-build-p5-$arch.log"
  echo "== building linux/$arch -> $REPO:$arch (log: $log)"
  start=$(date +%s)
  nocache=""
  [ "${NO_CACHE:-}" = 1 ] && nocache="--no-cache"
  gcommit=$(git rev-parse HEAD 2>/dev/null || echo unknown)
  # same dirty rule as scripts/docker-ci.sh: the shared COPY-source list plus the upstream submodule
  gdirty=clean
  if [ -n "$(git status --porcelain -- $(grep -v '^#' docker/daemon/copy-sources.txt) 2>/dev/null)" ] || [ -n "$(git -C upstream status --porcelain 2>/dev/null)" ]; then gdirty=dirty; fi
  echo "docker-build: commit=$gcommit dirty=$gdirty" | tee "$log"
  if ! docker buildx build $nocache --build-arg "GIT_COMMIT=$gcommit" --build-arg "GIT_DIRTY=$gdirty" --platform "linux/$arch" --load --progress=plain \
        -f "$DOCKERFILE" -t "$REPO:$arch" . >>"$log" 2>&1; then
    echo "docker-build: build failed for linux/$arch; last lines of $log:" >&2
    tail -n 40 "$log" >&2
    exit 1
  fi
  secs=$(( $(date +%s) - start ))

  got_arch=$(docker image inspect -f '{{.Architecture}}' "$REPO:$arch")
  if [ "$got_arch" != "$arch" ]; then
    echo "docker-build: $REPO:$arch has architecture '$got_arch', expected '$arch'" >&2
    exit 1
  fi
  img_id=$(docker image inspect -f '{{.Id}}' "$REPO:$arch")
  size=$(docker image inspect -f '{{.Size}}' "$REPO:$arch")
  summary="$REPO:$arch id=$img_id size=$size bytes ($(awk -v s="$size" 'BEGIN{printf "%.1f", s/1000000}') MB) build=${secs}s"
  echo "$summary"
  echo "docker-build: $summary" >>"$log"
done

HOST=""
case "$(uname -m)" in
  x86_64|amd64) HOST=amd64 ;;
  arm64|aarch64) HOST=arm64 ;;
esac
if [ -n "$HOST" ] && docker image inspect "$REPO:$HOST" >/dev/null 2>&1; then
  docker tag "$REPO:$HOST" "$REPO:latest"
  echo "latest -> $REPO:$HOST (host-native $HOST)"
else
  echo "latest not changed (no host-native $HOST image in $REPO)"
fi
