# Housekeeping audit (read-only)

Snapshot: branch `port`, HEAD now `94a713a` (the session-start snapshot said `6f61e78`). Nothing was deleted, moved, built or committed. Only this file was written.

## 1. Untracked `transmission-test-*` sandboxes

- Count: **193** directories, all under `crates/libtransmission/` (`find . -path ./target -prune -o -path ./.git -prune -o -type d -name 'transmission-test-*' -print`). Zero under `target/`, `$TMPDIR` (`/var/folders/72/.../T/`), `/tmp`, `/private/tmp`.
- Contents: **157** hold only `lock` (0 bytes, mode 600), some also empty `Downloads/` and `blocklists/`. **36** are completely empty. `git status` shows only the 157 (git does not list empty dirs), so git undercounts by 36.
- mtimes: 16 Nov, earliest 01:48, latest 14:51 (`stat -f %Sm`). Handover `handover/phase-6.md:142` calls them "leftover test litter", not deleted.
- Creator: `crates/libtransmission/src/tests/test_fixtures.rs`
  - `:249-257` `Sandbox::new()` calls `getDefaultParentDir()` then `createSandbox(parent, b"transmission-test-XXXXXX")`.
  - `:291-301` `createSandbox` builds `<parent>/transmission-test-XXXXXX` and calls `tr_sys_dir_create_temp` (`mkdtemp`, `file_posix.rs:1788-1797`).
  - `:314-329` `getDefaultParentDir()` returns `$TMPDIR` if set, else `tr_sys_dir_get_current()` (the cwd).
  - `:261-265` `impl Drop for Sandbox` calls `rimraf` (`:338-353`).
  - Used by `SandboxedTest::__new` (`:611`) and by 19 test files (`grep -rln Sandbox crates`), e.g. `config_dir_lock_test.rs:30`, `blocklist_test.rs`, `session` tests.
  - Three other call sites pass `TempDir()` (`shim/gtest.rs:79`, = `$TEST_TMPDIR` or `/tmp/`): `utils_test.rs:471`, `torrent_metainfo_test.rs:248`, `announce_list_test.rs:699`. None of these leave litter.
- Why they stay (two causes):
  - **Cwd-relative fallback (main cause).** `scripts/dev.sh:15-20` runs the container with `-w /w` and no `TMPDIR`. `docker/dev/Dockerfile` sets no `TMPDIR` either. So `getenv("TMPDIR")` is null and the parent becomes the cwd, which under `cargo test` is the package dir `/w/crates/libtransmission`. That is the host's `crates/libtransmission/`. Evidence: `ci-logs/ci-p6-u19.log` (`Couldn't read '/w/crates/libtransmission/transmission-test-YX8qdf/...'`), and 19 ci-logs mention these names. On the host with `TMPDIR` set, nothing is left behind.
  - **No cleanup on abnormal exit.** `Drop` does run on normal end and on panic (`shim/gtest.rs:674-712`: `catch(|| drop(fx))`). It does not run when the process aborts: `crates/libtransmission/src/tr_assert.rs:93` (`std::process::abort()`), `crates/libtransmission/src/tests/web_test.rs:101` (abort on stuck test), or a killed container or Ctrl-C. Each abort leaves the running test's sandbox. The 36 empty dirs fit "killed right after `mkdtemp`". Which abort or kill produced the 193 cannot be proven read-only (hypothesis).
- Upstream: `upstream/tests/libtransmission/test-fixtures.h:165-170` has the same `TMPDIR`-then-cwd fallback. It is not tagged as a deviation in `DEVIATIONS.md` (test_fixtures.001-008 do not cover it).
- Fix options:
  - (a) `getDefaultParentDir` falls back to `std::env::temp_dir()` instead of cwd (`test_fixtures.rs:328-329`). Record it as a new DEVIATIONS row.
  - (b) Or `scripts/dev.sh`: add `-e TMPDIR=/tmp` to the `docker run` line (`scripts/dev.sh:15-20`). No code change.
  - (c) `.gitignore`: add `**/transmission-test-*/` (defence only; `docker/daemon/Dockerfile.dockerignore:11` already excludes them from the image).

## 2. `.gitignore` and `git status`

- `.gitignore` ignores: `debug`, `target`, `**/*.rs.bk`, `*.pdb`, `**/mutants.out*/`, `rustc-ice-*.txt`, `artifacts/`, `__pycache__/`. It does not cover `transmission-test-*` or `ci-logs/`.
- `git status --porcelain` (201 lines, measured at start, saved to scratchpad `status.txt`):
  - 157 `??` `crates/libtransmission/transmission-test-*` (directories)
  - 22 `??` `ci-logs/*` (all `-p6-` names: `swarm-p4-*-p6-I1b.log`, `swarm-*-u8-*-p6-I1b.log`, `build-release-p6-I1b.log`, `ci-p6-u12.log`)
  - 5 `??` `docs/audit/` (`areas.md`, `dispatcher-brief.md`, `files/`, `progress-D1.txt`, `progress-D3.txt`)
  - 17 ` M` tracked `ci-logs/*` (see below)
- `git ls-files --others --exclude-standard` gives 192 untracked files, most of them the 157 `lock` files.
- Tracked `ci-logs/`: 967 files, 47 MB on disk. Modified tracked logs (rewritten by scripts, with `-p4`/`-p5`/`-p6` names): `asan-p4.log`, `ci-p6-u1.log`, `difftest-{lib,parsers,peer}-p4.log`, `disk-compat-p4{,-results.json,.log}`, `docker-build-p5-{amd64,arm64}.log`, `docker-ci-p5.log`, `docker-smoke-p5-{amd64,arm64}.log`, `miri-p4.log`, `real-torrent-docker-smoke-p5-{amd64,arm64}.log`, `rpc-diff-p4{,-results.json,.log}`.
- Writers (grep of `scripts/`, `tools/`):
  - `scripts/asan.sh:23` (`asan-p4.log`), `scripts/miri.sh:38` (`miri-p4.log`)
  - `scripts/difftest-lib.sh:66`, `difftest-parsers.sh:65`, `difftest-peer.sh:77` (`tools/difftest/compare*.py`)
  - `scripts/disk-compat.sh:173`
  - `scripts/rpc-diff.sh:72-74`
  - `scripts/docker-build.sh:23` (`LOGDIR=ci-logs`), `scripts/docker-ci.sh:22`, `scripts/docker-smoke.sh:44`
  - `scripts/swarm.sh:56` (`swarm-p4-$s$SUF.log`), `scripts/u11.sh`, `scripts/soak*.sh`, `tools/soak/analyse.py`, `tools/rpcdiff/report.py`, `tools/swarm/ut_udp.sh`
  - `ci-p6-*.log` and `real-torrent-docker-smoke-*` have no writer in `scripts/` or `tools/` (probably hand-run `tee`).
- Not ignored but noisy: `crates/libtransmission/transmission-test-*` (see 1).
- `.claude/settings.local.json` shows as ignored (`git status --ignored`) by a rule not in `.gitignore`. Not investigated.

## 3. Git refs

- Branches: local `main` `0ea0da0` (tracks `origin/main`); local `port` `94a713a` (no upstream, local only). Remote: `origin/main`, `origin/HEAD` (= `0ea0da0`). `git rev-list --count main...port` = 0 / 1180.
- Remote: `origin` = `https://github.com/1um-org/rusty-transmission.git`.
- Worktrees: only the main tree (`git worktree list`). `.git/worktrees/` does not exist.
- `target/wt/`: no worktree dirs, only 6 plain files (24 KB): `run-u13.sh`, `run_ud.sh`, `run_ue.sh`, `ue-before.log`, `ue-after.log`, `uf-runp6.sh`. Do not touch (per instruction).
- Stashes: none (`git stash list` empty).
- Tags: one, `port-1to1-baseline` `31c323b` (the rewrite-policy tag referenced in the coord brief).

## 4. Scratch files and sizes

- Repo root: no untracked loose files (checked each root file with `git ls-files --error-unmatch`). `artifacts/` and `target/` are ignored; `ci-logs/` is tracked.
- Loose files in `target/` top level (not build dirs):
  - `target/b1.txt` 63 371 B (Nov 14)
  - `target/b2.txt` 7 066 B (Nov 14)
  - `target/ex1.rs` 5 020 B, `target/ex2.rs` 2 047 B (Nov 14)
  - `target/ci-full.log` 13 607 B (Nov 14)
  - `target/i1b_dev.txt` 6 088 B, `target/i1b_c12.txt` 583 B (Nov 16)
  - `target/verify_fixed.rs.u19` 37 037 B (Nov 16)
  - `target/p6u18-env.sh` 420 B (Nov 16)
  - `target/vr2-before.count` 9 B (Nov 16)
  - `target/.rustc_info.json` is cargo's own cache, keep.
  - Not checked yet: whether handover or docs cite these names.
- Empty or near-empty: `target/tmp` (0 B), `target/rb` (12 KB), `target/real-torrent`, `target/docker-smoke`, `target/p5-compose*`, `target/wt` (24 KB).
- `artifacts/`: one file, `reference-4.1.4.tar.gz` (973 889 017 B, 929 MB, Nov 14). Grep of `scripts/`, `docker/*/Dockerfile*`, `docs/phase5` for `artifacts/` finds no use.
- `__pycache__`: `scripts/__pycache__/` (28 KB, `upstream-watch.cpython-314.pyc`), plus `tools/{overloads,difftest,depgraph,realtorrent,gen-mods,rpcdiff}/__pycache__`. All ignored by `__pycache__/`.
- `du -sh target` = 42 G. Top 15 (MB, mtime):
  - `target/linux` 6047 (11-15, in use: CARGO_TARGET_DIR in `scripts/dev.sh:19`)
  - `target/linux-asan` 4356 (11-15)
  - `target/linux-p5` 3496 (11-16)
  - `target/linux-u10d` 3475 (11-16)
  - `target/linux-u10e` 3464 (11-16)
  - `target/linux-p5-amd64` 3393 (11-16)
  - `target/soak` 3275 (11-16) (not named in the brief; check before touching)
  - `target/soak-long` 2774 (11-16) (do not touch)
  - `target/linux-u9a` 2290 (11-15)
  - `target/linux2` 1992 (11-15)
  - `target/linux-nightly` 1926 (11-15)
  - `target/linux-u9b` 1585 (11-15)
  - `target/debug` 874 (11-15, not the dev.sh target dir)
  - `target/linux-u10c` 746 (11-16)
  - `target/difftest-lib` 463 (11-16)
- Other stale per-unit dirs: `target/difftest-lib-u10e` 452, `target/u10c` 436, `target/u11` 358, `target/linux-u11` 342, `target/difftest-peer` 251, `target/s2-scratch` 62, `target/line-check` 45.

## 5. Tooling gaps

- `scripts/swarm.sh:61` (exact line):
  `    auto) case "$s" in tracker-smoke*|utp*|udp*|dht*|lpd*) export SWARM_ROUTE=1 ;; *) export SWARM_ROUTE=0 ;; esac ;;`
  - Does not cover `u7-*`. All 30 `u7-*` names in `tools/swarm/scen_u7.py` fall to `*` and get `SWARM_ROUTE=0`. Neither `scenarios.py` nor `scen_u7.py` sets the route.
  - UDP-dependent u7 scenarios: `u7-dht-*` (5), `u7-lpd-*` (4), `u7-transport-*` (2), plus any UDP-tracker ones (per-scenario check needed).
  - Confirmed in `docs/phase6/I3-swarm-env.md:5` and `:35` (`u7-lpd-ref-to-rs`: `deadline 400s exceeded`, 0 bytes, 0 peers).
- Devcheck: lives at `tools/devcheck/devcheck.py` (no wrapper, no README). Run by hand: `python3 -I tools/devcheck/devcheck.py <repo>` (`docs/phase4/VR-a.md:14`). Logs: `ci-logs/devcheck-p4-final.log`, `ci-logs/devcheck-p6-VR.log`.
- Not invoked by `scripts/ci.sh` (a wrapper around `scripts/ci-inner.sh`) or by `scripts/ci-inner.sh`. Its steps are `[a]` fmt, `[b]` build, `[c]` clippy, `[d]` `cargo test --workspace`, `[e]` line-check, `[f]` count-unsafe (`scripts/ci-inner.sh:15-62`).
- Root `Cargo.toml` has no `exclude` (`members = ["crates/*", "tools/difftest", "tools/line-check"]`). `tools/devcheck` is not a member, so cargo is not affected. The U6b-1 note about an `exclude` entry is stale.

## 6. `docs/phase6/shutdown-timing.md`

- Does not exist (`ls docs/phase6/shutdown-timing.md` fails). No file named `*shutdown*` outside `target/` and `.git/`. No reference to it anywhere in the repo, although `handover/coord-brief-audit.md:21` expects its findings folded in. Flag to the coordinator.

## Proposed housekeeping units

Ordered by risk. None deletes tests or tracked evidence cited by the phase handovers.

- **H1. Remove the 193 leftover sandboxes.** Paths: `crates/libtransmission/transmission-test-*` (directories only). Risk: none to tracked files (untracked, not cited as evidence, handover calls them litter). Gate: no `cargo test` running, then `git status --porcelain | grep -c transmission-test` = 0.
- **H2. Stop the sandboxes from landing in cwd.** Option (b) first: `scripts/dev.sh:15-20` add `-e TMPDIR=/tmp`. Option (a): `crates/libtransmission/src/tests/test_fixtures.rs:314-329` use `std::env::temp_dir()`, plus a DEVIATIONS row (test_fixtures.009 or similar). Risk: low, test-only. Gate: `scripts/ci.sh` (or `cargo test -p libtransmission`) leaves no new `transmission-test-*` in the crate dir.
- **H3. `.gitignore`: add `**/transmission-test-*/`.** Path: `.gitignore`. Risk: none. Gate: `git status` no longer lists sandboxes (after H1 and H2).
- **H4. Decide the `ci-logs` state.** Paths: 17 modified tracked logs and 22 untracked `-p6-` logs under `ci-logs/`. Do not delete or `git checkout` the modified ones (they hold the latest run output that handovers cite). Action: commit with the phase-6 work, or ask the owner. Risk: medium (evidence), repo size grows by a few MB. Gate: the cited `ci-logs/*` paths in `handover/phase-6.md` still resolve.
- **H5. Clear `target/` loose scratch files.** Paths: `target/{b1.txt,b2.txt,ex1.rs,ex2.rs,ci-full.log,i1b_dev.txt,i1b_c12.txt,verify_fixed.rs.u19,p6u18-env.sh,vr2-before.count}`. Pre-step: `grep -rl` each name in `handover/ docs/ ci-logs/`; keep any that are cited. Risk: low.
- **H6. Remove `__pycache__` dirs.** Paths: `scripts/__pycache__`, `tools/{overloads,difftest,depgraph,realtorrent,gen-mods,rpcdiff}/__pycache__`. Risk: none (ignored, regenerated).
- **H7. Trim finished per-unit build dirs under `target/`.** Candidates: `target/linux-u9a`, `linux-u9b`, `linux-u10c`, `linux-u10d`, `linux-u10e`, `linux-u11`, `u10c`, `u11`, `u11-bin-*`, `difftest-lib-u10e`, `difftest-peer`, `difftest-lib` (~ 12 GB). Keep `target/linux`, `target/soak-long`, `target/wt`, and any dir a handover names as evidence (grep first; `target/soak` needs a check). Risk: low-medium (repeat builds cost time; any cited `target/...` path goes dangling).
- **H8. Decide on `artifacts/reference-4.1.4.tar.gz` (929 MB) and `target/debug` (874 MB).** No script in this repo reads `artifacts/`; confirm the reference image build does not use it before removal. `target/debug` is not the dev.sh target dir. Risk: low-medium (network re-download for the tarball).
- **H9. Swarm route for u7.** Path: `scripts/swarm.sh:61`. Add a prefix or per-name rule for the UDP-dependent u7 scenarios (`u7-dht-*`, `u7-lpd-*`, `u7-transport-*`; check UDP-tracker ones). Risk: low. Gate: rerun `u7-lpd-ref-to-rs` and `u7-transport-mixed` and check `udp-route=1` in the header line.
- **H10. Run devcheck in CI.** Path: `scripts/ci-inner.sh` (new step `[g]`: `python3 -I tools/devcheck/devcheck.py /w`, fail on non-zero). Baseline: `ci-logs/devcheck-p6-VR.log`. Risk: low (more CI time, Python already present in the dev image). Gate: step exits 0 with 0 findings.
- **H11. Missing doc.** `docs/phase6/shutdown-timing.md` does not exist. Owner to decide whether the findings are needed (no file to fold in). Risk: none.
- **Keep (do not touch):** `target/wt/` (6 files), `target/soak-long/` (2.7 GB evidence), the branches and the `port-1to1-baseline` tag, and all tracked `ci-logs/`.
