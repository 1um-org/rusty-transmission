# Docker: Rusty Transmission daemon

The image runs the Rust `transmission-daemon` (plus the `transmission-remote` and utility binaries) on `debian:trixie-slim`, as a non-root user (uid/gid 1000). It serves the upstream web UI and the RPC on port 9091, and listens for peers on 51413 (TCP and UDP).

## What the image contains

- Binaries in `/usr/local/bin`: `transmission-daemon`, `transmission-remote`, `transmission-create`, `transmission-edit`, `transmission-show`, and the scripts `entrypoint.sh` and `healthcheck.sh`.
- Web UI from upstream `public_html` at `/usr/share/transmission/public_html` (`TRANSMISSION_WEB_HOME` points there).
- Packages installed on top of the base: `libcurl4t64`, `libssl3t64`, `ca-certificates`, `jq`, `tzdata`. The upstream licence is at `/usr/share/doc/transmission/COPYING`.
- Volumes: `/config`, `/downloads`, `/watch`. Ports: `EXPOSE 9091/tcp 51413/tcp 51413/udp`.
- Size: about 124 MB for the arm64 image (124,413,120 bytes).

## Build

From the repository root (the build context is the root; `docker/daemon/Dockerfile.dockerignore` keeps it small):

```sh
docker build -f docker/daemon/Dockerfile -t rusty-transmission/transmission:latest .
```

Both architectures, local only, never pushed:

```sh
scripts/docker-build.sh
```

This builds `rusty-transmission/transmission:amd64` and `:arm64` with buildx and loads them into the local Docker engine. `:latest` is the host architecture.

## Run

Create the host directories first (see [Volumes and ownership](#volumes-and-ownership)):

```sh
mkdir -p config downloads/complete downloads/incomplete watch
docker run -d --name transmission \
  -p 9091:9091 -p 51413:51413 -p 51413:51413/udp \
  -v "$PWD/config:/config" -v "$PWD/downloads:/downloads" -v "$PWD/watch:/watch" \
  -e TRANSMISSION_RPC_USERNAME=admin -e TRANSMISSION_RPC_PASSWORD=change-me \
  rusty-transmission/transmission:latest
```

Stop with `docker stop transmission`. The entrypoint runs the daemon as PID 1, so it receives SIGTERM, writes `stats.json` and exits 0 (about 1 s in testing).

With compose, from `docker/daemon/` (the same directories must exist, see `compose.yaml`):

```sh
docker compose up -d       # builds the image if it is missing
docker compose ps          # shows "healthy" once the first health check passes
docker compose down
```

`compose.yaml` has the same ports and volumes, plus commented examples for the environment variables below.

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

Alternative: run as another uid that owns the directories, with `docker run --user <uid>:<gid> ...` (or `user:` in compose). The entrypoint needs no root. On Docker Desktop, a host directory with mode 755 accepted writes from uid 4242, so the `--user` form was only checked there, not the failure case.

## Settings

**First start** (no `/config/settings.json`): the entrypoint writes container defaults: `rpc-bind-address` 0.0.0.0, `rpc-whitelist-enabled` false, `rpc-host-whitelist-enabled` false, `download-dir` `/downloads/complete`, `incomplete-dir` `/downloads/incomplete` (enabled), `watch-dir` `/watch` (enabled), `peer-port` 51413, `umask` 002.

**Mounted settings.json**: if `/config/settings.json` already exists it is used as it is. Environment overrides still apply on top of it.

**Environment overrides** (applied on every start, env wins over the file):

- `TR_SETTING_<KEY>` sets a settings key. `<KEY>` is the key name in upper case, with `_` for `-`. The name is matched, case-insensitively, against the keys that `transmission-daemon -d` lists, which are snake_case. So `TR_SETTING_SPEED_LIMIT_DOWN` sets `speed_limit_down`, and the daemon reads it as `speed-limit-down`.
- Before the override is written, the dashed spelling of the key and any legacy alias are removed from `settings.json`, so the env value is the one the daemon uses. The daemon then rewrites `settings.json` in its own spelling (dashes).
- The value is parsed as JSON; if that fails it is used as a plain string. So `TR_SETTING_SPEED_LIMIT_DOWN=500` is a number and `TR_SETTING_SPEED_LIMIT_DOWN_ENABLED=true` a boolean.
- If the key's default is a string (for example `rpc_username` or `download_dir`), the value is always a string: `TR_SETTING_RPC_USERNAME=1234` stores `"1234"`.
- A value of the wrong type for the key is not rejected by the entrypoint. The daemon ignores it: `TR_SETTING_PEER_LIMIT_GLOBAL=abc` ended as 200, the daemon's default.
- An unknown key is a startup error. The container exits with status 1 and a message naming the key, for example `entrypoint: TR_SETTING_FOO: unknown setting 'foo' (see: docker run --rm IMAGE transmission-daemon -d)`.

**Authentication convenience:** `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` must be set together (one alone stops the container). On every start they set `rpc_authentication_required` true, `rpc_username` and `rpc_password`. The daemon replaces the plain password with a salted hash (`{...}`) when it starts. Removing the variables does not turn authentication off, because the setting stays in `settings.json`.

## Security

On first start the RPC whitelist is **off inside the container** (`rpc-whitelist-enabled` false), so any host that can reach port 9091 can control the daemon. The daemon logs a warning about this at start. Either set `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD`, or do not publish 9091 (`-p 127.0.0.1:9091:9091` limits it to the local machine). Do not expose it on a network you do not trust without a password.

Do not put the password in the image: pass it at run time, or in a `.env` file kept out of version control.

## Health check

The image has a health check: `healthcheck.sh`, every 30 s, timeout 10 s, start period 20 s, 3 retries. It asks the RPC with `transmission-remote` on the port from `settings.json` (`rpc-port`, default 9091). Credentials come from `TR_AUTH` (`user:password`) or, when that is unset, from `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` in the container's environment. An HTTP 401 counts as alive, because it means the daemon answered. This covers authentication set in a mounted `settings.json` without the environment variables. Limitation: a non-default `rpc-url` is not honoured; the check uses the default URL.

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

The image name is taken from `IMAGE=` or the first argument, and `PLATFORM=` is optional. `scripts/docker-smoke.sh <image>` is equivalent.

## Acceptance test (real torrent)

The user runs this by hand. It contacts the public network: the torrent's trackers, web seed, DHT and peers.

```sh
scripts/real-torrent.sh rusty-transmission/transmission:latest
```

The default torrent is Sintel (Blender Foundation, Creative Commons Attribution 3.0), 11 files, about 129 MB. The Rust daemon from the image downloads it to 100 %, and the files are compared by SHA-256 with a download by the C++ reference daemon. The last line is `REAL-TORRENT PASS` or `REAL-TORRENT FAIL: <reason>`; exit status 0 or 1. Expect a few minutes per implementation, about 129 MB of download each, and at most about 260 MB of Docker volumes at a time. Containers and volumes are removed on exit (`KEEP=1` keeps them). The log is `ci-logs/real-torrent-<tag>.log`. Usage, including a different torrent: `scripts/real-torrent.sh --help`. Background: `docs/phase4/UA-real-torrent.md`.
