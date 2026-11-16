# P5-VR: final verification (Docker delivery)

Date 2026-11-16, host macOS arm64 (Docker Desktop / OrbStack, buildx driver `docker`, amd64 emulated).
Command: `NO_CACHE=1 PLATFORMS="linux/arm64 linux/amd64" perl -e 'alarm shift; exec @ARGV' 10800 scripts/docker-ci.sh`
(run from the repo root; nothing pushed, no registry login). Log: `ci-logs/docker-ci-p5.log`.

## HEAD and build context

- HEAD at the start of this unit: `d45472c`. HEAD moved during the run (the Phase 4 and Phase 5 coordinators committed
  in the same tree): `docker-ci` logged `c0c7270` at start, the smoke tests logged `d495939` and `1e0610d`.
- `git diff d45472c HEAD -- crates Cargo.toml Cargo.lock upstream docker/daemon tools COPYING` is empty, so the build
  context (the `.dockerignore` allow-list) is identical to `d45472c` and the images equal the sources at HEAD.
- Untracked `crates/libtransmission/transmission-test-*` directories existed before the run (test leftovers). They match
  `**/transmission-test-*` in `docker/daemon/Dockerfile.dockerignore`, so they are not in the build context.
- Only change made in this unit: `scripts/docker-build.sh` gained the `NO_CACHE=1` switch (passes `--no-cache` to
  `docker buildx build`). Not in the build context.
- The builds used `--no-cache` for all Dockerfile layers. BuildKit cache mounts (cargo registry, `target/`) persist
  between builds by design, so the Rust compile step itself was incremental (about 29 s of `cargo build` on arm64).

## DOCKER-CI result

Final line of `ci-logs/docker-ci-p5.log`: `DOCKER-CI PASS` (exit 0). Summary from the log:

| Platform | Build | Build time | Smoke | Smoke time |
|---|---|---|---|---|
| linux/arm64 | ok | 51 s | PASS | 132 s |
| linux/amd64 (emulated) | ok | 222 s | PASS | 135 s |

Every smoke step passed on both platforms (logs `ci-logs/docker-smoke-p5-arm64.log`, `ci-logs/docker-smoke-p5-amd64.log`;
`DOCKER-SMOKE PASS` with 0 failures):

| Step | Check | arm64 | amd64 |
|---|---|---|---|
| 1 | Config.User 1000:1000, `id` uid 1000, PLATFORM equals image architecture | PASS | PASS |
| 2 | fresh run with /config /downloads /watch becomes healthy; PID 1 owned by uid 1000 | PASS | PASS |
| 3 | web UI index.html 200, JS asset 200 and content-type, both equal upstream | PASS | PASS |
| 4 | `transmission-remote -l` / `-si` in the container and from a second container | PASS | PASS |
| 5 | env `TR_SETTING_*` and `TRANSMISSION_RPC_*`: 401 without or with wrong login, 200 with login, settings.json, healthcheck.sh with/without credentials | PASS | PASS |
| 5b | wrong-typed or unknown env value refuses start; mounted settings.json; `--user 4242:4242` | PASS | PASS |
| 6 | `docker stop` exit 0 within 10 s; settings persist and restart on the same volumes | PASS | PASS |
| 7 | `real-torrent.sh --local-selftest` with this image (IMPL=both): Rust and reference SHA-256 identical | PASS | PASS |
| 8 | seed-on: reference leecher downloads 100 % from the image daemon; uploadedEver >= totalSize | PASS | PASS |
| 9 | image leecher with default settings downloads from the image seeder; 7 files verified, uid 1000 | PASS | PASS |

## Image inspection (`docker image inspect`, `docker run --rm --platform <p> <image> sh -c 'id; ls /usr/local/bin'`)

| Field | `:arm64` | `:amd64` |
|---|---|---|
| Image id | `sha256:41f67364ec6b…` | `sha256:8b258eb1affc…` |
| Architecture | arm64 | amd64 |
| Size | 124,417,234 bytes (124.4 MB) | 102,319,975 bytes (102.3 MB) |
| Config.User | 1000:1000 | 1000:1000 |
| Config.ExposedPorts | 9091/tcp, 51413/tcp, 51413/udp | same |
| Config.Volumes | /config, /downloads, /watch | same |
| Config.Healthcheck | CMD /usr/local/bin/healthcheck.sh; interval 30 s, timeout 10 s, start period 20 s, retries 3 | same |
| Config.Env (names) | PATH, TRANSMISSION_WEB_HOME, HOME | same |
| Created | 2026-11-16T11:51:44Z | 2026-11-16T11:57:38Z |
| `docker run --platform` `id` | uid=1000(transmission) gid=1000(transmission) | same |
| `ls /usr/local/bin` | entrypoint.sh, healthcheck.sh, transmission-create, transmission-daemon, transmission-edit, transmission-remote, transmission-show | same |

`:latest` is the arm64 image: `rusty-transmission/transmission:latest` id = `sha256:41f67364ec6b…` (same as `:arm64`), architecture arm64.

## Compose recheck (`docker/daemon/compose.yaml`, project `p5-compose`)

Run from a scratch copy in `target/p5-compose-vr/` (git-ignored; bind-mount dirs created there).

- `docker compose -p p5-compose config -q`: rc 0.
- `docker compose -p p5-compose up -d --no-build`: rc 0; container `transmission` created and started.
- health: `starting` at 5 s and 10 s, `healthy` at 15 s.
- web UI `GET http://127.0.0.1:9091/transmission/web/`: 200.
- `docker compose -p p5-compose exec -T transmission transmission-remote -l`: rc 0 (empty list, `Sum: None`).
- `docker compose -p p5-compose down -v`: rc 0; container and network removed; no p5 volumes existed.

## Acceptance-test readiness (not run)

- `scripts/real-torrent.sh --help` lists the Phase 5 form: `scripts/real-torrent.sh <image>` (the Rust daemon runs from
  `<image>`, same as `IMAGE=<image>`).
- Code path for `scripts/real-torrent.sh rusty-transmission/transmission:latest`: the first positional argument sets
  `POS_IMAGE`, then `IMAGE`; the script checks `docker image inspect` for the image and the reference image
  (`rusty-transmission/reference:4.1.4`, present). In `run_impl rust` it runs `docker run ... --entrypoint sh "$image" -c
  'exec "$DAEMON" -f -g /cfg ...'` with `DAEMON=transmission-daemon` (found on PATH in `/usr/local/bin`), so the Rust
  daemon from that image is the one under test. For a non-root image it first chowns the fresh volumes to the image user.
- Without `--local-selftest` the script uses the public Sintel torrent (`tools/realtorrent/sintel.torrent`, sha256
  checked: `4c8fdad0…`), DHT/PEX/uTP on, and contacts the public network. Per the brief it was NOT run by an agent; the
  user runs it.

## Notes

- `scripts/docker-ci.sh` and `docker-smoke.sh` were used unchanged. `scripts/docker-build.sh` changed only for `NO_CACHE`.
- Phase 4 soak containers (`soaklong-*`) were running on the host during the compose check; no port conflict occurred.
