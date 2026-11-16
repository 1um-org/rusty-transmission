# P5-U2: `scripts/docker-smoke.sh` evidence

`scripts/docker-smoke.sh [IMAGE]` (or `IMAGE=`; default `rusty-transmission/transmission:latest`; optional `PLATFORM=linux/amd64|linux/arm64`
passed to every `docker run --platform`). Last line `DOCKER-SMOKE PASS` / `DOCKER-SMOKE FAIL: <reasons>`, exit 0/1, log
`ci-logs/docker-smoke-p5-<tag>.log`. All objects are named `p5-smoke-<HHMMSS><pid>-*` and labelled `p5-smoke-run=<run>`, on one
`--internal` network; the EXIT/INT/TERM/HUP trap removes containers, volumes and the network (by label and by name prefix) and the
script fails if anything with its prefix is left behind. Helpers (python3, tracker, reference leecher) come from
`rusty-transmission/reference:4.1.4`; the image under test has no curl/python, so HTTP and RPC probes run in a helper container
(`tools/realtorrent/smoke_http.py`, new, stdlib only).

## What each step checks

| Step | Check |
|---|---|
| 1 | `Config.User` is 1000:1000, `docker run IMAGE id` is uid 1000/gid 1000, PID 1 of the running container is owned by 1000; with PLATFORM: `Architecture` equals it and `uname -m` inside the container is `aarch64`/`x86_64` accordingly |
| 2 | fresh `docker run` with named volumes on `/config`, `/downloads`, `/watch` goes `healthy` within 120 s (polled every 2 s); `settings.json` written |
| 3 | `GET /transmission/web/` 200 and byte-identical to `upstream/web/public_html/index.html`; `transmission-app.js` 200, `application/javascript`, byte-identical |
| 4 | `transmission-remote -l` and `-si` inside the container, and from a second container of the image on the network against the first (`transmission-remote <name>:9091`) |
| 5 | container with `TR_SETTING_SPEED_LIMIT_DOWN=123`, `_PEER_LIMIT_GLOBAL=77`, `_DHT_ENABLED=false`, `TRANSMISSION_RPC_USERNAME/PASSWORD`: values visible in `session-get`; unauthenticated RPC 401, wrong password 401, authenticated 200; `settings.json` has authentication on, user, and a salted-hash password (not plain text); `transmission-remote -ne -si` with `TR_AUTH` works, without credentials 401; `healthcheck.sh` rc 0 and container still `healthy` |
| 6 | `session-set speed-limit-up=321`, `docker stop -t 10` -> exit code 0 in <= 10 s, `settings.json` on the volume holds 321 (enabled), a new container on the same volumes is healthy and `session-get` returns 321 |
| 7 | `IMAGE=<image> IMPL=both TAG=docker-smoke-p5-<tag> scripts/real-torrent.sh --local-selftest` (7-file payload, web seed + seeder; reference then image daemon; per-file SHA-256 cross-check) must end in `REAL-TORRENT PASS`; its log is `ci-logs/real-torrent-docker-smoke-p5-<tag>.log` |
| 8 | tracker + payload (`rt_driver.py gen`, 7 files, 31 659 427 bytes, torrent without web seed) on the internal network; the payload is copied by the image user into the image volume `/downloads/complete`, the image container (fresh `/config`, `/watch`; DHT/PEX/LPD/uTP/port-forwarding off through `TR_SETTING_*`) is given the torrent via RPC (`rt_driver.py seed`), the tracker lists it as seeder; a reference C++ daemon with fresh volumes downloads it with `rt_driver.py run`: reached 100 %, verified, 7/7 files SHA-256 equal the checksums computed at generation; the image daemon's `uploadedEver` (31 684 556) covers `totalSize`; clean `docker stop` of the seeder (exit 0) |

## Run (PASS)

`scripts/docker-smoke.sh rusty-transmission/transmission:arm64` on Docker 29.4.0 aarch64, commit base `e4a0b2a` + working tree:
all 36 `ok:` lines, `# done: 0 failure(s)`, `DOCKER-SMOKE PASS`. Observed: healthy ~6 s after start (14 s in step 8 while the host was
busy), `docker stop` 0-2 s exit 0, step 7 `REAL-TORRENT PASS` (ref and rust 7 files identical), leecher at 100 % in ~12 s from the image
seeder. Nothing with prefix `p5-smoke-` remained (`docker ps -a`, `docker volume ls`, `docker network ls`). Log
`ci-logs/docker-smoke-p5-arm64.log`; the whole script takes about 12 min on this loaded host (each helper `docker run` costs several seconds).
Development reruns hit two test-side mistakes that were fixed in the script, not image defects: the `-l` header has leading spaces,
and `rpc-authentication-required`/`rpc-username` are not returned by `session-get` (checked in `settings.json` instead).

## Changes outside the new script

- `scripts/real-torrent.sh` (IMAGE mode only): with a non-root image the first selftest run failed (`cp: cannot create regular file
  '/cfg/settings.json': Permission denied`, the fresh named volumes `/cfg` and `/dl` are root-owned and the image runs as 1000:1000).
  Minimal fix in `run_impl`: when `IMAGE` is set and its `Config.User` is not root, a one-shot `docker run --user 0:0 --entrypoint chown IMAGE <user> /cfg /dl`
  hands the two volumes to that user. Public-run default behaviour, the `real-torrent.sh <image>` positional form, and BIN_DIR mode are unchanged.
  Evidence: `ci-logs/real-torrent-selftest-both.log` (IMAGE mode, PASS) and the step 7 log.
- `tools/realtorrent/rt_driver.py`: `seed` gets `--download-dir` (default `/dl`, so the selftest is unchanged).
- `tools/realtorrent/smoke_http.py`: new HTTP/RPC probe helper.

## Image defects found

None. (The only friction is that the image has no curl/python, which is by design; probes use a helper container.)
