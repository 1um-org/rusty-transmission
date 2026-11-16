# P5-U1: daemon image (arm64) evidence

Files: `docker/daemon/{Dockerfile,Dockerfile.dockerignore,entrypoint.sh,healthcheck.sh}`, log `ci-logs/docker-build-p5-arm64.log`.
Date 2026-11-16, Docker 29.4.0 aarch64 (native), branch `port`.

## Build

```
docker build --no-cache --progress=plain -f docker/daemon/Dockerfile \
  -t rusty-transmission/transmission:arm64 -t rusty-transmission/transmission:latest .
```

- Exit 0. Logged build is `--no-cache` for the layers, but the cargo target dir lives in a BuildKit cache mount
  (`/src/target`, plus cargo registry/git), so the logged `cargo build --release --locked -p daemon -p utils` was incremental
  (33.65 s). The very first build (cold target) completed inside a single 10 min command; its time was not logged.
- Builder `rust:1.100.0-trixie` + build-essential cmake ninja-build clang libclang-dev pkg-config libssl-dev libcurl4-openssl-dev
  python3 (python3 is needed by `tr-libpsl-sys/build.rs`, `psl-make-dafsa`; it is not in the design's list).
- Build context after `Dockerfile.dockerignore` (allow-list): 91 kB transferred incrementally; the builder stage holds 18 MB
  (`Cargo.toml/lock`, `COPYING`, `crates/` 8.0 MB without `transmission-test-*`, `tools/{difftest,line-check}/{Cargo.toml,src}`
  because they are workspace members, `upstream/third-party` 9.2 MB (only dht libb64 libdeflate libevent libnatpmp libpsl libutp
  madler-crcany miniupnp wildmat, libpsl without `fuzz/` 45 MB), `upstream/web/public_html`).
- Binaries (workspace names, stripped with `install -s`): transmission-daemon 2.76 MB, transmission-remote 0.86 MB,
  transmission-create 0.66 MB, transmission-edit 0.60 MB, transmission-show 0.79 MB (5.67 MB layer).
- Runtime `debian:trixie-slim` + libcurl4t64 libssl3t64 ca-certificates jq tzdata. libstdc++6 / libgcc-s1 already in the base.

## Image size

`rusty-transmission/transmission:arm64` = `:latest` = 124 MB (124,411,908 bytes; `docker images`: 124MB), id 4bfe24217c83
(first build; later rebuilds changed only the entrypoint/healthcheck layers, size unchanged within rounding).
Most of it is the Debian base plus libcurl's dependency tree (gnutls, krb5, ldap, ssh2, ...); the Rust payload is 5.7 MB.

## Manual checks (containers `p5-u1-*`, all removed afterwards; `docker ps -a --filter name=p5-u1` empty)

| Check | Result |
|---|---|
| `docker run --rm IMAGE id` | `uid=1000(transmission) gid=1000(transmission)` (also `--user 4242:4242` with a world-writable /config: runs, healthy) |
| health | `starting` then `healthy` ~9 s after start (default run, auth run, mounted-config run) |
| `curl .../transmission/web/` | HTTP 200, body byte-identical to `upstream/web/public_html/index.html` |
| `docker exec ... transmission-remote -l` | answers (`ID Done Have ETA Up Down Ratio Status Name`, `Sum: None 0.0 0.0`) |
| `TR_SETTING_SPEED_LIMIT_DOWN=123` | settings.json `speed-limit-down` = 123 (number) |
| `TR_SETTING_FOO=1` | exit 1, `entrypoint: TR_SETTING_FOO: unknown setting 'foo' (see: docker run --rm IMAGE transmission-daemon -d)` |
| `TRANSMISSION_RPC_USERNAME=alice` + `_PASSWORD=s3cret` | `/transmission/rpc` without credentials 401, `/transmission/web/` 401, wrong password 401, right credentials 409 (session-id handshake); container stays `healthy`; healthcheck.sh rc 0; stored `rpc-password` is the salted `{...}` hash after the daemon starts |
| mounted settings.json (dir mount `/config`, rpc-port 9191, speed-limit-up 77, download-dir `/downloads/custom`) | honoured: web UI 200 on 9191, healthy (port read from settings.json), values unchanged |
| mounted settings.json + env | `TR_SETTING_DOWNLOAD_DIR`, `TR_SETTING_PEER_LIMIT_GLOBAL`, `TR_SETTING_CACHE_SIZE_MIB`, `TR_SETTING_RPC_PORT` override the file (also with a single-file bind mount of settings.json) |
| `docker stop` | exit code 0, 0-1 s |
| `docker run --rm IMAGE transmission-show --version` | `transmission-show 4.1.4 (0)` (remote: `transmission-remote 4.1.4 (0)`) |
| `ldd` on all five binaries | 0 `not found` (daemon links libstdc++, libcrypto, libssl, libcurl, libgcc_s, libm, libc, libz, libzstd and curl's dependencies) |

## Deviations from D-201 (all for reasons found while testing)

1. **Settings key spelling.** `transmission-daemon -d` prints every key in snake_case (`speed_limit_down`), while the daemon writes
   settings.json mostly with dashes (`speed-limit-down`), some keys snake_case (`proxy_url`, `start_paused`, ...) and still reads
   legacy names (`cache-size-mb`, `peer-socket-tos`). A dashed key already in the file beats a snake_case one written next to it.
   So env names are matched (lowercased, underscores) against the `-d` key list directly (no `-`/`_` trying), the override is written
   under the snake_case key, and before writing the dashed spelling and the legacy alias are deleted. Result: env always wins.
2. **Healthcheck credentials.** Variables exported by the entrypoint are invisible to `docker exec` and to the HEALTHCHECK, so
   `TR_AUTH` is derived inside `healthcheck.sh` from `TRANSMISSION_RPC_USERNAME`/`PASSWORD` (container env) when `TR_AUTH` is unset;
   401 still counts as alive (auth in a mounted settings.json without env credentials). The entrypoint does not export `TR_AUTH`.
   Consequence: `docker exec IMAGE transmission-remote -ne -l` needs `-e TR_AUTH=user:pw`; without auth `-l` works as is.
3. **Type-aware values.** Value is parsed as JSON else string (as designed), except when the daemon's default for that key is a string
   (e.g. `rpc_username`, `download_dir`): then it is kept as a string, so `TR_SETTING_RPC_USERNAME=1234` does not become a number.
4. `healthcheck.sh` reads the port from `rpc-port` or `rpc_port`; a non-default `rpc-url` is not honoured (transmission-remote check uses the default URL).
5. python3 added to the builder (see Build). `tools/difftest` and `tools/line-check` manifests+sources are in the context (workspace members needed by `--locked`).
6. Default-config writer uses the dashed spelling from the design; the daemon accepts it and rewrites the file in its own spelling.
7. `cat` instead of `mv` when rewriting settings.json (bind-mounted single file); entrypoint refuses to start (clear message) when /config is not writable.

Not done here (other units): compose.yaml, docs/docker.md, amd64 build, docker-smoke.sh.
