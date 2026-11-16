# P5-U3: compose check and docs/docker.md (local image, not rebuilt)

Date 2026-11-16, host macOS arm64, Docker Desktop, compose v5.1.2. Image `rusty-transmission/transmission:latest`
(id 6f56922e51b6, 124,413,120 bytes), built by P5-U1; not rebuilt here. Scratch dir `target/p5-compose/` (git-ignored) holds
`compose.yaml` (copy of `docker/daemon/compose.yaml`) and the bind-mount directories `config/`, `downloads/`, `watch/`.

The copied compose file needed no change: `build.context: ../..` from `target/p5-compose/` still resolves to the repository
root, and `--no-build` skips the build. Host port 9091 and 51413 were free, so no override was needed.

## Commands and results

| Step | Command | Result |
|---|---|---|
| validate | `docker compose -p p5-compose config -q` | rc 0 (`CONFIG_OK`) |
| start | `docker compose -p p5-compose up -d --no-build` | container `transmission` started, rc 0 |
| health | `docker inspect --format '{{.State.Health.Status}}'` polled every 5 s, bound 36 x 5 s | `starting` at 0 s, `healthy` at 5 s |
| web UI | `curl -s -o /dev/null -w '%{http_code}' http://localhost:9091/transmission/web/` | 200 |
| CLI | `docker compose -p p5-compose exec -T transmission transmission-remote -l` | rc 0, prints the empty list header and `Sum: None 0.0 0.0` |
| logs | `docker compose -p p5-compose logs` | daemon log on stdout, incl. `Serving RPC and Web requests on 0.0.0.0:9091/transmission/` and a warning that the RPC has no password and the whitelist is disabled |
| stop | `docker compose -p p5-compose down -v` | container and network removed; no named volumes existed |

The first run used the compose file before the comment-only edits; the final file was re-run with the same steps and gave the same
results (health `healthy` at 5 s, web UI 200, `transmission-remote -l` rc 0).

## Bind mounts and ownership

- Docker Desktop created the missing bind-mount directories owned by the host user (`501:20`, mode 755).
- Inside the container, `/config`, `/downloads`, `/watch` appeared as `transmission` (uid 1000) and `touch` succeeded in each.
- `/downloads/complete` did not exist after start (the image's copy is hidden by the bind mount, and the entrypoint does not create it).
  This is why the compose and docs now say to create `downloads/complete` and `downloads/incomplete` first.
- After `down`, `config/` held `settings.json`, `bandwidth-groups.json`, `lock`, `resume/`, `torrents/`, `blocklists/` and
  `stats.json` (written on stop). Files created by uid 1000 showed the host user as owner.
- Not tested: a Linux host. There Docker creates missing bind-mount directories owned by root, and the entrypoint then stops with
  `/config is not a writable directory for uid 1000`. The docs say to chown on Linux.
- `--user 4242:4242` with a host directory of mode 755 (owned by the host user) let the container write `/config`
  (`WRITABLE`). On Docker Desktop the uid restriction therefore does not show up; the `--user` alternative in the docs is documented
  as the Linux form.

## Environment and auth checks (scratch containers `p5-env-a`, `p5-auth`, removed)

| Check | Result |
|---|---|
| `TR_SETTING_SPEED_LIMIT_DOWN=500`, `_ENABLED=true` | file ends with `speed-limit-down` 500 (number) and `speed-limit-down-enabled` true |
| `TR_SETTING_RPC_USERNAME=1234` | `rpc-username` `"1234"` (string) |
| `TR_SETTING_DOWNLOAD_DIR=/downloads/42` | `download-dir` `"/downloads/42"` |
| `TR_SETTING_PEER_LIMIT_GLOBAL=abc` (wrong type) | daemon ended with `peer-limit-global` 200 (its default) |
| `TR_SETTING_FOO=1` | exit 1: `entrypoint: TR_SETTING_FOO: unknown setting 'foo' (see: docker run --rm IMAGE transmission-daemon -d)` |
| `TRANSMISSION_RPC_USERNAME=alice` + `_PASSWORD=s3cret` | `rpc-authentication-required` true, `rpc-password` replaced by `{...}` salted hash, container `healthy` in 6 s |
| `transmission-remote -l` without credentials | `401: Unauthorized`, rc 1 |
| `transmission-remote -n alice:s3cret -l` | works, rc 0 |
| `docker exec -e TR_AUTH=alice:s3cret ... transmission-remote -ne -l` | works, rc 0 |
| `transmission-remote -n alice:nope -l` | `401: Unauthorized` |
| `/usr/local/bin/healthcheck.sh` in the auth container | rc 0 |
| `TZ=Europe/Paris date` | CET time (`TZ` honoured) |
| image config | user `1000:1000`, volumes `/config /downloads /watch`, ports `9091/tcp 51413/tcp 51413/udp`, entrypoint `entrypoint.sh`, healthcheck interval 30 s, timeout 10 s, start period 20 s, retries 3 |
| image contents | `/usr/local/bin`: entrypoint.sh, healthcheck.sh, transmission-create, -daemon, -edit, -remote, -show; `TRANSMISSION_WEB_HOME=/usr/share/transmission/public_html`; manual packages `ca-certificates jq libcurl4t64 libssl3t64 tzdata`; licence `/usr/share/doc/transmission/COPYING` |
| `transmission-remote --help` | `-a/--add`, `-n/--auth <user:pw>`, `-ne/--authenv` exist; `-a` not run (it starts network traffic) |

## Not done here

- `scripts/docker-smoke.sh` and the `:amd64` build (other units). `scripts/docker-build.sh` was present but not read or run.
- The acceptance test `scripts/real-torrent.sh rusty-transmission/transmission:latest` is for the user to run (public network).
