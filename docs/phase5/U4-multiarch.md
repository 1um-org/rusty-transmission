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
