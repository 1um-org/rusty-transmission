# Phase 5 handover (Docker delivery)

**User acceptance test (contacts the public network; agents never run it, D-168). From the repo root:**

```
scripts/real-torrent.sh rusty-transmission/transmission:latest
```

(Downloads Blender's "Sintel", CC BY 3.0, 11 files, 129 MB, with the Rust daemon from the final image and with the C++ reference, then cross-checks SHA-256; last line `REAL-TORRENT PASS` / `REAL-TORRENT FAIL: ...`. `:latest` is the host-native arm64 image; `scripts/real-torrent.sh rusty-transmission/transmission:amd64` tests the amd64 one under emulation. Needs `rusty-transmission/reference:4.1.4` locally. Details: `scripts/real-torrent.sh --help`, D-179.)

Branch `port`. Start 3b46180 (Phase 4 COORD1 handover), end at the commit that adds this file. Decisions D-201 to D-206. Per-unit log: `handover/phase-5-wip.md`. Brief: `handover/coord-brief-phase-5.md` (Y1-Y6). Evidence `docs/phase5/`, logs `ci-logs/docker-*-p5*.log`. A Phase 4 COORD worked in the same tree in parallel (U11, UA2, soak, upstream-watch); only Phase 5 paths were committed by Phase 5.

## Exit criteria

| Criterion | Status | Evidence |
|---|---|---|
| Y1. Multi-stage Dockerfile; slim runtime (Rust daemon, `transmission-remote/-create/-edit/-show`, needed libs, CA certs, web UI, licence); non-root; volumes `/config` `/downloads` `/watch`; 9091/tcp, 51413/tcp+udp; RPC healthcheck; env / mounted settings.json | **met** | `docker/daemon/{Dockerfile,Dockerfile.dockerignore,entrypoint.sh,healthcheck.sh}`. Builder `rust:1.100.0-trixie`, runtime `debian:trixie-slim`, uid/gid 1000, `TRANSMISSION_WEB_HOME` set. Env: `TR_SETTING_<KEY>` (matched against the daemon's own settings keys; typed; unknown or wrong-typed = refuses to start), `TRANSMISSION_RPC_USERNAME/PASSWORD`; mounted settings.json honoured, env wins. `docs/phase5/U1-image.md`, D-202; review fixes `U6-fixes.md`, D-204. Inspect table in `docs/phase5/VR.md`. |
| Y2. linux/amd64 + linux/arm64 (buildx, local, nothing pushed) | **met** | `scripts/docker-build.sh` (one platform per `buildx --load`, `NO_CACHE=1`, never pushes). arm64 124.4 MB, amd64 102.3 MB. The first amd64 build found a **real bug**: the translation assumed `c_char` = u8 (aarch64); 3 compile errors + 4 silent sign-extension divergences fixed to upstream `char` semantics (51e32fb, DEV row), 4 regression tests that fail pre-fix on amd64 (7e59ed9); full suite 758/0/14 on amd64 (emulated) and arm64 (`docs/phase5/U4b-x86.md`, D-203, D-205). |
| Y3. Compose example + usage docs | **met** | `docker/daemon/compose.yaml` (RPC published on 127.0.0.1 by default, D-204), `docs/docker.md`. Compose up → healthy, web UI 200, `transmission-remote -l`, down -v (`U3-compose.md`, rechecked in VR). |
| Y4. CI smoke on every image | **met** | `scripts/docker-smoke.sh` + `scripts/docker-ci.sh` (build + smoke per platform). Steps: non-root/arch; fresh run healthy; web UI + asset 200; `transmission-remote` in-container and cross-container; env/auth (401/200); bad env refuses start; mounted settings.json; `--user`; clean stop ≤10 s + restart on same volumes; `real-torrent.sh --local-selftest` with the image (multi-file, Rust and reference SHA-256 identical); seed-on to a reference leecher (100 %); image-to-image transfer, 7 files verified (`U2-smoke.md`, `VR.md`). |
| Y5. Final rebuild from latest commit + smoke both arches | **met** | VR 7884160: `NO_CACHE=1 PLATFORMS="linux/arm64 linux/amd64" scripts/docker-ci.sh` → `DOCKER-CI PASS`, every step PASS on both. Context = HEAD d45472c (no uncommitted changes under `crates`, `Cargo.*`, `upstream`, `docker/daemon`; later commits touch docs/scripts only). Note: `--no-cache` rebuilds every layer, but the Dockerfile's BuildKit cache mount keeps `/src/target`, so `cargo build` was incremental (cargo fingerprints; D-206). No Rust change was pending from Phase 4: U11 ended "not a Rust defect" (824c571). |
| Y6. Public real-torrent test against the final image | **ready, not run (user's test)** | Command above. `scripts/real-torrent.sh <image>` runs the Rust daemon from that image (VR read-through, `--help`); its `IMAGE` mode works with the non-root image (volume chown fix, 90d687c) and passes the local selftest on both arches. PLAN's exit wording "a fresh `docker run` downloads and seeds a real torrent" is met on a local private swarm (Y4 steps 7-9); the public download is the user's acceptance step. |

## Bugs fixed in Phase 5

| Id | Bug | Fix | Test |
|---|---|---|---|
| X86-1..3 | amd64 does not compile: `u8` where `c_char` (i8) expected (clients.rs, torrent.rs, strbuf test) | upstream `char` → `c_char` (51e32fb) | amd64 build + suite |
| X86-4..7 | silent sign-extension divergences on signed-char platforms (clients.rs peer-id decoding: Blizzard, Transmission, BitSpirit; magnet base32) | same (51e32fb, DEV row) | `tests/phase5_regress.rs` ×3, `magnet_metainfo.rs` test (7e59ed9): fail pre-fix on amd64 |

## Not fully met / notes

- **Public download not run by agents** (D-168); the user runs the command above.
- **amd64 is emulated** on this arm64 host (OrbStack): amd64 tests and smoke ran under emulation, never on native x86_64 hardware.
- Final build incremental inside the BuildKit target cache (see Y5). A fully cold build can be forced with `docker builder prune` before `scripts/docker-build.sh`; not done (shared builder cache with other projects).
- Images are local only (`rusty-transmission/transmission:{arm64,amd64,latest}`); no registry, no multi-platform manifest (the local image store keeps one platform per tag).
- Review rejections F9, F15, F18, F22 with reasons in `docs/phase5/U6-fixes.md`. Upstream behaviour kept: settings.json saved 0664 (umask 002); RPC not on `[::1]` with bind 0.0.0.0, same as the reference (V6, `docs/phase5/V6-ipv6-rpc.md`).
- Two worker commits (9c30546, d45472c) carry `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>` instead of `Co-Authored-By: Claude <noreply@anthropic.com>`; left unrewritten (D-204).
- Default RPC whitelist is off inside the container (needed for port mapping); docs and compose steer to a password or loopback binding.

## What Phase 6 needs

- Phase 4 open items still apply (`handover/phase-4.md`): faithful upstream bugs logged not fixed (UB-*), cross-thread `Cell`s in `completion.rs`, Miri coverage gaps, the 72 h soak the Phase 4 COORD started (86ff9b8).
- Portability: audit for other target-dependent C types beyond `c_char` (`c_long` on 32-bit, `size_t` assumptions) if 32-bit or non-Linux targets are wanted; add a native x86_64 CI runner.
- Any Phase 6 change must keep `scripts/docker-ci.sh` (both platforms) and the user acceptance command passing; rebuild with `NO_CACHE=1`.
- Possible image improvements: `PUID/PGID` remapping, optional cold-build CI job, SBOM/labels (OCI `org.opencontainers.image.*`).
