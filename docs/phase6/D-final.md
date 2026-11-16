# D-final: NO_CACHE docker-ci on the final Phase 6 code

**Verdict: DOCKER-CI PASS on linux/arm64 and linux/amd64** (`NO_CACHE=1 scripts/docker-ci.sh`, default PLATFORMS, run 2026-11-16 17:54–18:04Z by COORD5; log `ci-logs/docker-ci-p6-final.log`).

- Commit: 153fc27f20c1c30fbbbd6514188187329b0c4264 (`port`, dirty=clean), source hash 0b13b7db346ffe1b04011db8df991d9f022e6ba8f4614a049d2926709c09355e. The script asserted image label commit == HEAD and image source hash == host hash (D-607, `docs/phase6/DC.md`).
- linux/arm64 (native): build ok 58 s, image `rusty-transmission/transmission:arm64` = `:latest` = sha256:6ae0f79800c4 (124.4 MB); smoke PASS (134 s), including the local multi-file download vs the reference (REAL-TORRENT `--local-selftest` PASS).
- linux/amd64 (emulated on the arm64 host): build ok 237 s; smoke PASS (136 s), same steps.
- Commits after 153fc27 change only documentation and logs (`docs/`, `handover/`, `DECISIONS.md`, `DEVIATIONS.md`, `UPSTREAM_BUGS.md`, `ci-logs/`), no file under `crates/`, `Cargo.*`, `docker/`, `Dockerfile` or `scripts/`, so the image is the final Phase 6 code.
- The public real-torrent re-run (`scripts/real-torrent.sh rusty-transmission/transmission:latest`) was not run: user acceptance test (D-168, D-603).
