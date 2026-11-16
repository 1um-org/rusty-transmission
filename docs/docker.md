# Docker: Rusty Transmission daemon

The image runs the Rust `transmission-daemon` (plus the `transmission-remote` and utility binaries) on `debian:trixie-slim`, as a non-root user (uid/gid 1000). It serves the upstream web UI and the RPC on port 9091, and listens for peers on 51413 (TCP and UDP).

## What the image contains

- Binaries in `/usr/local/bin`: `transmission-daemon`, `transmission-remote`, and the utilities.
- Web UI from upstream `public_html` at `/usr/share/transmission/public_html` (`TRANSMISSION_WEB_HOME` points there).
- Runtime libraries that the binaries need (libcurl, libssl, ca-certificates, jq, tzdata), and the upstream `COPYING` licence.
- `entrypoint.sh` (writes first-start defaults, applies env overrides) and `healthcheck.sh`.
- Volumes: `/config`, `/downloads`, `/watch`. Ports: `EXPOSE 9091/tcp 51413/tcp 51413/udp`.

<!-- verify: exact package list and image size, from `ldd` and `docker image ls` of the final build -->

## Build

From the repository root (the build context is the root; `docker/daemon/Dockerfile.dockerignore` keeps it small):

```sh
docker build -f docker/daemon/Dockerfile -t rusty-transmission/transmission:latest .
```

Multi-arch (local only, never pushed):

```sh
scripts/docker-build.sh
```

<!-- verify: scripts/docker-build.sh exists and builds :amd64 and :arm64 locally with buildx --load; it never pushes -->

This produces `rusty-transmission/transmission:amd64` and `:arm64`. `:latest` is the native arm64 image.

## Run

```sh
docker run -d --name transmission \
  -p 9091:9091 -p 51413:51413 -p 51413:51413/udp \
  -v "$PWD/config:/config" -v "$PWD/downloads:/downloads" -v "$PWD/watch:/watch" \
  -e TRANSMISSION_RPC_USERNAME=admin -e TRANSMISSION_RPC_PASSWORD=change-me \
  rusty-transmission/transmission:latest
```

Stop with `docker stop transmission`. The daemon gets SIGTERM, saves its state and exits 0 within the default 10 s.

With compose, from `docker/daemon/`:

```sh
docker compose up -d       # builds the image if it is missing
docker compose ps          # shows "healthy" after the start period
docker compose down
```

`compose.yaml` has the same ports and volumes, plus commented examples for the environment variables below.

## Volumes and ownership

| Mount | Contents |
|---|---|
| `/config` | `settings.json`, resume data, torrent files, stats |
| `/downloads` | `complete/` (download-dir) and `incomplete/` (incomplete-dir, enabled) |
| `/watch` | watch-dir (enabled): drop `.torrent` files here |

The container user is uid 1000. The mounted directories must be writable by it:

```sh
mkdir -p config downloads watch && sudo chown -R 1000:1000 config downloads watch
```

Alternative: run as another uid that owns the directories, with `docker run --user <uid>:<gid> ...` (or `user:` in compose). Nothing in the entrypoint needs root.

<!-- verify: the --user alternative with a non-1000 uid works, and the failure mode with root-owned host directories -->

## Settings

**First start** (no `/config/settings.json`): the entrypoint writes container defaults: `rpc-bind-address` 0.0.0.0, `rpc-whitelist-enabled` false, `rpc-host-whitelist-enabled` false, `download-dir` `/downloads/complete`, `incomplete-dir` `/downloads/incomplete` (enabled), `watch-dir` `/watch` (enabled), `peer-port` 51413, `umask` 002.

**Mounted settings.json**: if `/config/settings.json` already exists it is used as it is. Environment overrides still apply on top of it.

**Environment overrides** (applied on every start, env wins over the file):

- `TR_SETTING_<KEY>` sets a settings key. `<KEY>` is the upper-case name, with `_` where the settings key has `-` (for example `TR_SETTING_SPEED_LIMIT_DOWN` sets `speed-limit-down`). The entrypoint matches the name against the keys that `transmission-daemon -d` reports, trying `-` and then `_` as the separator.
- The value is parsed as JSON; if that fails it is used as a plain string. So `TR_SETTING_SPEED_LIMIT_DOWN=500` is a number and `TR_SETTING_SPEED_LIMIT_DOWN_ENABLED=true` a boolean.
- An unknown key is a startup error: the container exits with a message naming the key.

<!-- verify: key matching and the exit on an unknown key, on the final entrypoint -->

**Authentication convenience:** `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` set `rpc-authentication-required` true, `rpc-username` and `rpc-password`. The daemon stores the password salted.

<!-- verify: the stored rpc-password is salted and not the plain value -->

## Security

The RPC whitelist is **off by default inside the container**, so any host that can reach port 9091 can control the daemon. Either set `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD`, or do not publish 9091 (`-p 127.0.0.1:9091:9091` limits it to the local machine). Do not expose it on a network you do not trust without a password.

Do not put the password in the image: pass it at run time, or in a `.env` file kept out of version control.

## Health check

The image has a health check (`healthcheck.sh`, every 30 s, timeout 10 s, start period 20 s, 3 retries). It asks the RPC on the port from `settings.json` with `transmission-remote`, using the credentials from the environment when set. An HTTP 401 counts as alive, because it means the daemon answered.

```sh
docker inspect --format '{{.State.Health.Status}}' transmission
```

## Use

- Web UI: `http://localhost:9091/transmission/web/`
- Command line: `docker exec transmission transmission-remote -l` (add `-n user:pass` if authentication is on)
- Add a torrent: `docker exec transmission transmission-remote -a <url-or-magnet>`
- Logs: `docker logs -f transmission`

<!-- verify: the -n user:pass form with the authentication on, and -a with a magnet link, against the running container -->

## Smoke test

```sh
IMAGE=rusty-transmission/transmission:latest scripts/docker-smoke.sh
```

<!-- verify: scripts/docker-smoke.sh exists and checks health, web UI, transmission-remote, env and auth, non-root, clean stop, and the seed path -->

## Acceptance test (real torrent)

Downloads a real torrent in the final image and cross-checks it against the C++ reference daemon. It contacts the torrent's trackers and peers, so it is run by hand. See `scripts/real-torrent.sh --help` and `docs/phase4/UA-real-torrent.md`.

```sh
IMAGE=rusty-transmission/transmission:latest IMPL=both TORRENT_URL=... EXPECT_INFOHASH=... scripts/real-torrent.sh
```

<!-- verify: the final image name is correct once the Phase 5 images are built, and the acceptance test has been run by the user -->
