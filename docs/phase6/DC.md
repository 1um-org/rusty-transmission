# P6 DC: docker-ci proves the image's commit and sources

## Why builds took ~45 s
The Dockerfile COPYs the sources (no external pre-built binary) and runs `cargo build` with a BuildKit cache mount on `/src/target`.
So (a) an unchanged context hits the layer cache and the build is seconds, and (b) a changed context reruns cargo against a
persistent `target/` and only recompiles what cargo's mtime fingerprints flag. A stale binary was therefore possible in principle:
a COPY'd file whose mtime is older than the cached dep-info would not be recompiled, and nothing recorded which commit an image came from.

## Change
- Dockerfile: after the COPYs, the builder writes a sha256 over the sorted sha256 list of `Cargo.toml Cargo.lock crates/**`
  (excluding `transmission-test-*`, `target`, `__pycache__`, matching the dockerignore) to `/src-hash.txt`; the runtime stage ships it as
  `/usr/share/doc/transmission/source-hash.txt` and carries labels `org.rusty-transmission.git-commit` / `git-dirty` from build args.
  Before `cargo build`, all workspace files under `crates tools` are touched so cargo always recompiles workspace crates from the copied sources.
  The binaries are installed only from that stage's `target/`.
- docker-build.sh: passes `GIT_COMMIT` (`git rev-parse HEAD`) and `GIT_DIRTY` (tracked diff in Cargo files, crates, tools) as build args; `NO_CACHE=1` was already supported (`--no-cache`); the build log now starts with the commit line.
- docker-ci.sh: per platform computes HEAD and the same hash on the host, builds, then asserts label commit == HEAD and image hash == host hash, else `DOCKER-CI FAIL: stale image`; logs both values. `DOCKER_CI_LOG` overrides the log path; `DOCKER_CI_CHECK_ONLY=1 CHECK_IMAGE=<img>` (+ `FORCE_HOST_HASH`) runs only the assertion.
  Last line stays `DOCKER-CI PASS` / `FAIL`.

## PASS evidence (`ci-logs/docker-ci-p6-D2.log`)
commit dbc2684d7b96dd4bdbfb49f2327dcfed2f6d692c, source hash 04efcfa413ac6b9cc4cba392bed7a88d334bd8500e7d975ec41bdbb612faa044:
label == HEAD and image hash == host hash on linux/arm64 and linux/amd64; both smoke tests PASS; last line `DOCKER-CI PASS`.
Build times were 12 s / 1 s because the layers were cached from the immediately preceding run (the first run, built on cold touch/cargo, took 21 s / 74 s).
Not run with `NO_CACHE=1` here (reserved for the Phase 6 close, Z5).
An earlier run correctly failed `stale image` for amd64: HEAD moved (another agent committed) during the run; HEAD/hash are now read per platform before each build.

## Negative check
`DOCKER_CI_CHECK_ONLY=1 CHECK_IMAGE=rusty-transmission/transmission:arm64 FORCE_HOST_HASH=deadbeef scripts/docker-ci.sh` ->
image hash != host hash -> `DOCKER-CI FAIL: stale image` (exit 1); without the override the same check prints `DOCKER-CI PASS`.

## Stale-binary hole closed (follow-up)
The `touch` of every file under `crates tools` right before `cargo build` (in the same cache-mount RUN) forces workspace crates to recompile each build while registry deps stay cached.
Re-run with `NO_CACHE=1 scripts/docker-ci.sh` (log `ci-logs/docker-ci-p6-D2.log`, replaces the earlier log): `DOCKER-CI PASS`, both platforms
(build log shows `Compiling libtransmission` on each). Build: arm64 75 s, amd64 238 s; smoke 142 s each.
