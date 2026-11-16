# P5-U6: fixes for the U5 review, `scripts/docker-ci.sh`

Date 2026-11-16, host macOS arm64, Docker Desktop. Files changed: `docker/daemon/{entrypoint.sh,healthcheck.sh,compose.yaml}`, `docs/docker.md`,
`scripts/docker-smoke.sh`, `scripts/docker-ci.sh` (new), `tools/realtorrent/rt_driver.py` (new options only). Nothing under `crates/` was touched.
Result: 18 findings fixed (F1-F8, F10-F14, F16, F17, F19-F21; F4 and F6 with a stated residual), 4 rejected (F9, F15, F18, F22).

## Per finding

| ID | Result | How |
|---|---|---|
| F1 | fixed | `compose.yaml` publishes `"127.0.0.1:9091:9091"` (comment: set `TRANSMISSION_RPC_USERNAME/PASSWORD` first, then change the line); peer port stays on all interfaces. `docs/docker.md` Run (`-p 127.0.0.1:9091:9091`), compose bullet list and Security (names the `script-torrent-done-*` code-execution path). Checked: `docker compose up` shows `9091/tcp -> 127.0.0.1:9091`, `51413 -> 0.0.0.0`. |
| F2 | fixed | `environment:` is now an active key with active entries `TRANSMISSION_RPC_USERNAME=${...:-}`, `TRANSMISSION_RPC_PASSWORD=${...:-}`, `TZ=${TZ:-UTC}`; examples are commented below as further `- ` lines. `docker compose config` shows the three as `environment`, and with `TRANSMISSION_RPC_USERNAME=a TRANSMISSION_RPC_PASSWORD=b` set they carry through. Empty values mean no login (the entrypoint treats both-empty as unset). |
| F3 | fixed | `entrypoint.sh` validates by the key's type from `transmission-daemon -d`: boolean keys need `true`/`false`, number keys a JSON number, else exit 1 with `entrypoint: TR_SETTING_X: expects a boolean ... got '...'` / `expects a number`. Verified by hand (`DHT_ENABLED=no`, `PEER_LIMIT_GLOBAL=abc`) and by smoke step 5b. Docs updated (the old "ignored by the daemon" paragraph removed). |
| F4 | fixed, residual | The entrypoint does `chmod 0600 settings.json` before any secret is written (checked: mode 600 when the daemon is started, using a stub daemon). The daemon itself rewrites the file within seconds of start with its `umask` setting (observed 0664; upstream `file-posix.cc` uses 0666 too, so this is upstream behaviour and Rust code is out of scope). Docs, Settings: say so and give the two mitigations (`TR_SETTING_UMASK=077`, `chmod 700 config`). No smoke mode check: it cannot be asserted on a running container because of the daemon's early save. |
| F5 | fixed | `docker-smoke.sh` step 9: a second image container (fresh volumes, image entrypoint, default settings, no overrides) gets the torrent over RPC (`rt_driver.py run --download-dir "" --check-dir /dl/complete`, both new options, defaults unchanged) and downloads it from the image seeder; 7 files SHA-256-verified in `/downloads/complete`, owned by uid 1000, clean stop exit 0. `docs/docker.md` acceptance section says what the one-liner does and does not cover. `real-torrent.sh` IMAGE mode left as is. |
| F6 | fixed | `healthcheck.sh` reads `rpc-bind-address` (wildcard probed on 127.0.0.1; other IPv4/IPv6 literals used, IPv6 bracketed) from settings.json. Verified: `TR_SETTING_RPC_BIND_ADDRESS=127.0.0.2` stays healthy-probing (rc 0). Limit found: with `::1` the daemon logs "Serving on [::1]:9091" but the port does not accept connections (not a script issue; documented as not verified). |
| F7 | fixed | `healthcheck.sh` now tolerates 401 only when no credentials are known; a 401 with credentials fails. Smoke step 5 asserts: derived credentials exit 0, wrong `TRANSMISSION_RPC_PASSWORD` non-zero, wrong `TR_AUTH` non-zero, no credentials exit 0 (401 path). All four ok in the run below. |
| F8 | fixed | Docs Build: only `:arm64` builds today; amd64 marked blocked on the `c_char` bug (P5-U4b); size updated to the new image (124,416,978 bytes). |
| F9 | rejected | Owner decision "keep upstream licensing" and `Cargo.toml` `license-file = "COPYING"`; which licence governs the Rust port is a COORD question (root `LICENSE` is Apache-2.0). Image still ships `COPYING`. Flag for COORD. |
| F10 | fixed | `init: true` in compose, `--init` in the docs run example, with a note. Compose up verified (`init=true`, healthy in 10 s, clean down). |
| F11 | fixed | Healthcheck matches only `*"401: Unauthorized"*`. |
| F12 | fixed | `rpc-url` read from settings.json; `http://<host>:<port><rpc-url without trailing slash>` passed to transmission-remote (it appends `/rpc/`). Verified with `TR_SETTING_RPC_URL=/foo/` plus a bind address and authentication: healthcheck rc 0, wrong password non-zero. The documented limitation removed. |
| F13 | fixed | The entrypoint warns on stderr for `tr_setting_*` spellings other than the upper-case prefix (`entrypoint: warning: tr_setting_x is ignored ...`); docs say it. |
| F14 | fixed | Docs Volumes: read-only `/config` not supported, why. |
| F15 | rejected | Digest pinning needs a registry lookup and is deferred to P5-VR (as the review itself says); the tag pins the Rust version already. |
| F16 | fixed | Docs Volumes: anonymous volumes note (`docker rm -v`, `docker volume prune`). |
| F17 | fixed | Docs Run example exports the credentials in the shell and uses `-e NAME` without a value; notes `docker inspect` visibility and `--env-file`. |
| F18 | rejected | `docs/phase5/U1-image.md` is a historical record of the first build (and outside this unit's file list); `docs/docker.md` carries the current size. |
| F19 | fixed | Smoke step 5b: wrong-typed env value (bool and number, exit 1 and message), mounted settings.json on a volume (authentication only in the file: healthy via 401, unauthenticated 401, login works, `TR_SETTING_SPEED_LIMIT_DOWN=55` beats the file's 11), `--user 4242:4242` with volumes owned by 4242 (healthy, uid 4242, settings.json written). Note: Docker re-initialises the owner of an *empty* named volume at every mount, so the prepared volumes get a file first. |
| F20 | fixed | `cleanup` copies `$WORK` to `ci-logs/docker-smoke-p5-<tag>.work/` when there is a failure or `KEEP=1`, and removes a stale copy otherwise. |
| F21 | fixed | The expected file count comes from the `gen` output (`files`) in steps 8 and 9. |
| F22 | rejected | A second concurrent run stops with a clear message; per-run names would change `real-torrent.sh`'s network/volume names, which other scripts and the cleanup logic rely on; not worth the risk. (smoke-script names are already per run.) |

## docker-ci

`scripts/docker-ci.sh`: for each platform in `PLATFORMS` (default `linux/arm64 linux/amd64`) runs `scripts/docker-build.sh <arch>` then `IMAGE=rusty-transmission/transmission:<arch> PLATFORM=<platform> scripts/docker-smoke.sh`, continues after a failure, prints a summary table, last line `DOCKER-CI PASS` or `DOCKER-CI FAIL: <platform build|smoke;...>`, exit 0/1, log `ci-logs/docker-ci-p5.log`, no push, no login. amd64 was not run (build blocked by P5-U4b). `PLATFORMS=linux/s390x` gives `DOCKER-CI FAIL: bad PLATFORMS=linux/s390x`, exit 1.

Run (`PLATFORMS=linux/arm64 scripts/docker-ci.sh`, after `scripts/docker-build.sh arm64`, 2026-11-16 11:32-11:34 UTC):

```
PLATFORM       BUILD          SMOKE
linux/arm64    ok (18s)       PASS (134s)
DOCKER-CI PASS
```

Smoke steps 1-9 all ok, including 5b and 9 (log `ci-logs/docker-ci-p5.log`, `ci-logs/docker-smoke-p5-arm64.log`). An earlier smoke run found a bug in my 5b `--user` case (empty-volume ownership, see F19), fixed before the PASS run. No `p5-*` containers or volumes were left.

## Compose check (`docs/phase5/U3-compose.md` procedure, project `p5-compose`, scratch dir `target/p5-compose/`)

`docker compose -p p5-compose config -q` ok; `up -d --no-build` started; health `starting` at 5 s, `healthy` at 10 s; web UI 200; `transmission-remote -l` rc 0; ports `9091/tcp -> 127.0.0.1:9091`, `51413` tcp/udp on all interfaces; `init=true`; `down -v` removed container and network.
