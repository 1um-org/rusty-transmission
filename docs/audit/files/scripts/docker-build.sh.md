# scripts/docker-build.sh
lines: 86 | unsafe: 0

## BUG?
- scripts/docker-build.sh:54 — the dirty check covers only Cargo.toml, Cargo.lock, crates and tools, but the image also copies COPYING, docker/daemon scripts, upstream/third-party and upstream/web/public_html (docker/daemon/Dockerfile:17-21,59-63), so the git-dirty label can say clean for changed inputs; `git diff` also ignores untracked files.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — Straight build-and-tag script; only the incomplete dirty check matters.
