# scripts/docker-ci.sh
lines: 98 | unsafe: 0

## BUG?
- scripts/docker-ci.sh:57-58 — same narrow dirty check as scripts/docker-build.sh:54, so the reported dirty state can be wrong for COPYING, docker/daemon scripts and upstream web/third-party inputs.
- scripts/docker-ci.sh:62 — `$CHECK_IMAGE` is read unguarded under `set -uo pipefail`; running DOCKER_CI_CHECK_ONLY=1 without it aborts with an unbound-variable error instead of a verdict line.
- scripts/docker-ci.sh:26-27 — `bounded()` needs perl, which the preflight (L43) does not check; without perl every build reports as a FAIL build.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/docker-ci.sh:27 — `bounded()` is duplicated in scripts/docker-smoke.sh:214.

## COMPLEXITY
- none

## REWRITE?
no — Orchestration script; fix the dirty check, the unguarded variable and the perl preflight.
