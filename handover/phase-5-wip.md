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
