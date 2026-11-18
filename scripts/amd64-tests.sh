#!/usr/bin/env bash
# HK-17 (BUG-71, D-5050): `cargo test --workspace` under linux/amd64 emulation. Run with every checkpoint docker-ci
# (docker-ci itself never runs the amd64 test suite). Last line: `AMD64-TESTS PASS|FAIL passed=N failed=N ignored=N`,
# counts summed over all test binaries; exit 0 only when every test binary passed and the counts were found.
#
#   scripts/amd64-tests.sh [extra cargo test args...]    (args go to cargo, before the `--`)
#   Skipped by default (qemu-user artifact, not a port bug: exec failure of a spawned child is not reported by the
#   emulated vfork/posix_spawn, so Subprocess_SubprocessTest_SpawnAsync{CwdMissing,MissingExec}_0 get Ok): NOSKIP=1 runs them.
#   GDC_LOCK=<dir>   optional: lock dir (e.g. target/gdc.lock) taken (mkdir, wait) around the image build only
#   target/linux-amd64 is kept as a build cache; delete it by hand when done.
#
# Needs a real upstream/ (run from the main checkout or a copy root). Throwaway image `FROM rust:1.100.0-trixie` amd64
# with the apt build deps (same list as docker/dev/Dockerfile, plus the JSONTest locales). `uname -m` must print x86_64
# inside the container first, else FAIL. Own CARGO_TARGET_DIR target/linux-amd64 (never mixes with arm64 output).
# Names: rt-amd64-tests-<pid> (image and container), removed on every exit path. Log: ci-logs/amd64-tests.log.
# Cold build under emulation: about 7 min plus the test run.
set -eu
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
[ -d upstream/libtransmission ] || { echo "AMD64-TESTS FAIL: no real upstream/ here"; exit 1; }
run="rt-amd64-tests-$$"
mkdir -p ci-logs
log="ci-logs/amd64-tests.log"
locked=0
cleanup() {
  docker rm -f "$run" >/dev/null 2>&1 || true
  docker rmi -f "$run" >/dev/null 2>&1 || true
  if [ "$locked" = 1 ]; then rmdir "$GDC_LOCK" 2>/dev/null || true; locked=0; fi
}
trap cleanup EXIT

if [ -n "${GDC_LOCK:-}" ]; then
  until mkdir "$GDC_LOCK" 2>/dev/null; do sleep 30; done
  locked=1
fi
docker build --platform linux/amd64 -t "$run" - <<'DOCKERFILE'
FROM rust:1.100.0-trixie
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config \
      libssl-dev libcurl4-openssl-dev python3 git ca-certificates locales \
 && for l in da_DK fr_FR ru_RU; do echo "$l.UTF-8 UTF-8" >> /etc/locale.gen; done \
 && locale-gen && rm -rf /var/lib/apt/lists/*
WORKDIR /w
DOCKERFILE
if [ "$locked" = 1 ]; then rmdir "$GDC_LOCK"; locked=0; fi

rc=0
docker run --rm --name "$run" --platform linux/amd64 -v "$root":/w -w /w \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry \
  -e NOSKIP="${NOSKIP:-0}" -e CARGO_TARGET_DIR=/w/target/linux-amd64 -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
  "$run" bash -c 'm=$(uname -m); echo "uname -m: $m"; [ "$m" = x86_64 ] || { echo "not x86_64"; exit 97; }
    sk=""; [ "${NOSKIP:-0}" = 1 ] || sk="--skip SpawnAsyncCwdMissing --skip SpawnAsyncMissingExec"
    cargo test --workspace --no-fail-fast "$@" -- $sk' _ "$@" >"$log" 2>&1 || rc=$?

line=$(awk '/^test result:/ { p += $4; f += $6; i += $8; n++ } END { printf "passed=%d failed=%d ignored=%d binaries=%d", p, f, i, n }' "$log")
n=${line##*binaries=}
if [ "$rc" -eq 0 ] && [ "$n" -gt 0 ] && grep -q '^uname -m: x86_64$' "$log"; then
  echo "AMD64-TESTS PASS $line" | tee -a "$log"
else
  echo "AMD64-TESTS FAIL rc=$rc $line (see $log)" | tee -a "$log"
  exit 1
fi
