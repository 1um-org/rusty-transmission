# Docker: Rusty Transmission daemon

The image runs the Rust `transmission-daemon` (plus the `transmission-remote` and utility binaries) on `debian:trixie-slim`, as a non-root user (uid/gid 1000). It serves the upstream web UI and the RPC on port 9091, and listens for peers on 51413 (TCP and UDP).

## What the image contains

- Binaries in `/usr/local/bin`: `transmission-daemon`, `transmission-remote`, `transmission-create`, `transmission-edit`, `transmission-show`, and the scripts `entrypoint.sh` and `healthcheck.sh`.
- Web UI from upstream `public_html` at `/usr/share/transmission/public_html` (`TRANSMISSION_WEB_HOME` points there).
- Packages installed on top of the base: `libcurl4t64`, `libssl3t64`, `ca-certificates`, `jq`, `tzdata`. The upstream licence is at `/usr/share/doc/transmission/COPYING`.
- Volumes: `/config`, `/downloads`, `/watch`. Ports: `EXPOSE 9091/tcp 51413/tcp 51413/udp`.
- Size: about 124 MB for the arm64 image (124,416,978 bytes).

## Build

From the repository root (the build context is the root; `docker/daemon/Dockerfile.dockerignore` keeps it small):

```sh
docker build -f docker/daemon/Dockerfile -t rusty-transmission/transmission:latest .
```

Per architecture, local only, never pushed:

```sh
scripts/docker-build.sh arm64          # rusty-transmission/transmission:arm64
scripts/docker-build.sh amd64          # rusty-transmission/transmission:amd64
IMAGE=swb-x scripts/docker-build.sh arm64   # a cell image swb-x:arm64 (IMAGE_REPO=swb-x does the same)
```

The default command lines are unchanged and build the product image. One image name (`IMAGE_REPO` or `IMAGE`, with `TAG_PREFIX` prepended as before) is used for build, stale check, smoke and `:latest` in both scripts; a private name in one variable with a different name in the other is refused (HK-36), `ALLOW_PRODUCT_TAG=1` overrides that case only. `DRY_RUN=1` prints the resolved names and tags without building.

Each one is a buildx build that is loaded into the local Docker engine; `:latest` is tagged to the host architecture. Without arguments the script builds both. **Status: only `:arm64` builds today.** The `:amd64` build fails in the Rust code (it assumed `c_char` is unsigned, which is true on aarch64 only); the fix is unit P5-U4b and this paragraph stays until that build passes.

`scripts/docker-ci.sh` builds and smoke-tests each platform in `PLATFORMS` (default `linux/arm64 linux/amd64`; use `PLATFORMS=linux/arm64` until the amd64 build is fixed). It ends with `DOCKER-CI PASS` or `DOCKER-CI FAIL: <which>` and logs to `ci-logs/docker-ci-p5.log`.

## Run

Create the host directories first (see [Volumes and ownership](#volumes-and-ownership)):

```sh
mkdir -p config downloads/complete downloads/incomplete watch
export TRANSMISSION_RPC_USERNAME=admin TRANSMISSION_RPC_PASSWORD='choose-a-password'
docker run -d --name transmission --init \
  -p 127.0.0.1:9091:9091 -p 51413:51413 -p 51413:51413/udp \
  -v "$PWD/config:/config" -v "$PWD/downloads:/downloads" -v "$PWD/watch:/watch" \
  -e TRANSMISSION_RPC_USERNAME -e TRANSMISSION_RPC_PASSWORD \
  rusty-transmission/transmission:latest
```

The two `-e NAME` options (no value) take the values from your shell, so the password does not appear in the command line or in `ps`. (`docker inspect` still shows container environment variables to anyone who can use Docker on the host; use `--env-file` with a file of mode 600 if that matters.) `-p 127.0.0.1:9091:9091` publishes the web UI and RPC on this machine only; see [Security](#security) before using `-p 9091:9091`. `--init` runs a small init as PID 1 that reaps child processes (script hooks); without it the daemon is PID 1, which also works.

Stop with `docker stop transmission`. The entrypoint runs the daemon as PID 1, so it receives SIGTERM, writes `stats.json` and exits 0 (about 1 s in testing).

With compose, from `docker/daemon/` (the same directories must exist, see `compose.yaml`):

```sh
docker compose up -d       # builds the image if it is missing
docker compose ps          # shows "healthy" once the first health check passes
docker compose down
```

`compose.yaml` has the same volumes, `init: true`, and these defaults:

- **Port 9091 is published on `127.0.0.1` only** (`"127.0.0.1:9091:9091"`), because the RPC has no whitelist inside the container. The peer port 51413 (TCP and UDP) is published on all interfaces. To reach the web UI from other machines: first set `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` (in your shell or in a `.env` file next to `compose.yaml`; compose reads both), then change the line to `"9091:9091"` (all interfaces) or `"<LAN address>:9091:9091"`. `docker compose config` shows what will be published.
- `environment:` is an active key: it passes `TRANSMISSION_RPC_USERNAME`, `TRANSMISSION_RPC_PASSWORD` (both empty by default, which means no login) and `TZ` from your shell or `.env`. Further settings go in as more `- TR_SETTING_<KEY>=value` lines under it (examples are commented in the file).

## Volumes and ownership

| Mount | Contents |
|---|---|
| `/config` | `settings.json`, `resume/`, `torrents/`, `blocklists/`, `stats.json` (written on stop) |
| `/downloads` | `complete/` (download-dir) and `incomplete/` (incomplete-dir, enabled) |
| `/watch` | watch-dir (enabled): drop `.torrent` files here |

The image creates `complete/` and `incomplete/`, but a bind mount hides them, and the entrypoint does not recreate them. A new host directory therefore starts empty, which is why the commands above create `downloads/complete` and `downloads/incomplete`.

The container user is uid 1000, and `/config` must be writable by it. The entrypoint stops with `/config is not a writable directory for uid 1000` otherwise.

- **Linux:** Docker creates a missing bind-mount directory owned by root, so make it writable for uid 1000 first:

  ```sh
  mkdir -p config downloads/complete downloads/incomplete watch && sudo chown -R 1000:1000 config downloads watch
  ```

  The failure described above is the expected result on Linux when this is skipped. This was not run on a Linux host.
- **Docker Desktop (macOS):** no `chown` is needed. Checked on macOS (arm64) with compose v5.1.2: the bind-mounted directories accepted writes from uid 1000, and files the daemon created appeared owned by the host user.

A read-only `/config` (`-v ...:/config:ro`) is not supported: the entrypoint writes `settings.json` there and the daemon saves its state there, so it stops with the "not a writable directory" message above. Mount settings in a writable `/config` instead.

The image declares `VOLUME` for the three mount points, so a `docker run` without `-v` creates anonymous volumes that stay behind after `docker rm` (use `docker rm -v`, or `docker volume prune`).

Alternative: run as another uid that owns the directories, with `docker run --user <uid>:<gid> ...` (or `user:` in compose). The entrypoint needs no root. `PUID` and `PGID` (linuxserver style) are not supported: the container never starts as root and cannot remap its user, so a `PUID`/`PGID` that differs from the running uid/gid stops it with exit 1 and a message pointing to `--user`; equal values are accepted. On Docker Desktop, a host directory with mode 755 accepted writes from uid 4242, so the `--user` form was only checked there, not the failure case.

## Settings

**First start** (no `/config/settings.json`): the entrypoint writes container defaults: `rpc-bind-address` 0.0.0.0, `rpc-whitelist-enabled` false, `rpc-host-whitelist-enabled` false, `download-dir` `/downloads/complete`, `incomplete-dir` `/downloads/incomplete` (enabled), `watch-dir` `/watch` (enabled), `peer-port` 51413, `umask` 002.

**Mounted settings.json**: if `/config/settings.json` already exists it is used as it is. Environment overrides still apply on top of it.

**Environment overrides** (applied on every start, env wins over the file):

- `TR_SETTING_<KEY>` sets a settings key. `<KEY>` is the key name in upper case, with `_` for `-`. The name is matched, case-insensitively, against the keys that `transmission-daemon -d` lists, which are snake_case. So `TR_SETTING_SPEED_LIMIT_DOWN` sets `speed_limit_down`, and the daemon reads it as `speed-limit-down`.
- Before the override is written, the dashed spelling of the key and any legacy alias are removed from `settings.json`, so the env value is the one the daemon uses. The daemon then rewrites `settings.json` in its own spelling (dashes).
- The value is parsed as JSON; if that fails it is used as a plain string. So `TR_SETTING_SPEED_LIMIT_DOWN=500` is a number and `TR_SETTING_SPEED_LIMIT_DOWN_ENABLED=true` a boolean.
- If the key's default is a string (for example `rpc_username` or `download_dir`), the value is always a string: `TR_SETTING_RPC_USERNAME=1234` stores `"1234"`.
- A value of the wrong type is an error, not a silent default: for a boolean key (`..._ENABLED` and the like) the value must be `true` or `false`, and for a number key a JSON number. `TR_SETTING_DHT_ENABLED=no` stops the container with status 1 and `entrypoint: TR_SETTING_DHT_ENABLED: expects a boolean (true or false), got 'no'`; `TR_SETTING_PEER_LIMIT_GLOBAL=abc` stops it with `expects a number`. String keys accept any value.
- Only the exact upper-case prefix `TR_SETTING_` is read. A variable such as `tr_setting_x` is ignored, and the entrypoint prints a warning naming it.
- An unknown key is a startup error. The container exits with status 1 and a message naming the key, for example `entrypoint: TR_SETTING_FOO: unknown setting 'foo' (see: docker run --rm IMAGE transmission-daemon -d)`.

**Authentication convenience:** `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` must be set together (one alone stops the container). On every start they set `rpc_authentication_required` true, `rpc_username` and `rpc_password`. The daemon replaces the plain password with a salted hash (`{...}`) when it starts. Removing the variables does not turn authentication off, because the setting stays in `settings.json`.

**File mode of `settings.json`:** the entrypoint sets it to 0600 before it writes any secret. The daemon rewrites the file when it starts and when it stops, using its `umask` setting (the container default is `002`, so the file ends up 0664, as with the upstream daemon), and the file holds the salted password hash. If other users on the host can enter your config directory, set `TR_SETTING_UMASK=077` (this also makes downloaded files private to the container user) or restrict the host directory (`chmod 700 config`).

## Security

On first start the RPC whitelist is **off inside the container** (`rpc-whitelist-enabled` false), so any host that can reach port 9091 can control the daemon, and an unauthenticated RPC can change the daemon's settings, including the script that runs when a torrent finishes (`script-torrent-done-*`): that is arbitrary code execution as the container user, with `/config` and `/downloads` mounted. The daemon logs a warning about this at start. Therefore:

- the example `compose.yaml` and the `docker run` example publish 9091 on `127.0.0.1` only;
- before you publish 9091 on a network, set `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` (both, or the container stops), or put an authenticating reverse proxy in front;
- the peer port 51413 is meant to be public and is published on all interfaces.

Do not put the password in the image: pass it at run time, or in a `.env` file kept out of version control.

## Health check

The image has a health check: `healthcheck.sh`, every 30 s, timeout 10 s, start period 20 s, 3 retries. It asks the RPC with `transmission-remote` at the address from `settings.json`: `rpc-bind-address` (a wildcard address such as `0.0.0.0` is probed on `127.0.0.1`; default `0.0.0.0`), `rpc-port` (default 9091) and `rpc-url` (default `/transmission/`), so a changed bind address, port or URL (also via `TR_SETTING_RPC_BIND_ADDRESS`, `TR_SETTING_RPC_PORT`, `TR_SETTING_RPC_URL`) is followed. Credentials come from `TR_AUTH` (`user:password`) or, when that is unset, from `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` in the container's environment. When credentials are known, the answer must be successful: a 401 (wrong password) makes the container unhealthy. When no credentials are known, an HTTP 401 ("401: Unauthorized") counts as alive, because the daemon answered; this covers authentication set in a mounted `settings.json` without the environment variables. Not verified: binding the RPC to an IPv6 address (in testing the daemon logged `[::1]:9091` but the port did not accept connections).

```sh
docker inspect --format '{{.State.Health.Status}}' transmission
```

## Use

- Web UI: `http://localhost:9091/transmission/web/`
- Command line, without authentication: `docker exec transmission transmission-remote -l`
- Command line, with authentication: `docker exec transmission transmission-remote -n user:pass -l`, or keep the password out of the command line with `docker exec -e TR_AUTH=user:pass transmission transmission-remote -ne -l`
- Add a torrent: `docker exec transmission transmission-remote -a <url-or-magnet>` (starts network traffic; the form is checked against `transmission-remote --help`, not run)
- Logs: `docker logs -f transmission` (the daemon logs to stdout)

## Smoke test

```sh
IMAGE=rusty-transmission/transmission:latest scripts/docker-smoke.sh
```

The image name is taken from `IMAGE=` or the first argument, and `PLATFORM=` is optional. `scripts/docker-smoke.sh <image>` is equivalent. It checks: non-root user, health, web UI, `transmission-remote`, environment and authentication handling (including wrong passwords, a wrong-typed value, a mounted `settings.json`, `--user` and the `PUID`/`PGID` guard), clean stop and restart, the local self-test download, a C++ reference daemon downloading from the image, and a second image container with default settings downloading from the first. On a failure its work files are kept in `ci-logs/docker-smoke-p5-<tag>.work/` (also with `KEEP=1`).

## Acceptance test (real torrent)

The user runs this by hand. It contacts the public network: the torrent's trackers, web seed, DHT and peers. It runs the image's daemon binary with its own settings file (it replaces the image's entrypoint), so it proves that the binaries in the image download a real torrent; the image's entrypoint, defaults and environment handling are covered by `scripts/docker-smoke.sh` (step 9: a fresh image container with its default settings downloads a torrent from another image container).

```sh
scripts/real-torrent.sh rusty-transmission/transmission:latest
```

The default torrent is Sintel (Blender Foundation, Creative Commons Attribution 3.0), 11 files, about 129 MB. The Rust daemon from the image downloads it to 100 %, and the files are compared by SHA-256 with a download by the C++ reference daemon. The last line is `REAL-TORRENT PASS` or `REAL-TORRENT FAIL: <reason>`; exit status 0 or 1. Expect a few minutes per implementation, about 129 MB of download each, and at most about 260 MB of Docker volumes at a time. Containers and volumes are removed on exit (`KEEP=1` keeps them). The log is `ci-logs/real-torrent-<tag>.log`. Usage, including a different torrent: `scripts/real-torrent.sh --help`. Background: `docs/phase4/UA-real-torrent.md`.
