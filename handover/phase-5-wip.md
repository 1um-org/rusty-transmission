# Phase 5 wip (Docker delivery)

Brief: `handover/coord-brief-phase-5.md` (Y1-Y6). Start commit: 3b46180. Decisions D-201 upward. Evidence `docs/phase5/`, logs `ci-logs/*-p5-*.log`.
Parallel: Phase 4 COORD finishing U11 (Rust stall fix) in the same tree; commit only own paths.

## Fixed design (D-201; workers follow this, deviations go to the COORD)

- Files: `docker/daemon/Dockerfile`, `docker/daemon/Dockerfile.dockerignore` (context = repo root; keep it small: `Cargo.toml`, `Cargo.lock`, `crates/` (no `transmission-test-*` dirs), the `upstream/` parts the `*-sys` build.rs files and the web UI need; never `target/`, `.git`, `ci-logs`, `artifacts`), `docker/daemon/entrypoint.sh`, `docker/daemon/healthcheck.sh`, `docker/daemon/compose.yaml`, `docs/docker.md`.
- Builder: `rust:1.100.0-trixie` + build-essential cmake ninja clang libclang-dev pkg-config libssl-dev libcurl4-openssl-dev; `cargo build --release --locked` of `transmission-daemon` and the utils. Runtime: `debian:trixie-slim` + libcurl4t64 / libssl3t64 (whatever the binaries need, checked with `ldd`), ca-certificates, jq, tzdata; binaries in `/usr/local/bin`; web UI from `upstream/web/public_html` at `/usr/share/transmission/public_html`, `TRANSMISSION_WEB_HOME` set; licence `COPYING` copied in.
- User `transmission` uid/gid 1000 (build ARGs), `USER 1000:1000`; also works with `docker run --user <uid>:<gid>` when the volumes are writable by it. Nothing in the entrypoint needs root.
- Volumes `/config` (settings.json, resume, torrents, stats), `/downloads` (download-dir `/downloads/complete`, incomplete-dir `/downloads/incomplete`, incomplete-dir-enabled true), `/watch` (watch-dir-enabled true). EXPOSE 9091/tcp 51413/tcp 51413/udp.
- Entrypoint: `exec transmission-daemon -f -g /config` (+ `"$@"` extra args; if the first arg is not an option, exec it instead so `docker run IMAGE transmission-remote ...` works). On first start (no `/config/settings.json`) write container defaults: rpc-bind-address 0.0.0.0, rpc-whitelist-enabled false, rpc-host-whitelist-enabled false (documented: set a password), download/incomplete/watch dirs as above, peer-port 51413, umask 002. Then on every start apply env overrides with jq: `TR_SETTING_<KEY>` → settings key (lowercase; match against the keys of `transmission-daemon -d` output trying `-` then `_` as separator; unknown key = error exit with message), value parsed as JSON else string; convenience `TRANSMISSION_RPC_USERNAME` + `TRANSMISSION_RPC_PASSWORD` → rpc-authentication-required true + rpc-username + rpc-password (daemon salts it). A mounted settings.json is used as is, env overrides still win.
- Healthcheck: `healthcheck.sh` asks the RPC (port from settings.json) with `transmission-remote 127.0.0.1:<port> -si` (credentials from the env via `TR_AUTH` + `-ne` when set); HTTP 401 also counts as alive. `HEALTHCHECK --interval=30s --timeout=10s --start-period=20s --retries=3`.
- Stop: SIGTERM → daemon saves and exits 0 within the default 10 s.
- Image tags (local only, never pushed): `rusty-transmission/transmission:arm64`, `:amd64`, and `:latest` (= native arm64). Container/network/compose names prefixed `p5-`.

## Units

| Unit | What | Model | Depends | Status |
|---|---|---|---|---|
| P5-U1 | Dockerfile + dockerignore + entrypoint + healthcheck per the design; build arm64 (`:arm64`, `:latest`); manual check: size, non-root, healthy, web UI 200, `transmission-remote -l`, env override + settings.json mount, clean stop; `docs/phase5/U1-image.md`, `ci-logs/docker-build-p5-arm64.log` | sonnet | — | todo |
| P5-U2 | `scripts/docker-smoke.sh IMAGE=...` (healthy, web UI, transmission-remote, env/auth, non-root, clean stop, `real-torrent.sh --local-selftest IMAGE=`, seed-on check: a reference leecher downloads the torrent from the image container) — fix real-torrent.sh IMAGE mode for the non-root image if needed; run on `:arm64`; `docs/phase5/U2-smoke.md` | sonnet | U1 | todo |
| P5-U3 | `docker/daemon/compose.yaml` + `docs/docker.md` (build, run, volumes, env, auth, ports, healthcheck, multi-arch build, smoke, acceptance one-liner); validate `docker compose config` and a compose up/healthy/down with project `p5-compose` | haiku | U1 | todo |
| P5-U4 | `scripts/docker-build.sh` (buildx per platform, `--load`, tags `:amd64`/`:arm64`, no push); build amd64; check `docker run --platform linux/amd64` arch/health/`transmission-remote`; `docs/phase5/U4-multiarch.md` | haiku | U1 | todo |
| P5-U5 | Review (no edits): Dockerfile/entrypoint/healthcheck/compose/docs vs design + PLAN §4 Phase 5; security (secrets in layers, root, whitelist defaults) ; findings file | haiku | U2-U4 | todo |
| P5-U6 | Fix review findings; `scripts/docker-ci.sh` (build both, smoke both); acceptance one-liner (real-torrent.sh targets the final image by name) | sonnet | U5 | todo |
| P5-VR | Final: rebuild both from latest HEAD (after U11 if landed), `docker-ci.sh`, evidence `docs/phase5/VR.md` | haiku | U6 | todo |

## Log
- 5f81f72: plan committed. P5-U1 (sonnet) and P5-U3 docs (haiku) in flight.
- Note: Phase 4 COORD2's unit UA2 is editing `scripts/real-torrent.sh` (built-in default legal torrent, positional image arg). Phase 5 does not edit that script until UA2 is committed; P5-U2 only calls it (`IMAGE=` mode). The final one-liner comes from UA2's interface.
- P5-U3 docs part done: f85901d (`docker/daemon/compose.yaml`, `docs/docker.md`; `docker compose config` valid; `<!-- verify -->` marks left for U5/U6; compose up not yet run, folded into U2/U6).
- Host has no `timeout`/`gtimeout`: briefs use `perl -e 'alarm shift; exec @ARGV' <secs> <cmd...>` for host-side time limits.
- P5-U1 closed: e4a0b2a (`docker/daemon/{Dockerfile,Dockerfile.dockerignore,entrypoint.sh,healthcheck.sh}`, `docs/phase5/U1-image.md`): arm64 image 124 MB, all manual checks pass. Deviations from D-201 (accepted, D-202): env keys matched against the daemon's snake_case dump and aliases deleted so env wins; healthcheck derives TR_AUTH from TRANSMISSION_RPC_*; string settings stay strings; python3 in builder.
- Phase 4 UA2 closed (8196aba, D-179): `scripts/real-torrent.sh <image>` runs the public Sintel test. User one-liner: `scripts/real-torrent.sh rusty-transmission/transmission:latest`. UA2 closed, so P5-U2 may make minimal fixes to it for the non-root image.
- Wave B in flight: P5-U2 smoke (sonnet), P5-U4 docker-build.sh + amd64 (haiku), P5-U3b docs reconcile + compose up (haiku).
- P5-U3 closed: 2cc147e (docs reconciled with the image, all verify marks removed; compose up → healthy 5 s, web UI 200, `transmission-remote -l` ok, down -v clean; `docs/phase5/U3-compose.md`).
- P5-U4 partial: 2fd1315 (`scripts/docker-build.sh`, buildx per platform, `--load`, never pushes). **amd64 build fails**: real portability bug, Rust code assumes `c_char` = u8 (aarch64) — clients.rs:287, torrent.rs:7563 (maybe more). New unit **P5-U4b** (sonnet, in flight): fix all sites faithfully (upstream `char` → `c_char`), signedness audit, amd64 `cargo test` (emulated, `target/linux-p5-amd64`) + arm64 regression (`target/linux-p5`); must not touch peer_msgs.rs / peer_mgr_wishlist.rs (P4 U11 uncommitted edits). Then rerun amd64 build + checks (U4 step 3).
- P5-U2 still in flight (has uncommitted edits to `scripts/real-torrent.sh`, `tools/realtorrent/rt_driver.py`). The untracked `ci-logs/real-torrent-20261116-0746*.log` are Phase 4 UA2's negative tests (not ours, not committed by us).
- P5-U2 closed: 90d687c (`scripts/docker-smoke.sh` + `tools/realtorrent/smoke_http.py`; DOCKER-SMOKE PASS on `:arm64`: non-root, healthy, web UI, remote in/cross-container, env/auth, clean stop + restart, local selftest download verified, seed-on to a reference leecher; `real-torrent.sh` IMAGE mode now chowns volumes for the non-root image; `docs/phase5/U2-smoke.md`, `ci-logs/docker-smoke-p5-arm64.log`).
- P5-U5 review (haiku, read-only) and P5-U4b (sonnet, c_char fix) in flight.
- P5-U5 closed: 9c30546 (`docs/phase5/U5-review.md`: 1 high (F1 compose RPC unauthenticated on all interfaces), 7 medium, 14 low). Its commit trailer is the reviewer's own attribution line instead of the brief's `Co-Authored-By: Claude <noreply@anthropic.com>`; not rewritten (history shared with the P4 COORD), recorded in D-204.
- P5-U6 (sonnet) in flight: fix findings (F1 ruling: compose binds 9091 to 127.0.0.1 by default), `scripts/docker-ci.sh`, arm64 rebuild + docker-ci PASS + compose recheck. P5-U4b still in flight.
- P5-U6 closed (arm64 part): b26a517 (`docs/phase5/U6-fixes.md`: 18 fixed, 4 rejected with reasons F9/F15/F18/F22; `scripts/docker-ci.sh`; `PLATFORMS=linux/arm64` → DOCKER-CI PASS; compose recheck pass). Residual notes: settings.json saved 0664 (upstream, umask 002); RPC not reachable on `::1` with rpc-bind-address 0.0.0.0 — VR must confirm the reference daemon behaves the same (else it is a Rust bug).
- Waiting on P5-U4b (amd64 c_char fix), then VR: rebuild both from latest HEAD, `scripts/docker-ci.sh` both platforms.
- V6 (haiku, 8dbf899, `docs/phase5/V6-ipv6-rpc.md`): RPC not reachable on `[::1]` with rpc-bind-address 0.0.0.0 — SAME in the C++ reference; not a Rust bug.
- P5-U4b closed (fix part): 51e32fb (`docs/phase5/U4b-x86.md`): 7 sites (3 amd64 compile errors in clients.rs/torrent.rs/strbuf test, 4 silent sign-extension divergences in clients.rs/magnet_metainfo.rs) restored to upstream `char` semantics; DEVIATIONS row added; amd64 tests 758/0/14, arm64 758/0/14, fmt/clippy/line-check/unsafe-count clean.
- In flight: P5-U4c (sonnet) regression tests for the 4 divergences (pre-fix amd64 FAIL / post-fix PASS); P5-U4d (haiku) `PLATFORMS=linux/amd64 scripts/docker-ci.sh`.
- Next: VR (rebuild both from latest HEAD, incl. P4 U11 if landed; docker-ci both), then `handover/phase-5.md`.
- P5-U4c closed: 7e59ed9: 4 regression tests (3 in `crates/libtransmission/src/tests/phase5_regress.rs`, 1 in `magnet_metainfo.rs`): all 4 FAIL on pre-fix amd64, PASS post-fix on amd64 and arm64 (`docs/phase5/U4b-x86.md` §U4c). U4b fully closed.
- P5-U4d closed: d45472c: `PLATFORMS=linux/amd64 scripts/docker-ci.sh` → DOCKER-CI PASS (all 10 smoke steps, amd64 image 102.3 MB). Build was cache-warm (38 s), so VR rebuilds with no cache. Trailer is the worker's own attribution line again (D-204 note applies).
- P4 U11 concluded "not a Rust defect" (824c571, C++ stalls the same), so no pending Rust fix to wait for.
- P5-VR (haiku) in flight: `NO_CACHE=1` docker-ci both platforms from a clean HEAD tree, inspect table, compose recheck, acceptance readiness (no public run).
- P5-VR closed: 7884160 (`docs/phase5/VR.md`): DOCKER-CI PASS arm64 + amd64, all steps; compose recheck pass; acceptance readiness confirmed (not run). Incremental cargo inside the BuildKit cache mount noted (D-206).
- **Phase 5 complete**: `handover/phase-5.md` written (D-206). No workers in flight.
