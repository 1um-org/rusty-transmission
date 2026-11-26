# PLAN units: housekeeping and tooling (HK)

Part of `docs/audit/PLAN.md` (rules, gate codes G*, decisions PD-*). Paths are repo-relative. Review ids: A15-Bn = `docs/audit/review/tools-sys-infra.md`, HKn = its "Housekeeping and tooling" section, Hn = `docs/audit/housekeeping.md`.

Line format: **Risk · Gate · Depends · Parallel · Model · Size**.

---

### HK-01 Record the audit decisions (no code)
- What: add DECISIONS entries for PD-1..PD-8 (PLAN.md §3), the four user rulings (verbatim), the rewritten-module policy (PLAN.md §4) and the gate codes. Add a `docs/audit/PLAN.md` pointer to `handover/`.
- Where: `DECISIONS.md` (append), `LEDGER.csv` notes column convention (`1:1 mapping dropped (<unit>), last-1to1 <sha>`).
- Why: every later unit cites these; D-605(4) and the U11 Q4 "libc/paste only" property are superseded by the user's replacement rule (PD-2).
- Low · G0 (devcheck) · none · y · haiku · S
- Status: done (D-731, D-1405: B01 closed).

### HK-02 Stop `transmission-test-*` litter, then remove it (H1-H3, HK1-HK3, HK6)
- What: (a) `scripts/dev.sh:15-21` add `-e TMPDIR=/tmp`; (b) `crates/libtransmission/src/tests/test_fixtures.rs:314-329` `getDefaultParentDir` falls back to `std::env::temp_dir()` instead of the cwd (DEV row `test_fixtures.009`, upstream-inherited `test-fixtures.h:165-170`); (c) `.gitignore` add `transmission-test-*/`; (d) `git rm --cached tools/depgraph/__pycache__/depgraph.cpython-314.pyc`; (e) delete the 193 `crates/libtransmission/transmission-test-*` dirs (no dev container running).
- Why: cause is a cwd fallback plus Miri halting on `fcntl 0x25` before `Drop for Sandbox` (HK1). Goes first so no later run litters.
- Low · G0; `scripts/miri.sh session_test` and `scripts/ci.sh` leave 0 new dirs; `git ls-files | grep -c pycache` = 0 · HK-01 · y · haiku · S
- Status: done (D-731, D-1405: B01 closed).

### HK-03 Commit the ci-logs evidence state (H4, HK4)
- What: commit the 17 modified tracked `ci-logs/*-p4*/p5*` files and the 22 untracked `ci-logs/*-p6-*` logs as one "evidence snapshot" commit. Never `git checkout` them.
- Why: handovers cite them; leaving them dirty breaks "commit only your own paths".
- Low · every `ci-logs/` path cited in `handover/phase-6.md` resolves · none · y · haiku · S
- Status: done (D-731, D-1405: B01 closed).

### HK-04 devcheck in CI (H10, HK10)
- What: `scripts/ci-inner.sh` new step `[g] devcheck`: `python3 -I tools/devcheck/devcheck.py /w`, fail on non-zero, before "CI PASSED".
- Why: every unit adds DEV rows; integrators ran it by hand (handover §6.13).
- Low · G0 passes with 0 findings (baseline `ci-logs/devcheck-p6-VR.log`) · none · y · haiku · S
- Status: done (D-731, D-1405: B01 closed).

### HK-05 Swarm auto-route for `u7-*` (SWARM-GLOB, A15-B16, H9, HK9)
- What: `scripts/swarm.sh:61` route=1 arm becomes `tracker-smoke*|utp*|udp*|dht*|lpd*|u7-*`; fix the comment at `:25-27`.
- Why: 15 of 30 `u7-*` scenarios need UDP routing (incl. `u7-trk-*`); D-611 workaround becomes default.
- Low · `scripts/swarm.sh u7-lpd-ref-to-rs` and `u7-trk-ref-to-rs` without `SWARM_ROUTE` log `udp-route=1` and pass · none · y · haiku · S
- Status: done (D-722, D-731, D-1405).

### HK-06 Harness gates must fail on failure (A15-B4, B5, B6, B7, B9, B12, B15; HK11)
- What: `scripts/asan.sh:41-42,75-83,102` (return status, `PIPESTATUS`), `scripts/miri.sh:64-65` (exit 1 on this run's UB/test-failed/other rows; add `MIRI_ALLOW=<known rows file>` so known sites M-02/N-01/F-08 are listed, not hidden), `scripts/rpc-diff.sh:171,174`, `scripts/smoke-webui.sh:20-21,74`, `scripts/disk-compat.sh:163-165`, `scripts/count-unsafe.sh:34` (`br"`/`c"` raw strings), `scripts/u10c.sh:15-16`.
- Why: every later gate relies on these exit codes.
- Low · each script exits non-zero on an injected failure and 0 on the current tree; count-unsafe totals unchanged on HEAD (or the difference explained) · none · y · sonnet · M
- Status: done (D-1100, D-1101, D-1405).

### HK-07 Docker and script hardening (A15-B1, B2, B3, B8, B10, B11, B17; HK12)
- What: `docker/daemon/entrypoint.sh:63-64,94-99` (secret via env not argv; array/object type check); one shared COPY-source file list for `docker/daemon/Dockerfile:17-25`, `scripts/docker-ci.sh:44-57`, `scripts/docker-build.sh:54` incl. `upstream` submodule dirtiness; `scripts/u11.sh:11,20` (`PROJ` regex); `scripts/soak-long.sh:38` (refuse without `collected` marker or `FORCE=1`); `scripts/soak.sh:50-60` + `soak-long.sh:51-69` (GNU/Linux-portable stamps); `scripts/dev.sh:15-21` (`--user $(id -u):$(id -g)`, `HOME=/tmp`, writable cargo volume).
- Low · tests from the A15 rows (stub `jq`, `u11.sh up 'u11/../x'` exits 2, `DOCKER_CI_CHECK_ONLY=1` flags an `entrypoint.sh` edit); G0; GDC at batch end · HK-06 · y · sonnet · M
- Status: done (D-1408, D-629: B02 closed).

### HK-08 Soak shutdown harness fix (`docs/phase6/shutdown-timing.md` §4-5)
- What: `scripts/soak-long.sh:146-150` and `scripts/soak.sh` `cmd_stop`: stop `ref1 ref2 rs1 rs2` first and wait, then the tracker and the rest; `tools/soak/driver.py:755-784` `shutdown()` waits for process exit (container state), not RPC-port-closed; report time-to-exit (`FinishedAt - session_close`). Product behaviour unchanged (verdict: harness artefact). The open "15 s not 10 s" question is BUG-54.
- Low · a 10-minute `SOAK_TIMEOUT=600` run through both entry points: compose/info/status diff only where intended; Rust and reference exit within 3 s of each other · HK-07 · y · sonnet · S
- Status: done (D-1401, D-629: B02 closed).

### HK-09 Scratch files, build dirs, refs (H5-H8, HK5-HK8)
- What: delete the 10 uncited `target/` loose files (`b1.txt b2.txt ex1.rs ex2.rs ci-full.log i1b_dev.txt i1b_c12.txt verify_fixed.rs.u19 p6u18-env.sh vr2-before.count`), all `__pycache__/` dirs, finished per-unit build dirs (`target/linux-u9a linux-u9b linux-u10c linux-u10d linux-u10e linux-u11 u10c u11 u11-bin-* difftest-lib-u10e difftest-peer difftest-lib s2-scratch linux2`) and `target/debug`. KEEP: `target/linux`, `target/soak` (cited), `target/soak-long`, `target/wt`, `artifacts/reference-4.1.4.tar.gz` (documented backup), tag `port-1to1-baseline`, all tracked `ci-logs/`. Branches/worktrees: only `main`, `port`, no worktrees, no stashes; nothing to delete (commit 3c5b4ba, U12, is unreferenced and may be gc'd: RW-10 does not reuse it, D-607).
- Low · `grep -rl` of each name in `handover/ docs/ ci-logs/ scripts/ tools/` is empty before deletion; G0 · HK-03 · y · haiku · S
- Status: done (D-723, D-730).

### HK-10 Miri Tree Borrows baseline (handover §6.5, §8)
- What: run `MIRI_TREE=1 scripts/miri.sh` over the 28-module list plus `remove_test`; record per-test SB vs TB results in `docs/audit/miri-tb-baseline.md`; list TB-only sites. Repeat the same run in DC-05.
- Why: TB never ran; bug units cite GM gates and need a baseline.
- Low · the doc exists; G0 · HK-06 (miri exit codes), HK-02 · y · sonnet · M
- Status: done (D-1402, D-1407, D-3532).

### HK-11 upstream-watch for rewritten modules (PLAN.md §4)
- What: `scripts/upstream-watch.py`: when a LEDGER-ed `rs_path` has no `//@ upstream: <path>` section (`:337-339` today only notes it), map the hunks against `git show <ref>:<rs_path>` where `<ref>` = `last-1to1:<sha>` from the LEDGER notes, else `port-1to1-baseline`; print the range as `<ref>@a-b` in .md and .csv. Add a "Rewritten modules" section to `docs/upstream-watch/RUNBOOK.md`. Also split `main` (`:257-484`) into md/csv writers and merge `hunk_range_old/new` (A15 simplification).
- Low · rerun `scripts/upstream-watch.py --to origin/4.1.x` before any rewrite: output byte-identical to `docs/upstream-watch/worklist-4.1.x.md`; a scratch copy of one rs file with markers stripped gives `port-1to1-baseline@a-b` ranges · HK-01 · y · sonnet · S
- Status: done (D-1001).

### HK-12 Audit coverage gap (HK13)
- What: haiku per-file audit (same format as STEP 2) of the uncovered tools: Python `tools/{swarm,soak,rpcdiff,diskcompat,realtorrent,devcheck,depgraph,overloads,gen-mods,pass-compare,u10c,u11}`, `tools/u10d/check.py`, `tools/difftest/*.py`; C/C++ `tools/difftest/cpp/*`, `tools/difftest/timeshim.c`; shell `tools/difftest/*.sh`, `tools/swarm/ut_udp.sh`; then one opus reviewer appends `docs/audit/review/tools-uncovered.md`. Any confirmed bug becomes a new BUG unit (no won't-fix).
- None (read-only) · coverage check script `docs/audit/check-coverage.py` reports 0 missing for these paths · none · y · haiku (auditors) + opus (reviewer, user-requested) · M
- Status: done (D-900).

### HK-13 Soak harness for the user's 72 h run (`docs/phase6/shutdown-timing.md`; scripts only, no port change)
- What: `scripts/soak-long.sh`, `scripts/soak.sh`, `docker/soak/compose.yml`, `tools/soak/driver.py` (after RW-30, which rewrites the script). The user runs the 72 h soak on the final image and does not want it to fill the disk. Already true (do not redo): all state is bind mounts under `target/soak-long/` (gitignored; no named volumes); every driver remove is `torrent-remove` with delete-local-data (remove, failed or aborted leech) except `readd`, which re-adds the same path, so space is reused; anchors are never removed; docker logs already `json-file 50m x 3`; daemon log level is `info` (about 1.3 MiB per daemon in 72 h, needed by the log-table compare, keep). (i) Stop order: HK-08's change (daemons `ref1 ref2 rs1 rs2` stopped and waited for exit, then tracker and rest) is in `soak-long.sh cmd_stop` and `cmd_clean`; verify, do not redo. (ii) Final image: `start` takes the Rust daemon from `rusty-transmission/transmission:latest` (the binary of the image, not `target/linux/release`) and tags it `soak-*`; records image ID, binary SHA-256 and `git rev-parse HEAD` in `start-info.txt`; refuses (`FORCE=1` overrides) when the working tree is dirty or the image was built from another commit. (iii) Disk: new preflight in `start` prints the expected peak and refuses to start when `df` free space on `target/` is below it plus 2 GiB. Peak = 4 holders x seed set (4 x 774 MiB = 3.02 GiB) + `work/` payload sources (0.76 GiB, never deleted) + logs/samples (below 0.3 GiB) = about 4.1 GiB, so it needs about 6.1 GiB free (computed from the built catalog, not hard-coded). Unbounded and fixed: `logs/tracker.log` (2.55 MB/h, 183 MB in 72 h, copied once more to `ci-logs/`) gets copytruncate rotation by the watcher at 20 MiB (same for any `logs/*.log`); compose logging `max-size 10m, max-file 2` (10 containers, at most 200 MB). Fine as is: `samples.csv` (25 KB/h, 1.8 MB), `driver.log` (45 KB/h, 3.3 MB), `counters.json` (5 KB, bounded), `cfg/` (1.1 MB). `clean` also deletes `target/soak-long/data` and `work` (it left about 2.7 GiB behind after the 6.34 h run) after `collect` has run (refuse otherwise, `FORCE=1`), plus compose network, containers, all `soak-*` tags. `collect` writes `docs/phase4/soak-long-results.md` and keeps in `ci-logs/soak-long/` only `samples.csv`, `counters.json`, `start-info.txt`, `container-states.txt`, `disk-usage.txt`, the last 2 MiB of `driver.log` and of each daemon log, and a tracker summary (counts per event, first and last lines) instead of `tracker.log`: about 3 MB in total (was 33 MB at 6.34 h, 194 MB projected for 72 h). `status` prints free disk and `du` of `data/`.
- Low · a 10-minute `SOAK_TIMEOUT=600` run through both entry points on the final image: preflight line printed, `start` refuses with a faked low `df`, stop order as in HK-08, `collect` output under 1 MB, `clean` leaves no `soak*` container, network, tag or `target/soak-long/data`; agents never run the 72 h soak · HK-07, HK-08, RW-30 · n · sonnet · M
- Status: done (D-637: HK-13 closed on `port`).

### HK-14 Miri sysroot build fails: vendored cfg-if 1.0.4 vs nightly wants 1.0.5, so GM cannot run (`scripts/miri.sh timer_test`)
- What: make the miri sysroot build work offline (re-vendor cfg-if 1.0.5 under the CG rule, or a separate miri vendor/sysroot cache), then run GM(timer_test SB+TB) for BUG-16a.
- Where: vendor/, Cargo.lock, scripts/miri.sh.
- Low · GM(timer_test), G0, cargo-deny · CG (vendor/ held by track C) · n · sonnet · S
- Status: done (D-638: Miri runs again, `vendor-miri/`, on `port`; D-2200).

### HK-15 PUID/PGID guard in the daemon image entrypoint (D-5070, IMG option B)
- What: users who set PUID/PGID (linuxserver style) expect remapping; the image runs as `USER 1000:1000` by design and silently ignores them, then fails with permission errors. Entrypoint: when PUID/PGID is set and differs from `id -u` / `id -g`, exit 1 with a message that points to `--user`; equal values are accepted. The non-root design stays (no root start). The opt-in root-start variant is not planned.
- Where: `docker/daemon/entrypoint.sh` (check before the /config test), `scripts/docker-smoke.sh` (new step 5c: `-e PUID=4242 -e PGID=4242` as the default user expects exit 1 and the message; `-e PUID=1000 -e PGID=1000` healthy; `--user 4242:4242 -e PUID=4242 -e PGID=4242` healthy), image docs line.
- Low · image build both platforms (`scripts/docker-build.sh`), docker-smoke both platforms, docker-ci (entrypoint is in the source hash) · none · y · sonnet · S
- Status (A47, D-5302): done in A47 (c45cdd5f); entrypoint guard is DEV docker_entrypoint.001; smoke step 5c.

### HK-16 CycloneDX SBOM in the daemon image, generated offline (D-5070, IMG option A)
- What: the builder stage writes a CycloneDX 1.5 JSON from `cargo metadata --offline --locked` (normal dependencies of `daemon` and `utils`), Cargo.lock checksums and a jq filter; the runtime stage appends the Debian package list from `dpkg-query`. Copied to `/usr/share/doc/transmission/sbom.cdx.json`; label `org.rusty-transmission.sbom-file`. Generated from files already hashed, so the source hash does not change for other files. No network and no vendored SBOM tool; BuildKit `--sbom` needs a registry scanner (online only, an option for the user's release pipeline).
- Where: `docker/daemon/Dockerfile` (builder and runtime stages), new `docker/daemon/sbom.jq`, `docker/daemon/Dockerfile.dockerignore` (allow entry), `scripts/docker-smoke.sh` (file exists; `jq -e '.bomFormat == "CycloneDX"'`; contains `daemon` and `serde`; component count).
- Risks: duplicate crate names (key by package id, not name); missing license fields (omit the entry, do not invent one).
- Low-medium · image build both platforms, docker-smoke both platforms, docker-ci (hash unchanged outside sbom.jq), determinism check (two builds give an identical file) · IMG labels (dd331bc5) · n · sonnet · M
- Status (A47, D-5303): done in A47 (4d070989, fc81fdf1); smoke checks `daemon` and `libc` instead of `serde` (no serde crate); gate: see D-5390.

### HK-17 amd64 emulated test lane (BUG-71, D-5050)
- What: a script option that runs `cargo test --workspace` under linux/amd64 emulation: throwaway `FROM rust:1.100.0-trixie` amd64 image with the apt build deps; check `uname -m` is x86_64 first (recipe: ci-logs/test-A44-CHAR-amd64.log). Run with every checkpoint docker-ci. Why: the amd64 test suite never ran in docker-ci, so the three phase5_regress char tests failed on amd64 from D-1663 until BUG-71. Cold build about 7 min.
- Where: `scripts/docker-ci.sh` (option) or a new `scripts/amd64-tests.sh`; no port code.
- Low · one run green on port · BUG-71 (done) · y · sonnet · S
- Status (A47, D-5301): done in A47 (f16174f9, 648c0c68); amd64 run PASS 1202/0/12 on 9967d738 (`ci-logs/hk17-A47-HK17-run.log`); two spawn tests skipped by default under emulation (NOSKIP=1).

### HK-18 swarm u8 speed checks one bandwidth tick wide (D-692, D-7450)
- What: the u8-speed-down and u8-speed-up compares (`measure` in tools/swarm/scen_u8.py) used a fixed 6 s window at an arbitrary phase, which catches 12 or 13 bandwidth bursts (about 0.98 or 1.06), so the 0.10 compare was one tick wide. `measure` now samples every 20 ms and measures between burst anchors over whole ticks; tolerances 0.10 -> 0.05 (compare) and 0.80..1.12 -> 0.95..1.05 (absolute).
- Where: `tools/swarm/scen_u8.py`, `docs/audit/batches/A68/HK-18-fixer-note.md`.
- Low · 10/10 u8-speed-down and 5/5 u8-speed-up PASS · none · y · sonnet · S
- Status: done in A68 (D-7450; commits 5d496c11 and 277aaa4c, cherry-picked onto A68; A68 commit `git log --grep 'A68 HK-18'`). Evidence: ci-logs/swarm-A68-HK18-runs.log, ci-logs/swarm-A68-HK18b-runs.log.

### HK-19 ASan harness: test-code leaks split out, non-lib group no longer re-runs the lib binary (D-693)
- What: two fixes in the ASan harness. (1) `scripts/asan-leaks.py` `classify()` calls a leak a harness leak only when its first project frame is a fixture path (`shim/gtest.rs`, `/tests/`, `test_fixtures`); a leak allocated by production code but made from a test function (for example `ip_cache.rs:498` under `mod uns14_unrun_leak_tests`, `ip_cache.rs:1013`) is classed rust-project and needs an ASAN_ALLOW row. Add a `harness-test` class: any project frame whose file is test code or whose function sits in a test module (`tests::`, `*_tests::`, `*_test::`) is reported in its own `== harness-test` section, counted and listed, never hidden; `scripts/asan.sh` (`asan_verdict`, line 44 accepted-class list) accepts it like `harness`. (2) `scripts/asan.sh:154` builds the non-lib group with `-p libtransmission --bins --tests`, and `--tests` includes the lib unit-test binary, which the per-module groups already run (`--lib -- <module>::`, line 146). The prebuilt-exe list (lines 165-175) must drop the target whose kind is `lib`, so the non-lib group runs only bins and integration tests. The groups run in parallel through `xargs -P` (line 176); the parallel re-run is removed by (2), not by serialising.
- Where: `scripts/asan-leaks.py:47-52` (classify), `scripts/asan.sh:44` (accepted classes), `scripts/asan.sh:146-176` (group selection and xargs). Evidence of the current behaviour: `ci-logs/asan-A68f-full.log:14` and `:150` (`ip_cache` leak allowed as rust-project), `:151` (non-lib group, `LEAK(harness,rust-project)`).
- Low · full `scripts/asan.sh test` rc 0 with the same pass/fail groups as `ci-logs/asan-A68f-full.log`; leak report shows the harness/harness-test split · none · y · sonnet · S
- Status: done in B74 (D-8001): leaks classed by first project frame file:line, harness-test class added, non-lib group no longer runs the lib exe.

### HK-20 Baseline test audit, tag port-1to1-baseline vs port (D-698)
- What: every test of tag `port-1to1-baseline` (31c323be) compared with `port` (17f79ca0); each changed assertion or expectation tied to a decision or deviation row, or listed as unexplained. Totals: 752 tests at BASE (U 458, C 234, A 58, R 2, X 2); findings 5 (c 1, d 2, X 2).
- Where: `docs/audit/batches/T71/test-audit.md` (scope, counts, findings, removed tests, observations).
- Status: audit done in T71 (D-7705); restores and fixes are code units (HK-20a..e below).
- HK-20a shim/global.rs tests (2 X: `lazy_once_and_mutable`, `non_sync_payload_in_static`): the subject `UnsafeGlobal` was removed (bc9a760f); the successors are std types, so no restore. Proposed action: deviation rows (draft DEV-T71-g8a in test-audit.md), no code. Holder: free (record rows only). Status: done (D-7802, B72).
- HK-20b tests/file_test.rs `FileTest.fileTruncate` closed-descriptor scenario (d, D-7700): restore the closed-descriptor case without the fd-reuse race (DISKIO-B17), or a deviation row naming the dropped scenario. Holder: free (no holder line in handover/schedule-3.md). Status (B72, D-7803): done; closed-descriptor case restored with descriptor i32::MAX (no open descriptor can have that number, so no fd-reuse race); the read-only-fd check is kept.
- HK-20c tests/peer_mgr_wishlist_test.rs `run_n` repeats 3 under `cfg(miri)` instead of 1000 (d, D-6530): keep with a deviation row naming it, or restore 1000 under Miri if time allows. Holder: free. Status (B86, D-9600): done, record only; DEVIATIONS row peer_mgr_wishlist_test.722.
- HK-20d tests/bitfield_test.rs `Bitfield.bitwiseAnd` stricter `EXPECT_NEAR` on b (c, D-7703, no row): a record row for the stricter assert, or revert to the baseline line. Holder: A63 (tests/bitfield_test.rs in its file list). STATUS: done on B72f (D-7804): kept as a stricter-only assert, decision row written, no test change; A63 left it untouched.
- HK-20e (observation D-7704) tests/peer_mgr_wishlist_test.rs: RW-14 (75849437) removed the upstream `//|` C++ comment lines from the baseline file. The OWNER decides whether PORT-02 or a new HK item restores them. Holder: free; OWNER ruling first. STATUS: done on B72-E (D-7801): 2625 `//|` lines restored, comments only.

### HK-21 swarm `u8-queue` start-order flake (D-19000, D-7990)
- What: the swarm `u8-queue` speed check needs a settle wait before it measures; the C++ reference flips too, and commit 26b3f20 fails it under today's load. A73 gate: GS 50/51, u8-queue failed once and passed 3/3 on re-run at load 11.7.
- Where: evidence `ci-logs/swarm-A73-u8-queue-rerun.log`, `docs/audit/batches/A73/gate2.md`.
- Status: done in B74 (D-8007); evidence docs/audit/batches/B74/hk21-lowload.md.

### HK-22 ASan timeouts under load in peer_msgs_test, timer, handshake, quark and difftest (D-19000)
- What: wait-for deadlines are scaled by env `TR_TEST_DEADLINE_SCALE` (1..20, default 1; asan.sh exports 5) in `test_deadline()`; quark group timeout is min(3x ASAN_TEST_TIMEOUT, 1500). Open: the timer_test V66 failure at 0.91 s is a timing assertion, not a deadline (unchanged, D-697); the pkg:difftest rc 101 cause is unknown and not reproduced.
- Where: `tests/test_fixtures.rs` (`test_deadline()`), `scripts/asan.sh`.
- Status: done in B74 (D-8002); commits a75b1fc5 ed99db22; open part as above.

### HK-22b open parts of HK-22 ASan timeouts (D-19006)
- What: two open parts of HK-22 split off by D-19006. (1) tests/timer_test.rs timing assertion that failed in V66 under ASan at 0.91 s (a timing assertion, not a deadline; D-697; the file is held by C61, so do this after C61 lands). (2) the unexplained `pkg:difftest` rc 101 under the ASan run: find the cause (see the HK-22 diagnosis, target/sched/b74/HK-22-diagnosis.md).
- Where: `tests/timer_test.rs`; the `pkg:difftest` ASan step in `scripts/asan.sh`.
- Status: done (C84, D-9002, D-9003); V66 occurrence not proven, mechanism shown.

### HK-23 GPe harness saves the input when the C++ reference crashes (D-19001)
- What: `scripts/difftest-peer.sh` saves each C++ crash input (target/difftest-peer-crashes/, copied to ci-logs/) and `--replay <files...>` re-runs saved inputs through both drivers; a Rust teardown or between-record crash fails the gate, a C++ one is flagged. Lows open: retry-early can overwrite a culprit batch save; a Rust mid-record crash exits 0. Rule (D-8006): the fake drivers send no signals on the macOS host.
- Where: `scripts/difftest-peer.sh`, `tools/difftest/run_driver.py`.
- Status: done in B74 (D-8003); commits 159a92fa fcf185df 0069db64.

### HK-24 bug15a polling test assumes the getter runs before the toggler ends (D-7890)
- What: test-only: the getter signals its first poll (e.g. via a channel or Barrier) before the toggler starts, so `polls > 0` holds under any load; no assertion removed.
- Where: `crates/libtransmission/src/tests/bug15a_regress.rs:95-124`.
- Status: done in B74 (D-8004); commit 5dfbe2b1. Low open: `ready_rx.recv()` has no timeout.
- Holder: B74.

### HK-25 G0 name check loses a test when stderr interleaves with its result line (D-19014)
- What: the G0 "no base test missing" check loses `rw06_golden_custom_converter_registry` when its stderr text ("ERROR: No serializer registered ...", serializer.rs:35, deviation serializer.002) interleaves with its result line; make the check or the test's output robust.
- Where: `scripts/test-names.py` (new), `tools/test-names/`.
- Evidence: `docs/audit/batches/B81/HK-25-note.md`, `ci-logs/B81-HK25-*.log`.
- Status: done in B81 (D-8703); commits 4949cd33 eb204ede d5e7ddc1 eeb7841d.

### HK-26 swarm stack start: ref2 addroute.py DNS race (D-19016)
- What: on the first B79 GS run, u7-dht-rs-to-rs failed because ref2's `addroute.py` resolved a peer name before the stack's DNS had it (`socket.gaierror: Temporary failure in name resolution`, then "no result line"); it passed on re-run. Fix the harness: wait/retry for name resolution at stack start, not a retry of the scenario.
- Where: `tools/swarm/addroute.py` (runs in the ref2 container as `/swarm/addroute.py`); `tools/swarm` stack start.
- Evidence: `ci-logs/swarm-p4-u7-dht-rs-to-rs-B79-run1.log` (failing run); re-run `ci-logs/swarm-p4-u7-dht-rs-to-rs-B79.log`; `docs/audit/batches/B79/GATE.md`.
- Status: done in B81 (D-8710); commit 0312c595.

### HK-27 ut_udp.sh launch phase (D-19017)
- What: `tools/swarm/ut_udp.sh` results depend on the daemon's start phase within the 10-s wall-clock cycle (the first scrape is aligned to the next whole 10 s, upstream announcer.cc:547-555), so rs-vs-base and rs-vs-ref comparisons differ between runs. Fix: launch aligned to a fixed phase of the 10-s cycle (both kinds), so the comparison is repeatable.
- Where: `tools/swarm/ut_udp.sh`, `tools/swarm/ut_udp.py`; evidence `docs/audit/batches/B79/ut-udp-noise-floor.md`.
- Status: done in B81 (D-8708, D-8710); commits d7d79ee2 b919133f.

### HK-28 rw13a post-step 500 ms sleep races the bandwidth pulse (D-19019, D-8307)
- What: `SessionTest_rw13a_send_ut_metadata_data_and_reject_bytes` failed about 1 in 450 under load: the 33-byte reject leaves only on the next bandwidth pulse (500 ms period; below the 128-byte flush threshold), and the helper's fixed 500 ms sleep after the post step is exactly one period, so the drop could come first. Test timing, same on port and on the bridge.
- Where: `crates/libtransmission/src/tests/peer_msgs_test.rs` helper `bug04_feed_with` (used by the rw13a and rw13b post-step tests). Analysis `target/sched/c77-rw13a-analysis.md`; experiment `C61:ci-logs/C77-rw13a-experiment.log`.
- Fix: the sleep becomes `waitFor` on "new bytes on our socket end after the post step" with a 2000 ms deadline scaled by TR_TEST_DEADLINE_SCALE (HK-22); not asserted. Assertions byte-identical; list `docs/audit/batches/C77/hk28-test-changes.md`.
- Evidence: before (old helper, post sleep 450 ms): `ci-logs/C77-hk28-before.log`, 4 failures in 40 runs, all the named test; after (100 serial runs under load, `runs=100 failed=0`; scale 2 one run passes): `ci-logs/C77-hk28-100.log`.
- Review fix: the `before` drain now runs on the session thread right before the post step (no pulse window); evidence `ci-logs/C77-hk28-100-r2.log`.
- Status: done in C77.

### HK-29 container builds sharing one target directory (D-19043)
- What: two container builds in one target directory at the same time can die on a missing object file (`rcgu.o`) or an ASan compile transient; inferred cause: cargo's own lock is not reliable over the bind mount (D-19043 part 3). Until it lands, RULEBOOK-OPS.md "Builds" applies.
- Where: `scripts/ci.sh`, `scripts/asan.sh`, the difftest runners. Smallest fix: they wait in the foreground on a lock directory inside the target directory.
- Reproduce first: two container builds in one target directory at once, in a scratch worktree. Acceptance: the reproduction fails before the fix and passes after; a single run is unchanged in time and output. If not reproducible: no script change, close as "not shown" with the evidence.
- Occurrences: A88 G0 missing `rcgu.o` of the utils build script (passed on retry); C87 ASan compile transient.
- Status: closed "not shown" (B86, D-9650): 3 tries of two concurrent container builds in one target directory (2x cargo build --workspace --all-targets; build + test --no-run; 2x the asan.sh build) all rc 0; 2 more tries ordered by the OWNER (host cargo check and a container build on one target directory; a delete of debug/deps during a container build) also rc 0 (D-9651); A88's failure log shows no second process; C87's transient was "could not compile utils (test uns19_rest)" at load ~17; cargo printed "Blocking waiting for file lock on build directory", so its flock works over the bind mount; no script change; RULEBOOK-OPS "Builds" kept. A missing-rcgu.o transient was already known before concurrent gate runs (handover/coord-brief-audit-batch.md:27, "retry once on a transient missing rcgu.o link failure"). Evidence docs/audit/batches/B86/HK-29-note.md, ci-logs/B86-HK29-repro.log.

### HK-30 unsafe count script does not scan shim/ (OWNER brief to COORD 90, 2026-11-21; source handover/coord-89.md:17)
- What: find whether skipping `crates/*/src/shim/` in the unsafe count is deliberate (a D-line) or a gap. If a gap, the script prints one extra line for shim/ (production and tests) and the old total stays comparable; both figures on the base.
- Where: `scripts/count-unsafe.sh`; source `handover/coord-89.md`.
- Status: closed, deliberate (B86, D-9660): the exclusion is the rule of RULEBOOK.md:335 ("outside shim/ and *-sys"; script header line 16; D-610 kept shim as a separate figure, D-3300 restates it); no script change. Figures on 18dc8d67: count 1804 (production 1235, tests 569 by /tests/ path); shim/ 98 unsafe in 23 files (production 81, *_libtests.rs 17), 61 SAFETY lines, 40 sites without a SAFETY line above. PLAN.md:100 says "incl. shim" while the script does not (wording only). Evidence docs/audit/batches/B86/HK-30-note.md.

### UNS-00 Supply-chain gate for new crates (deps.md P2, PD-2)
- What: `cargo vendor` with `.cargo/config.toml` source replacement (offline Docker `cargo build --locked`, `docker/daemon/Dockerfile:34`); add `cargo deny check advisories` (with a vendored advisory DB snapshot) as `scripts/ci-inner.sh` step `[h]`; `docs/audit/crates.md` table: crate, version, purpose, advisories, own unsafe (cargo-geiger), date checked. Rows are added by each adopting unit.
- Low · G0 offline; GDC · HK-01 · y · sonnet · S
- Status: done (D-1002, D-1104, D-1405).

### HK-32 handshake_test arms a live io from the test thread (OWNER ruling 2026-11-21, COORD 94)
- What: the test thread arms and enables a live `tr_peerIo` (`startHandshake` on the test thread calls `set_callbacks` and arms READ/WRITE through `tr_handshake::new`) while the bandwidth pulse calls `set_enabled` on the same io on the loop thread. Test-only data race; upstream has the same race (handshake-test.cc). Source: UB-peer_io-002, residual part.
- Where: `crates/libtransmission/src/tests/handshake_test.rs` `startHandshake` (:436-450, `tr_handshake::new` at :446); the test-thread socket closes `tr_net_close_socket(sock)` at :533, :583, :638, :730, :810, :965; ios made on the test thread by `createIncomingIo` (:321) and `createOutgoingIo` (:355), and the `rw12_*` helpers (:986-1011). Analysis `docs/audit/batches/B94/RW-31c-design.md` sec. 3.3.2 and sec. 7 Q4.
- Why not fixed in RW-31c: D-697 (existing test lines are not changed in a migration); upstream has the same race; the pulse re-arms every 500 ms, so the window recurs. Recorded as residual in the UB-peer_io-002 row.
- Proposed fix: arm the io from the loop thread (move the `set_callbacks` / arm of `startHandshake` into `run_in_session_thread`); the test lines change, so the change is its own unit with its reason per changed line (test-wide unit, not RW-31c).
- Link: UB-peer_io-002.
- Scheduled: with the test-wide units, not in cell B94.
- Status: done on B95-H32, lands with B95 (D-10230; record docs/audit/batches/B95/HK-32.md).

### HK-32b test-thread arming of live ios in rs03_peer_wire_golden.rs and rw31c_peer_io.rs (OWNER ruling 2026-11-21, COORD 96)
- What: residual of HK-32. Test-thread arming of live `tr_peerIo` (`set_callbacks`, `clear_callbacks`, `set_enabled`, bridge hook install) in `rw31c_peer_io.rs` raced the loop's own dispatch and the bandwidth pulse. Test-only data race. Source: UB-peer_io-002.
- Where: `crates/libtransmission/src/tests/rw31c_peer_io.rs` two sites moved to the loop thread (`rw31c_peer_io_cross_thread_drop_read_armed_peer_closes` loop body; helper `armed_io_with_callbacks`), with a local `rw32_on_loop` / `RW32Send` copy. `crates/libtransmission/src/tests/rs03_peer_wire_golden.rs` unchanged: its sites (`feed_io_with` ~:291, `rs03_peer_io_set_enabled_toggles_pending_events` ~:414-420) already arm the io on the loop thread. Analysis and changed lines: docs/audit/batches/B95/HK-32b.md.
- Fix: arm the io on the loop thread via `rw32_on_loop` (same panic handling as HK-32: panic resumed on the test thread); io creation and drop stay on the test thread. Unsafe in tests +3, each with a SAFETY note.
- Link: HK-32, UB-peer_io-002.
- Status: done on B95-H32b, lands with B95 (D-10231; record docs/audit/batches/B95/HK-32b.md).

### HK-31 C87 daemon-loop failure "RPC server did not answer within 30 s" (OWNER D-19047)
- What: pre-fix C87 daemon-loop failure "RPC server did not answer within 30 s" (`ci-logs/hang-C87g-daemon-fail-parallel-29.log` on branch C87g). Suspected cause: the test helper `free_port()` releases the port before the daemon binds it; another process takes it; the RPC bind retries at +5/+15/+30 s (`rpc_server.rs` ~1984-1988, 2244-2252, debug log only).
- Where: `free_port()` test helper; `crates/libtransmission/src/rpc_server.rs`.
- Task: prove the cause from the daemon's bind-retry log lines, then fix the test helper. Owner: track C, after or beside BUG-89.
- Status: closed; single-port release-before-bind gap (also cross-test) remains a rare flake risk, reopen if it recurs, now with daemon stderr in the failure output (D-10224). Earlier: cause not shown (B95, D-10220): 0 failures in 534 binary runs with debug log; mechanism shown only by a held-port experiment; no code change; see docs/audit/batches/B95/HK-31.md. Reopen if the failure recurs. Follow-up (D-10221..D-10223): rw25_daemon.rs same-port fix; bug89_daemon.rs (B95-89) needs the same; -p X -P X identical to reference.

### HK-33 rw24_remote_golden port normalisation hit data digits (OWNER ruling 2026-11-21, COORD 96)
- What: the stub server's ephemeral port was normalised with a plain replace of its digits on the stdout and stderr of `rw24_remote_golden.rs`, so any data holding the same digits was rewritten too. Flaky by port value. Test-only.
- Where: `crates/utils/tests/rw24_remote_golden.rs` `check_with` (stdout and stderr normalisation, :143-144).
- Fix: `norm_port` replaces only `127.0.0.1:<port>` with `127.0.0.1:PORT`; new test `norm_port_only_in_port_context`; goldens unchanged. Analysis and changed lines: docs/audit/batches/B95/HK-33.md.
- Found: B95 gate full ASan run on 46e2b1f6, pkg:utils `golden_list_json`, log ci-logs/asan-fail-pkg_utils-20261121T192139Z.txt (port 3456 inside hashString "abcdef0123456789" became "abcdef012PORT89").
- Status: done on B95g, lands with B95 (D-10250; record docs/audit/batches/B95/HK-33.md).

### HK-34 test-names.py loses names when cargo's stderr headers overtake stdout (OWNER brief to COORD 99, 2026-11-21)
- What: `scripts/test-names.py` reported names MISSING that ran `ok`: C87s final run (`ci-logs/ci-C87s.log` vs ci-B92.log: 2 = `tr-libutp-sys/link init_set_callback_userdata_destroy`, `tr-wildmat-sys/link matches`) and A95 G0 (`ci-logs/ci-A95g.log` vs ci-B95g2.log: 1 = `tr-crcany-sys/link crc32c_check_value`; docs/audit/batches/A95/GATE.md).
- Cause: in a merged docker log the stderr `Running ...` headers and the stdout blocks keep their own order but not their order against each other. A header of the next binary can stand before the current block's first test line (A95: `Running link.rs`, `Running tr-dht-sys` both before `running 1 test`; C87: `running 1 test`, then the two headers, then the test line). The parser took the last header seen, so the test got the next binary's label; the name was then under another key and the base key was missing. The old pending-header rule only applied while a test waited for its status.
- Where: `scripts/test-names.py` `parse` (header handling).
- Fix: header k belongs to the k-th `test result:` block. The first header after a result line is bound (`has_hdr`); every further header before the next result line queues in `pending` (now a list) and is applied after that result line. Nothing else changed; the fixtures in tools/test-names/*.log give byte-identical output before and after.
- Test: `scripts/tests/test-names-selftest.sh` (the two real logs and their bases read in place from ci-logs/, the fixtures, `--self-test`). Old script: rc 1 (C87s missing 2, A95g missing 1); new: rc 0, missing 0 on both, names parsed per log unchanged (1876, 2147, 1885, 2166), the three formerly missing names `ok` in their own binary.
- Status: done (B99).

### HK-38 K4 share-one-heap test assumed same delay => same EVLOOP_ONCE batch (OWNER finding, COORD 104)
- What: `tests::rw31f_golden::ev_loop_unit::bridge::ev_loop_ev_timer_and_event_timer_share_one_heap` failed once in a loaded container (panic at rw31f_ev_loop_unit.rs:1288 "EvTimer armed first: true") and passed on re-run. Test-only.
- Cause: each arm reads its own `Instant::now()` (timer_ev.rs:212 -> ev_loop.rs:1075; evcompat ev_loop.rs:963); `fire` takes only entries due by post-poll now + 1 ms (ev_loop.rs:840-853); a >~1 ms preemption between the two arms puts the second timer in a later pass and EVLOOP_ONCE exits after one. Only (deadline, seq) order is promised. About 90% by analysis, confirmed by the deterministic reproduction (5 ms sleep between the arms: left ["EvTimer"]).
- Where: `crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs` (this test only).
- Fix: sleep delay + 10 ms after both arms, before `run(base, EVLOOP_ONCE)`; both branches and the order assertion kept. K4heap mutation still kills it. Repeat: 200 alone + 100 module runs, 0 failures of this test. Record docs/audit/batches/C100/HK-38-note.md.
- Status: done in C100 (C104-H38), test-only; landed, D-11800.

### HK-39 `gen_mods.py --check` reports lib.rs and tests/mod.rs out of date (OWNER D-19063; cell A106)
- What: `python3 tools/gen-mods/gen_mods.py --check` exits 1 with "out of date: crates/libtransmission/src/lib.rs" and "out of date: crates/libtransmission/src/tests/mod.rs". Seen in every A106 integration run: `I6-gen-mods.log` (103 modules, 190 test modules, rc 1), `I7-gen-mods.log` and `RB1-gen-mods.log` (103 modules, 192 test modules, rc 1). Nothing in `scripts/ci.sh` runs the check, so the generated files can drift unnoticed. The cause of this drift was not traced (the cell appended `pub mod` lines to tests/mod.rs by hand and RS-01 pass 2 edited the lib.rs attribute lines and gen_mods.py ATTRS; either may account for it; regeneration alone did not cover the list, 8 nested `#[path]` test modules needed a skip set, see Status).
- Fix (OWNER D-19063): regenerate lib.rs and tests/mod.rs in A106 after its rebase onto the test cell (tests/mod.rs is a Track B file until then); add `gen_mods.py --check` to the pre-check step of `scripts/ci.sh`; add a self-test under `scripts/tests/` (a fixture that is current passes, one with a stale line fails).
- Correction (A106, E3): regeneration alone did not cover the list: 8 nested `#[path]` test modules needed a skip set in gen_mods.py.
- Status (A106): done in E2/E3 (`NESTED_TESTS` skip set; `PRIVATE_MODULES` keeps rpc_conn and rpc_http private per OWNER ruling, E3 9674f8029; `scripts/ci-inner.sh` step [0] runs the check; self-test `scripts/tests/gen-mods-selftest.py`, 6 PASS, `E3-gen-mods-selftest.log`; `gen_mods.py --check` rc 0, `E3-gen-mods-check.log`: 103 modules, 184 test modules). DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002). Earlier drift recorded in `I6-gen-mods.log`, `I7-gen-mods.log`, `RB1-gen-mods.log`.

### HK-42 socket-wake fire-gate tests assumed the 25 ms write lands before the 50 ms deadline (OWNER ruling, COORD 104)
- What: `tests::rw31f_golden::ev_loop_unit::ev_loop_socket_wake_does_not_fire_timer_early` (panic rw31f_ev_loop_unit.rs:904:44 "the socket callback ran", 1/300 in the HK-38 natural run) and golden `tests::rw31f_golden::loop_cases::l12_socket_wake_does_not_fire_a_timer_early` (panic rw31f_loop_cases.rs:617:45 "the socket was not served", 3/300 in the C104-R2 group repeat) failed under load and passed on re-run. Test-only.
- Cause: the writer thread (sleep 25 ms, then write) can run after the 50 ms deadline under load; the poll returns by timeout, the fire gate (ev_loop.rs:644) lets `fire` (ev_loop.rs:659-661) run the timer, whose loopexit ends the dispatch before the socket is readable. A socket readable when the poll returns is served first (ev_loop.rs:657 before 660). Design (F6, after the G10 `fire` time bullet): "a socket or work wake before a deadline never runs the timer early". Confirmed by the deterministic reproduction (writer waits until the timer fired: both panics; a second EVLOOP_ONCE dispatch serves the socket).
- Where: `crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs`, `crates/libtransmission/src/tests/rw31f_loop_cases.rs` (these two tests; one dated header line at the golden file's "never changes" marking).
- Fix: up to 5 attempts, each on a fresh base; the writer records `written_at`; the fire-gate assertion (>= 49 ms after arming) in every attempt, unconditional; the socket-first order asserted in the first attempt whose socket was read before armed + 49 ms, which ends the test; no such attempt panics "HK-42: inconclusive: ...". N-L12 mutation still kills both. Repeat: 300 runs each (200 alone + 100 module), 0 failures, 0 inconclusive, host load 40.46 -> 22.65. Record docs/audit/batches/C100/HK-42-note.md.
- Status: done in C100 (C104-H42), test-only; landed, D-11800.

### HK-41 rw31f timing tests under load: coalesce unit test, calibrated k (OWNER ruling, COORD 104)
- What: (A) `tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations` (panic rw31f_ev_loop_unit.rs:359 "wakes coalesce: 100 for 100 activations", 2/100 HK-38 module repeat, 1/300 HK-38 natural run); (B) migrated test_loopexit / test_loopexit_multiple late under load at k=1 (322, 356, 264 ms; C104-R2 group repeat). Test-only.
- Cause: (A) `wake_needed` (ev_loop.rs:114-123) wakes only when `polling && !wake_pending`; the post-poll section (ev_loop.rs:637-641) clears both; under load the loop finishes a pass between producer activations, so 100 wakes is correct. Promise: at most one wake per poll return (design sec. 2.3, ev_loop.rs:113; libevent event.c:2546-2548, 3594, 3613). Confirmed by a deterministic reproduction. (B) libevent runs each regress test in its own forked process, serially (TT_ISOLATED/TT_FORK, regress.c:3548-3549, regress.h:101, tinytest.c:335-336); here threads of one binary, 4 binaries in the repeat.
- Where: `crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs` (this test), `crates/libtransmission/src/tests/rw31f_loop_cases.rs` (harness `k()` only, one dated header line).
- Fix part a (3602a1ae): (A) up to 5 rounds, each asserting every activation ran and 1..=100 wakes; passes on the first round with < 100; none: panic "HK-41: wakes never coalesced". (B) `k()` calibrated once per binary: k = max(env, clamp(1 + ceil(o / 50 ms), 1, 4)), o = worst overshoot of 20 x 10 ms sleeps, logged on stderr; C lower bounds unchanged. Mutations: "wake ignoring wake_pending" NOT reliably killed (5 of 6 runs survive; needs a poll-return count hook); "wake on every activation" killed. At k=4, 16 of 17 k-bound mutations still killed; N-T8 survives at k=4 and at the calibrated k=2 (T8 bound 1000 + 150 x k). Repeat: 300 runs (200 alone + 100 module), 0 failures. Record docs/audit/batches/C100/HK-41-note.md.
- Fix part b (C108-H41b, test-only, OWNER rulings): k = max(env, clamp(1 + floor(o / 50 ms), 1, 4)) (k=1 unless overshoot >= 50 ms); T8 bounds fixed, not x k: median of 19 intervals <= 60 ms and 40th fire <= 2200 ms (median alone killed N-T8 in only 5 of 8 to 6 of 10 runs); T9 each round 1 s x k and median <= 50 ms x k; T6 upper bound from after `start_single_shot`; T7 1 s x k; L6 and T7 wait on the `polling` hook instead of 100 ms sleeps (T6, T11 keep their sleep: the hook lets N-T6 pass T6). All 17 k=4 mutations killed. Coalesce: the rule test does NOT kill the ruled mutant (0 of 6; it tests `wake_needed`, not its callers), the cross-thread test kills it in 2 of 6 and "wake on every activation" in 6 of 6; item stopped, needs a product hook (OWNER). Repeat: 340 runs, the 5 changed tests 340 of 340 ok. Finding: `tr_dht::rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns` failed 1 of 40 full rw31f runs (tr_dht.rs:1513), no home yet. Record docs/audit/batches/C100/HK-41-note.md "Part b".
- Fix part c (C108-H41c, 7a0f24d7, OWNER rulings): `#[cfg(test)]` blocking-poll return counter in ev_loop.rs (non-test build token-identical to 15212a09, hk41c-cfgtest-strip.py); new test `ev_loop_wakes_at_most_one_per_poll_return` asserts wakes <= blocking-poll returns + 1 (holds at every moment by invariant W): kills the ruled mutant ("wake whenever polling") 20 of 20; "wake on every activation" -> cross-thread test 20 of 20. T8: busy callback 40 ms, median of 39 intervals <= 60 ms the discriminator (unmutated 40-49 ms, N-T8 80-92 ms; 40 of 40 killed at k = 1, 2, 4 and calibrated, unmutated 160 of 160 pass), 40th fire only a cap 4 s x k. T6/T11 keep their sleep. 18 mutations at k=4 all killed. Repeat new test + T8: 300 of 300. Record docs/audit/batches/C100/HK-41-note.md "Part c".
- Status: parts a and b done in C100 (C104-H41a, C108-H41b), test-only. Open for the OWNER: coalesce mutation 1 not reliably killed (needs a hook or a producer-level test); the tr_dht flake (closed: D-11800, BUG-114). Landed, D-11800.

### HK-43 S4b session tests wrote the global log level / queue flag without global_state_lock (OWNER ruling, COORD 104)
- What: `tr_dht::rw31f_s4d_dht_tests::rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns` failed 43/300 in a parallel group repeat, queue `[]` at tr_dht.rs:1513. Test-only.
- Cause: the dht test holds `global_state_lock` (shim/gtest.rs:65, BUG-69) and sets WARN + queue on; `tr_udp::rw31f_s4b_session_udp_watch_drains_the_socket` (tr_udp.rs:280) and `tr_lpd::rw31f_s4b_lpd_watch_reads_a_bt_search_datagram` (tr_lpd.rs:1579) ran `tr_sessionInit(message_level ERROR)` without the lock; init writes `tr_logSetQueueEnabled(false)` (session.rs:4904) and `tr_logSetLevel(ERROR)` (session.rs:5121), dropping the WARN. Confirmed by the deterministic reproduction (init on a joined thread between setup and lookup: queue `[]`, level ERROR; control: warning present). Production: level and queue are process-global by upstream design (log.cc:55-57, 120, 173-180; session.cc:769, 808), one session per process.
- Where: `crates/libtransmission/src/tr_udp.rs`, `crates/libtransmission/src/tr_lpd.rs` (these two tests only; the dht test byte-identical).
- Fix: both hold `crate::shim::gtest::global_state_lock()` for the whole body (BUG-78 pattern) and restore the saved log level at the end (no queue-flag reader exists; init leaves it false, its unlocked state). S4b M1 / M3 mutations still kill the lpd / udp test. Repeat: filter `rw31f_s4`, 4 processes x 75 = 300 runs, 0 failures (dht, udp, lpd: ok 300 each), host load 14.80 -> 17.76. Mechanical list `python3 docs/audit/batches/C100/hk43-writers.py .`: test-side level/queue writers 84 -> 86, unlocked 2 -> 0. Record docs/audit/batches/C100/HK-43-note.md.
- Status: done in C100 (C104-H43), test-only; landed, D-11800.

### HK-44 AnnouncerUdp dual-stack tests assume both connects precede the first announce (OWNER ruling, COORD 108; record only)
- What: under Miri (Stacked Borrows, ci-logs/C108-M2-step1/) `AnnouncerUdpTest_canAnnounceDualStack` and `AnnouncerUdpTest_announceDualStackOnlyIPv6Successful` fail. How an occurrence looks in a log: announcer_udp_test.rs:389 `Expected: (Self::ProtocolId) == (buf.to_uint64()), actual: 4497486125440 vs <random id>` (4497486125440 = 0x41727101980), then :390 `ConnectAction 0 vs 1` (the received message is an announce, action 1, not a connect), then :753/:754/:662 (the OnlyIPv6 run first panics at announcer_udp_test.rs:508:39 unwrap on None, nothing sent). No native failure of these two tests is on record; "Miri timing only" is an inference from the mechanism below, not a measured fact.
- Mechanism: each family has its own lookup thread (announcer_udp.rs:917, `shim::async_launch`); upkeep checks per family whether it is ready (announcer_udp.rs:866/869, the port of upstream `dns->wait_for(0ms) == ready`, announcer-udp.cc:439); a ready family connects (announcer_udp.rs:941-968, sendto of the connect request); the announce is sent after that family's connect response (response handling 849 -> upkeep 983 `maybe_send_requests` -> sendto 1249). Upkeep runs every 200 ms (upstream announcer-udp-test.cc:379 `start_repeating(200ms)`). If one family's thread is not finished at the first upkeep, that family connects at a later upkeep, after the other family has already received its connect response and sent its announce.
- Test assumption: the test reads two messages and takes both as connect requests, grants both, and only then reads the two announces. Upstream `upstream/tests/libtransmission/announcer-udp-test.cc` canAnnounceDualStack :914-921 and announceDualStackOnlyIPv6Successful :1125-1131 (same text):
  ```
  for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
  {
      // Announcer will request a connection. Verify and grant the request
      auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
      auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
      connection_ids[ipp] = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
  }
  ```
  Rust 1:1 port in `crates/libtransmission/src/tests/announcer_udp_test.rs`: canAnnounceDualStack connect loop 1785-1797 (read at 1788), announce loop 1800-1807; announceDualStackOnlyIPv6Successful setup 2160-2187, connect loop 2189-2201 (read at 2192), announce loop 2204-2211 (read at 2211). With one connect late, the second message read in the connect loop is an announce (action 1). Upstream `announcer-udp.cc:439` has the same `dns->wait_for(0ms) == std::future_status::ready` test, so upstream has the same dependence on lookup-thread timing (nothing was measured about native lookup times).
- Where: the two tests only. The 1:1 ported test bodies stay unchanged.
- Fix: none to the logic. Under Miri only both tests are skipped (`#[cfg_attr(miri, ignore = ...)]`, DEVIATIONS announcer_udp_test.005, .006); native code token-identical (scripts/c108-m2-native-identity.py).
- Status: closed (cell C100), record only; landed, D-11800.
- Status: closed (cell C100), record only.
- C115 (COORD 120 worker 120-M6, 2026-11-25): AnnouncerUdpTest_announceDualStackOnlyIPv4Successful failed alone on its first SB seed-1001 run on C120-H55 (5a22d04a0): announcer_udp_test.rs:396 ProtocolId mismatch, then :397 "ConnectAction 0 vs 1"; OWNER ruling: HK-44, base row (fails on `port` too). Logs ci-logs/C120-miri-alone-dualv4-1.{log,log.rc,rows.diff}.

### HK-35 rw31d free_port race and a48 silent skip without IPv6 (OWNER ruling, cell B103)
- What: (1) the rw31d test helper `free_port()` releases the port before the server binds it, so another process or test can take it (same class as HK-31); (2) the a48 test skips silently on a host without IPv6, so a missing IPv6 path looks like a pass.
- Where: the rw31d `free_port` helper (`crates/libtransmission/src/tests/`); the a48 test and its IPv6 skip.
- Fix, two parts. Part 1: the helper keeps the probe socket held until the server has bound (held-probe), no release-before-bind window. Part 2: run the IPv6 case against the old and the new server on an IPv6-capable host (container) and show the skip is reported (not silent) and the case passes on both.
- Test: part 1 the rw31d tests repeated in parallel without a bind failure; part 2 old-vs-new IPv6 run logs under docs/audit/batches/B103/.
- Link: HK-31.
- Status: done in B103 (parts 1 and 2, docs/audit/batches/B103/HK-35-note.md; D-10903).  B113 gate 00537e42c, D-11900. Slowness found on the IPv6 container is recorded as HK-40.

### HK-36 docker-ci.sh does not hand IMAGE_REPO to docker-build.sh; product image retagged (OWNER, COORD 103)
- What: `scripts/docker-ci.sh` passed no image name to `scripts/docker-build.sh`, which builds `${IMAGE:-rusty-transmission/transmission}`. A gate run with only `IMAGE_REPO=swb-gdc` built and retagged the product image `:arm64` and `:latest` (`git show bb8efb0b:ci-logs/gdc-B101g-try1.stdout`; `git show 32648f94:docs/audit/batches/B101/GATE2.md` F1).
- Where: `scripts/docker-ci.sh`, `scripts/docker-build.sh`, docs in `docs/docker.md` (handover files untouched).
- Fix (OWNER ruling): default command lines unchanged (product tags as before, no new variable). One image name (TAG_PREFIX + `IMAGE_REPO` or `IMAGE`, default product) goes to build, stale check, smoke and `:latest`; `IMAGE_REPO` and `IMAGE` both set and different is refused, `ALLOW_PRODUCT_TAG=1` overrides only that case; `DRY_RUN=1` shows resolved names. Evidence: docs/audit/batches/B103/HK-36-note.md.
- Status: done in B103 (D-10904; dry-run checked, docs/audit/batches/B103/HK-36-note.md, HK-36-dry.txt).  B113 gate 00537e42c, D-11900.

### HK-37 gtest shim `begin()` leaks three allocations per test; miri.sh marks clean before the leak check (OWNER, from D-11004 on C100-D, COORD 103)
- What: `crates/libtransmission/src/shim/gtest.rs` `begin()` made the per-test `TestInfo` with `Box::leak` (the Box plus two CStrings, three allocations per test run, since c935086b). It is the `harness` leak class every ASan gate accepts, and Miri reports it once a test finishes. `scripts/miri.sh` marked a test `clean` on "test result: ok. 1 passed" before looking for Miri's end-of-run leak report.
- Where: `crates/libtransmission/src/shim/gtest.rs` (`State.info`, `begin`, `current_test_info`, `finish`, `spawn`); `scripts/miri.sh` (classification in `run_one`, the two class lists); `docs/audit/asan-allow.txt` (comment line only).
- Fix: `TestInfo` is held as `Arc<TestInfo>` in the thread-local `State`; `current_test_info()` returns a clone; the value is freed when `finish` pops the state and the last clone drops. miri.sh: a `leak` class is tested before `clean`, and `clean` also requires rc 0; `leak` is a failing class like UB. No test body changed; no unsafe added or removed.
- Evidence the runner gives: full ASan with the `harness`-only groups listed in docs/audit/batches/B103/HK-37-note.md clean; Miri on the session-less modules of `scripts/miri.sh` with no `leak` rows. Analysis: docs/audit/batches/B103/HK-37-note.md.
- Link: D-11004, HK-06 (buffer_test note).
- Status: done in B103 (D-10905; docs/audit/batches/B103/HK-37-note.md).  B113 gate 00537e42c, D-11900.

### HK-40 test sessions wait for the pending global-address query at close (OWNER ruling, record only, closed with cell B103)
- What: every session that has IPv6 enabled starts an ip-cache global-address query (https://ip6.transmissionbt.com/, and the IPv4 counterpart https://ip4.transmissionbt.com/) as soon as it starts, so test sessions make that outbound lookup on a network that allows it. At session close the session waits, up to the web shutdown deadline, for that query. Where the IPv6 name resolves but the connect hangs, each session close costs about 9.7 s.
- Where: `crates/libtransmission/src/ip_cache.rs:684` `prepare_global_addr_query` (called from `update_global_addr`, :680; the service table is `IPQueryServices`, :340); `crates/libtransmission/src/session.rs:6377` `web_.startShutdown(10 s)` (closeImplPart1) with the wait in closeImplPart2; `crates/libtransmission/src/web.rs:785-792` `startShutdown` (sets the deadline) and `:293` `deadline_reached` (the curl loop kills the remaining tasks only then). The same on the old server (94740e65), the new server, and upstream: `upstream/libtransmission/session.cc:1481` `this->web_->startShutdown(10s);`, `:1496-1499` closeImplPart2 "if ((!web_->is_idle() || ... || !ip_cache_->try_shutdown()) && now < deadline) { announcer_->upkeep(); return; }" with the comment "also wait for all ip cache updates to finish so that web_ can safely destruct"; `upstream/libtransmission/ip-cache.cc:39-40` `IPQueryServices` and `:236-268` `update_global_addr` -> `mediator_.fetch`; `upstream/libtransmission/web.cc:233-241` `startShutdown`, `:477-479` `deadline_reached`, `:734` loop test.
- Finding: a behaviour note, not an UPSTREAM_BUGS row; upstream's code shows no defect (the wait is intended: web_ must not be destroyed under a running fetch, bounded by the 10 s deadline). Product and tests unchanged.
- Evidence: B103-v6 ffe24e3b (`git show ffe24e3b:ci-logs/hk35-v6-slow/summary.md` and the tsv files). IPv6 container vs standard: h01 9.75 s vs 1.17 s; rw31d_session_close_reply_is_flushed_before_the_server_is_freed 512.5 s vs 47.2 s; 182 of 216 rw31d tests about 9.7 s vs about 1 s; whole `rw31d_` filter 2588 s vs 383 s. In the gate container the name does not resolve, so G0 neither waits nor reaches the public network.
- For the user's final report: on a network that allows the lookup, test sessions contact ip6.transmissionbt.com and ip4.transmissionbt.com; with IPv6 resolving but unreachable, test runs are slower by about 9.7 s per session close. No change now.
- Link: HK-35.
- Status: done (record only; D-10906).  B113 gate 00537e42c, D-11900.

### HK-45 goldens leak their records on purpose; ASan accepts harness / harness-test leaks (OWNER ruling option B, COORD 111)
- What: the RW-19/RW-19b goldens (`Box::leak` records, `rw19_state()`) and the 10 RW-31c goldens (`Rec::new()`) leaked by design (D-10032, D-697); `scripts/asan.sh` accepted the `harness` and `harness-test` classes, and the `peer_io` group filter also ran `tests::rw31c_peer_io`.
- Fix: D-647 grant for those lines only: the tests own the objects (Box, `Rec::owned`, lent via `Box::into_raw` and freed via `Box::from_raw`, so a panic leaks instead of freeing) and drop them after the callback is unset / the io is gone; no assertion changed; asan.sh / asan-leaks.py / asan-allow.txt stop accepting harness and harness-test; `peer_io` filter exact (15 -> 3 tests); new self-test `scripts/tests/asan-harness-leak-selftest.sh`; `scripts/hk45-mutations.sh`.
- Evidence: native and ASan rc 0 clean for `tests::rw18_regress`, `tests::rw31c_peer_io`, `peer_io`; all recorded mutations killed (M5b = M5c site since S4); the extra mutant X1 (:5412) is killed by the new golden `rw19_g5c_set_location_move_from_old_path_true` (rw18_regress 46 passed native and ASan). Notes docs/audit/batches/B103/HK-45-note.md, HK-45-mutations.md.
- Status: done in cell B103 (D-11700); B113 gate 00537e42c, D-11900.

### HK-46 `verified_mutex_` held across `tr_torrentNew` in the fixture (OWNER D-19065; worker 110-H46, cell A106)
- What: `SessionTest::createTorrentAndWaitForVerifyDone` holds `verified_mutex_` from the snapshot to the wait, across `tr_torrentNew`. Upstream does the same (test-fixtures.h:356-374) and cannot block there; since form B (A106-J1 f351551d) `tr_torrentNew` off the session thread posts the add to the session thread and waits, so a verify-done callback queued on the session thread ahead of the add needs the mutex and the fixture hangs.
- Where: `crates/libtransmission/src/tests/test_fixtures.rs` :725-727 and :751 (track-B file).
- Fix: hold the lock for the snapshot only, take it again before `verify_wait`; patch `docs/audit/batches/A106/HK-46-locked-lines.patch` (commit d4bb8952), applied uncommitted for all A106 runs, committed with the rebase onto the test cell (D-647 grant). DEV test_fixtures.019.
- Test: `crates/libtransmission/src/tests/hk46_regress.rs` (two adds, a verify-done closure queued between them; hangs on the unfixed fixture, passes on the fixed one). Note `docs/audit/batches/A106/HK-46-note.md`, run plan `HK-46-run-plan.md`.
- Status: run (110-RJ1run, container, logs `docs/audit/batches/A106/H46r-*.log`, script `hk46-repeat.sh`): on the UNFIXED fixture (no HK-46 patch) the test hangs and the outer `timeout 100` kills it, rc 124 on 3 of 3 runs (`H46r-unfixed-hang.log`); with the HK-46 patch it passes 20 of 20 (about 5 s each, `H46r-fixed-repeat.log`). `blockingTorrentVerify` (test_fixtures.rs:963) holds the verified lock from :976 across `tr_torrentVerify` (:987) but that call only posts to the session thread (torrent.rs:6887, no wait), so form B does not make it wait there. After integration (patch HK-46 still uncommitted) `tests::hk46_regress` passes in the I7 run (`I7-tests-lib.log`) and in the RB1 run after the rebase (`RB1-tests-lib.log`, 0 failed). Integrated on the cell branch, rebased onto C100 4d2fb2ff; DONE: gated on 0ba2ba9a9 (docs/audit/batches/A106/GATE-A114*.md), landed with cell A106 (D-12002). The fixture patch is committed with the rebase onto the test cell (D-647); not run: the unfixed-hang case after the rebase.

### HK-47 TimerTest_repeatingStop is late under Miri Stacked Borrows (OWNER, A106 landing; record only)
- What: under Miri SB `tests::timer_test::TimerTest_repeatingStop` fails on lateness: timer_test.rs:606 count before stop 0 vs 1; :615 unchanged after stop. Alone, head fails 1 of 3, base 0 of 3 (`ci-logs/miri-A114g-rs-*`).
- Where: `crates/libtransmission/src/tests/timer_test.rs` :606, :615; row in `docs/audit/miri-allow.txt` (class test-failed).
- Fix: none; the row is listed by name as known (visible as KNOWN(HK-47) in the Miri summary, not hidden).
- Evidence: `docs/audit/batches/A106/GATE-A114.md` (TimerTest_repeatingStop under Miri SB, alone), `ci-logs/miri-A114g-rs-head-*.log`, `ci-logs/miri-A114g-rs-base-*.log`. Native 1000/1000 (`ci-logs/X47-native.log`); Miri SB trace `ci-logs/X47-miri-trace-1.log` shows the timer armed with the correct 200 ms deadline and fired late, because start_repeating alone took 426 ms under Miri; class ARMED-LATE (`docs/audit/batches/A106/X47-evidence.md`); scratch branch A106-X47scratch is not landed.
- Status: done at this landing (A106, D-12000, D-12002).

### HK-48 rw31e_daemon `two_free_ports` drops its probe listeners before the daemon binds (OWNER, A106 gate; open)
- What: `crates/daemon/tests/rw31e_daemon.rs` `two_free_ports` (:25-32) drops its probe listeners before the daemon binds; the first bind fails and the RPC bind retries after 5 s (`rpc_server.rs:2142-2152`); a session-close POST reached the parallel SIGHUP test's daemon (A106 gate daemon loop 389 of 390, serial run 72).
- Evidence: `docs/audit/batches/A106/D116-diagnosis.md`; 300 runs head/base, 300/300 on both.
- Home: track C's next cell, before its gate.
- Status: open.
- Status: DONE (cell C115, COORD 121): gated on C115 818f4be89 (G0 ci-logs/C120-G0.log 2464/0/27; full ASan ci-logs/C121-asan-full.log rc 0, 244 groups); landed on `port`. Also fix crates/daemon/tests/common/ports.rs (with HK-50); note docs/audit/batches/C115/HK-48-note.md.

### HK-49 rw20c clock race (global_state_lock in 5 tests)
- Cause: a clock race in rw20c; forced 20/20 on head and `port` (exactly the 4 messages). Fix: `global_state_lock` in 5 rw20c tests (C117-H49, 4ca21eac0..384ec6614); open note docs/audit/batches/C115/HK-49-note.md.
- Evidence: docs/audit/batches/C115/hk49-*.
- Status: DONE (C115, COORD 121).

### HK-50 cross-process RPC port claim (HK-52 and BUG-115 folded in, D-19085)
- Cause: a cross-binary RPC port collision (rw25 dropped its probe ports; rw31e's non-listening SO_REUSEADDR hold does not stop another process listening there). Fix: flock claim per port plus held socket in crates/daemon/tests/common/ports.rs, used by rw25, rw31e and bug89.
- Evidence: forced 10/10 with 10 REFUSED and control 10/10 (docs/audit/batches/C115/hk50*); notes docs/audit/batches/C115/HK-50-note.md and HK-48-note.md.
- Status: DONE (C115, COORD 121).

### HK-51 loops.sh exit status and .fail file
- Cause: loops.sh exited 0 on failed or hung runs. Fix: exit 1 on failed or hung runs and write a .fail file (a9883e22a); forced failing run rc 1 plus .fail (docs/audit/batches/C115/hk53-C120-hk51-*).
- Status: DONE (C115, COORD 121).

### HK-53 bug110 trigger (bug110_curl_thread_panic_aborts race)
- Cause: a race in bug110_curl_thread_panic_aborts, forced 20/20 before the fix. Fix on C117-H53 (25e48c76f): 300 ms delay on the trigger; BUG-110 mutation (curl-thread abort removed) fails; fix 20/20; new-test loop 60/60 serial and 30/30 parallel.
- Evidence: docs/audit/batches/C115/hk53-C120-* (delay, fix, mut, newtests-serial, newtests-parallel).
- Status: DONE (C115, COORD 121).

### HK-55 Tree Borrows UB in the announcer_udp_test helper
- Cause: Tree Borrows UB in the `from_ptr` helper of crates/libtransmission/src/tests/announcer_udp_test.rs (:519); base on `port` too (7 UB rows plus 15 timeouts). Fix: eed629f65 (C120-H55; announcer_udp_test.rs +33/-33 only).
- Evidence: ci-logs/C120-H55-* (miri-sb, miri-tb, native, rows.diff).
- Status: DONE (C115, COORD 121).

### HK-58 bug86_regress shared statics raced across parallel tests (HK-58b with it)
- Cause: `COMPLETENESS_HITS` and `SET_HITS` were shared statics in bug86_regress.rs, raced across parallel tests (ASan failure `:242`, actual 1 vs 2). Fix: one static counter per test, passed as `ud` (52a881ed4, 04e67b4b7, 818f4be89).
- Evidence: forced 10/10 on head and `port` (ci-logs/C121-H58-forced-*.log, C121-H58s-forced-*); controls (C121-H58-control-head.log, C121-H58s-control-head*.log); fixforce (C121-H58-fixforce.log, C121-H58s-fixforce-*); mutations (C121-H58-mutation.log, C121-H58s-mut-asan.log); ASan 20/20 (C121-H58-asan20.log); unfixed 9/20 (C121-H58s-asan20-unfixed.log); after statics (C121-F3-native-bug86.log, C121-F3-asan-bug86.log); patches docs/audit/batches/C121/*.patch.
- Status: DONE (C115, COORD 121).

### HK-54 Miri new rows on B118: timing rows under load (OWNER, COORD 119 gate; record only)
- What: the B118 Miri run (miri-sb-B119, miri-tb-B119) shows rows not in A114: SB `TimerTest_destroyedTimersStop`, and six TB `rw31f_golden` rows (f1e, f1h, l2, l5b, t2, t7).
- Evidence: destroyedTimersStop base load row (head 2/3 then 5/6, port 3/3 then 5/6); the :656 assertion is before the destroy, so the counted call came before it: lateness. The six TB rows are load rows of the full run at load 7-13, 3/3 alone. Logs `ci-logs/miri-B119-rows-*`, `miri-B119-mbase*`, `miri-B119-head2*`/`base2*` (base runs on branch B119-mbase); `docs/audit/batches/B119/GATE-B119.md`.
- Fix: none.
- Status: closed (COORD 119, D-12500).

### HK-56 TimerTest_RW31_timerSetFromInsideCallback fails (a,a,b) when the callback runs long (OWNER, COORD 119; closed, no change)
- What: `crates/libtransmission/src/tests/timer_test.rs` ~:845-872: timer a repeats 500k, timer b is armed in a's first callback for 200k. Under Miri SB it fails on head (0/3) and on `port` (0/3); alternating runs head 5/6, port 4/6.
- Mechanism: ours arms from `Instant::now()` at ev_loop.rs:1096 via timer_ev.rs:626 (DEV timer_ev.005); libevent arms from the cached wake time (upstream/third-party/libevent/event.c gettime :413-418, update_time_cache :2001 before timeout_process :2003). A slow callback of d before b.start puts b at W+d+200 vs upstream W+200, so lateness plus d over 300k gives a,a,b.
- Evidence: forcing on scratch branch B119-hk56-force (b52e03763 / 68580226f, never merged): a 350k sleep before b.start, forced 10/10 FAIL with exactly ["a","b","a"] vs ["a","a","b"] at timer_test.rs:864 (861 + 3 inserted lines); control 10/10 PASS. Verdict: explained row of DEV timer_ev.005 under a slow callback; fails on head and `port`.
- Fix: OWNER ruling: no product change, no test edit, BUG-116 stays unused. The test keeps its implicit assumption that callback time plus lateness stays below 300k.
- Status: closed (COORD 119, D-12500); DEVIATIONS CORRECTION timer_ev.005 cross-references it.

### HK-57 test-names.py pairs a result block that precedes its own header (tooling)
- What: `scripts/test-names.py` mislabelled the tests of a 0-test binary whose `test result:` block precedes its own header (ci-B119f.log lines 60-65), so names were attributed to the wrong binary.
- Fix: pairing corrected on `port` (6bbbd8819); checks on B118 93a6b3e22 (hk57-new-*.out).
- Status: done (COORD 119, D-12500).

### HK-60 UDP tracker failure timing differs from the reference in the real-torrent run (D-19091; record only)
- What: in the real-torrent run (head ede0cf028, tag 20261126-102127), UDP tracker failures differ in timing from the reference. Reference: all three UDP trackers fail at 31 s with retry about 330 s. Rust: empire-js fails at 30 s with retry 20 s, then at 61 s with retry 1828 s; the other two fail at 44 s with retry about 310 s.
- Not a failure of the run.
- Status: open, no work now.
