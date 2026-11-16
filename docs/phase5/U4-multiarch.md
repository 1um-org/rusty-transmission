# P5-U4: multi-arch build script and amd64 image (evidence)

Status: **BLOCKED.** `scripts/docker-build.sh` works, but the amd64 image does not build: `crates/libtransmission`
does not compile for `x86_64`. The checks in step 3 were not run because no amd64 image exists. Dockerfile not changed.

Date 2026-11-16, host Darwin arm64, Docker 29.4.0 (OrbStack, buildx builder `orbstack`, docker driver, BuildKit v0.29.0),
branch `port`.

## Script

`scripts/docker-build.sh [amd64|arm64 ...]` (or `PLATFORMS=`; default both). One
`docker buildx build --platform linux/<arch> --load --progress=plain -f docker/daemon/Dockerfile -t <repo>:<arch> .` per arch,
log `ci-logs/docker-build-p5-<arch>.log`, prints id and size per arch, exits 1 on the first failed build, checks
`.Architecture`, tags `:latest` to the host-native arch only when that image exists. `IMAGE` / `TAG_PREFIX` change the
repository name. No `--push`, no `docker push`, no login (grep-checked). `bash -n` passes.

## amd64 build

```
perl -e 'alarm shift; exec @ARGV' 5400 scripts/docker-build.sh amd64
```

- Wall time 515 s (8 min 34 s) until failure, in the `cargo build` step (`[builder 9/9]`, emulated amd64 under OrbStack).
  The stages before it (base image pull, apt install, crate fetch) took about 4 min.
- Result: exit 1 (from the script's failure branch; not separately captured because perl `exec`s the script).
- Error (from `ci-logs/docker-build-p5-amd64.log`):
  - `crates/libtransmission/src/clients.rs:287:25`: `let buf_in: *const u8 = buf;` where `buf` is `*mut i8`.
  - `crates/libtransmission/src/torrent.rs:7563`: `cb(this, szold.c_str(), sznew.c_str(), error, callback_user_data);`
    passes `*const u8` where the callback expects `*const i8`.
  - Cause: `c_char` is `i8` on x86_64 and `u8` on aarch64, so the code compiles on arm64 (U1) and fails on amd64.
    U1's arm64-only build could not catch this.
- Fix needed (not done here, outside this unit): use `c_char` (or `as *const c_char` casts) at those two sites. Then rebuild
  `scripts/docker-build.sh amd64` and run step 3 (`--platform linux/amd64` arch / health / web UI / `transmission-remote -l` / stop).

## Images after the run

| Image | Arch | Id | Size |
|---|---|---|---|
| `rusty-transmission/transmission:arm64` | arm64 | `sha256:6f56922e51b6…` | 124,413,120 bytes (124 MB) |
| `rusty-transmission/transmission:latest` | arm64 | same id | unchanged |
| `rusty-transmission/transmission:amd64` | - | not created | - |

`:latest` still points at the arm64 image. No `p5-u4-amd64` container was created, so nothing to remove.

## Not done

- amd64 image size: unknown (no image).
- Checks in step 3 (arch, `transmission-show --version`, detached run, health, `/transmission/web/` 200, `transmission-remote -l`, `docker stop`).

## amd64 after the c_char fix (U4d)

Command: `PLATFORMS=linux/amd64 perl -e 'alarm shift; exec @ARGV' 7200 scripts/docker-ci.sh` (one run, no retry needed).

- Source: commit `51e32fb` (U4b, the c_char fixes; the script's header line reports `git=51e32fb`). While the run was in
  progress, two commits landed on `port` from another worker: `a012e15` and `7e59ed9` (U4c). Both only add
  `#[cfg(test)]` regression tests (`crates/libtransmission/src/tests/phase5_regress.rs`, `magnet_metainfo.rs` test module),
  so the release binaries match `51e32fb`. The smoke log's `git=a012e15` was read from HEAD at 11:47, after the build finished.
- Build: `build=38s` (`[builder 9/9]` `cargo build --release` compiled `libtransmission`, `utils`, `daemon` with no errors;
  dependency crates and the base image were cached from earlier attempts). Log: `ci-logs/docker-build-p5-amd64.log`.
- Image: `rusty-transmission/transmission:amd64`, id `sha256:17832f1d2685…`, size 102,319,975 bytes (102.3 MB).
  The arm64 image is 124 MB; the amd64 image is smaller.
- `docker image inspect -f '{{.Architecture}}'`: `amd64`.
- `:latest` was not changed by the amd64 run; it still points at arm64 (the script tags `:latest` only for the host-native arch).

Smoke (`scripts/docker-smoke.sh`, `PLATFORM=linux/amd64`, log `ci-logs/docker-smoke-p5-amd64.log`):

| Step | Result | Notes |
|---|---|---|
| 1 non-root user, architecture | PASS | `Config.User=1000:1000`, `Architecture=amd64`, `uname -m` x86_64 |
| 2 fresh run becomes healthy | PASS | healthy after about 6 s; settings.json written to /config |
| 3 web UI | PASS | `/transmission/web/` 200, `index.html` and `transmission-app.js` equal upstream |
| 4 transmission-remote | PASS | `-l` and `-si` in the container and from a second container |
| 5 env vars, auth | PASS | unauthenticated and wrong password both 401; authenticated 200; healthcheck cases behave as specified |
| 5b wrong-typed env, mounted settings, --user | PASS | `TR_SETTING_DHT_ENABLED=no` and `TR_SETTING_PEER_LIMIT_GLOBAL=abc` both refuse to start; `--user 4242:4242` works |
| 6 clean stop, persistence, restart | PASS | `docker stop` exit 0 in 0 s; `speed-limit-up 321` survives restart |
| 7 real-torrent selftest (IMPL=both) | PASS | ref and rust both ok; 7 files SHA-256 identical. Log `ci-logs/real-torrent-docker-smoke-p5-amd64.log` |
| 8 seed-on (reference leecher from image seeder) | PASS | leecher reached 100 %, 7 files match; image daemon uploaded 31,684,556 bytes |
| 9 image leecher downloads from image seeder | PASS | 7 files verified in /downloads/complete, owned by uid 1000 |

Result: `DOCKER-SMOKE PASS`; `docker-ci.sh` summary `linux/amd64  ok (38s)  PASS (136s)`; `DOCKER-CI PASS`.

DOCKER-CI amd64: PASS (build 38 s, smoke 136 s, image 102.3 MB, arch amd64, 10 of 10 smoke steps PASS)
