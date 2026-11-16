# PLAN units: housekeeping and tooling (HK)

Part of `docs/audit/PLAN.md` (rules, gate codes G*, decisions PD-*). Paths are repo-relative. Review ids: A15-Bn = `docs/audit/review/tools-sys-infra.md`, HKn = its "Housekeeping and tooling" section, Hn = `docs/audit/housekeeping.md`.

Line format: **Risk · Gate · Depends · Parallel · Model · Size**.

---

### HK-01 Record the audit decisions (no code)
- What: add DECISIONS entries for PD-1..PD-8 (PLAN.md §3), the four user rulings (verbatim), the rewritten-module policy (PLAN.md §4) and the gate codes. Add a `docs/audit/PLAN.md` pointer to `handover/`.
- Where: `DECISIONS.md` (append), `LEDGER.csv` notes column convention (`1:1 mapping dropped (<unit>), last-1to1 <sha>`).
- Why: every later unit cites these; D-605(4) and the U11 Q4 "libc/paste only" property are superseded by the user's replacement rule (PD-2).
- Low · G0 (devcheck) · none · y · haiku · S

### HK-02 Stop `transmission-test-*` litter, then remove it (H1-H3, HK1-HK3, HK6)
- What: (a) `scripts/dev.sh:15-21` add `-e TMPDIR=/tmp`; (b) `crates/libtransmission/src/tests/test_fixtures.rs:314-329` `getDefaultParentDir` falls back to `std::env::temp_dir()` instead of the cwd (DEV row `test_fixtures.009`, upstream-inherited `test-fixtures.h:165-170`); (c) `.gitignore` add `transmission-test-*/`; (d) `git rm --cached tools/depgraph/__pycache__/depgraph.cpython-314.pyc`; (e) delete the 193 `crates/libtransmission/transmission-test-*` dirs (no dev container running).
- Why: cause is a cwd fallback plus Miri halting on `fcntl 0x25` before `Drop for Sandbox` (HK1). Goes first so no later run litters.
- Low · G0; `scripts/miri.sh session_test` and `scripts/ci.sh` leave 0 new dirs; `git ls-files | grep -c pycache` = 0 · HK-01 · y · haiku · S

### HK-03 Commit the ci-logs evidence state (H4, HK4)
- What: commit the 17 modified tracked `ci-logs/*-p4*/p5*` files and the 22 untracked `ci-logs/*-p6-*` logs as one "evidence snapshot" commit. Never `git checkout` them.
- Why: handovers cite them; leaving them dirty breaks "commit only your own paths".
- Low · every `ci-logs/` path cited in `handover/phase-6.md` resolves · none · y · haiku · S

### HK-04 devcheck in CI (H10, HK10)
- What: `scripts/ci-inner.sh` new step `[g] devcheck`: `python3 -I tools/devcheck/devcheck.py /w`, fail on non-zero, before "CI PASSED".
- Why: every unit adds DEV rows; integrators ran it by hand (handover §6.13).
- Low · G0 passes with 0 findings (baseline `ci-logs/devcheck-p6-VR.log`) · none · y · haiku · S

### HK-05 Swarm auto-route for `u7-*` (SWARM-GLOB, A15-B16, H9, HK9)
- What: `scripts/swarm.sh:61` route=1 arm becomes `tracker-smoke*|utp*|udp*|dht*|lpd*|u7-*`; fix the comment at `:25-27`.
- Why: 15 of 30 `u7-*` scenarios need UDP routing (incl. `u7-trk-*`); D-611 workaround becomes default.
- Low · `scripts/swarm.sh u7-lpd-ref-to-rs` and `u7-trk-ref-to-rs` without `SWARM_ROUTE` log `udp-route=1` and pass · none · y · haiku · S

### HK-06 Harness gates must fail on failure (A15-B4, B5, B6, B7, B9, B12, B15; HK11)
- What: `scripts/asan.sh:41-42,75-83,102` (return status, `PIPESTATUS`), `scripts/miri.sh:64-65` (exit 1 on this run's UB/test-failed/other rows; add `MIRI_ALLOW=<known rows file>` so known sites M-02/N-01/F-08 are listed, not hidden), `scripts/rpc-diff.sh:171,174`, `scripts/smoke-webui.sh:20-21,74`, `scripts/disk-compat.sh:163-165`, `scripts/count-unsafe.sh:34` (`br"`/`c"` raw strings), `scripts/u10c.sh:15-16`.
- Why: every later gate relies on these exit codes.
- Low · each script exits non-zero on an injected failure and 0 on the current tree; count-unsafe totals unchanged on HEAD (or the difference explained) · none · y · sonnet · M

### HK-07 Docker and script hardening (A15-B1, B2, B3, B8, B10, B11, B17; HK12)
- What: `docker/daemon/entrypoint.sh:63-64,94-99` (secret via env not argv; array/object type check); one shared COPY-source file list for `docker/daemon/Dockerfile:17-25`, `scripts/docker-ci.sh:44-57`, `scripts/docker-build.sh:54` incl. `upstream` submodule dirtiness; `scripts/u11.sh:11,20` (`PROJ` regex); `scripts/soak-long.sh:38` (refuse without `collected` marker or `FORCE=1`); `scripts/soak.sh:50-60` + `soak-long.sh:51-69` (GNU/Linux-portable stamps); `scripts/dev.sh:15-21` (`--user $(id -u):$(id -g)`, `HOME=/tmp`, writable cargo volume).
- Low · tests from the A15 rows (stub `jq`, `u11.sh up 'u11/../x'` exits 2, `DOCKER_CI_CHECK_ONLY=1` flags an `entrypoint.sh` edit); G0; GDC at batch end · HK-06 · y · sonnet · M

### HK-08 Soak shutdown harness fix (`docs/phase6/shutdown-timing.md` §4-5)
- What: `scripts/soak-long.sh:146-150` and `scripts/soak.sh` `cmd_stop`: stop `ref1 ref2 rs1 rs2` first and wait, then the tracker and the rest; `tools/soak/driver.py:755-784` `shutdown()` waits for process exit (container state), not RPC-port-closed; report time-to-exit (`FinishedAt - session_close`). Product behaviour unchanged (verdict: harness artefact). The open "15 s not 10 s" question is BUG-54.
- Low · a 10-minute `SOAK_TIMEOUT=600` run through both entry points: compose/info/status diff only where intended; Rust and reference exit within 3 s of each other · HK-07 · y · sonnet · S

### HK-09 Scratch files, build dirs, refs (H5-H8, HK5-HK8)
- What: delete the 10 uncited `target/` loose files (`b1.txt b2.txt ex1.rs ex2.rs ci-full.log i1b_dev.txt i1b_c12.txt verify_fixed.rs.u19 p6u18-env.sh vr2-before.count`), all `__pycache__/` dirs, finished per-unit build dirs (`target/linux-u9a linux-u9b linux-u10c linux-u10d linux-u10e linux-u11 u10c u11 u11-bin-* difftest-lib-u10e difftest-peer difftest-lib s2-scratch linux2`) and `target/debug`. KEEP: `target/linux`, `target/soak` (cited), `target/soak-long`, `target/wt`, `artifacts/reference-4.1.4.tar.gz` (documented backup), tag `port-1to1-baseline`, all tracked `ci-logs/`. Branches/worktrees: only `main`, `port`, no worktrees, no stashes; nothing to delete (commit 3c5b4ba, U12, is unreferenced and may be gc'd: RW-10 does not reuse it, D-607).
- Low · `grep -rl` of each name in `handover/ docs/ ci-logs/ scripts/ tools/` is empty before deletion; G0 · HK-03 · y · haiku · S

### HK-10 Miri Tree Borrows baseline (handover §6.5, §8)
- What: run `MIRI_TREE=1 scripts/miri.sh` over the 28-module list plus `remove_test`; record per-test SB vs TB results in `docs/audit/miri-tb-baseline.md`; list TB-only sites. Repeat the same run in DC-05.
- Why: TB never ran; bug units cite GM gates and need a baseline.
- Low · the doc exists; G0 · HK-06 (miri exit codes), HK-02 · y · sonnet · M

### HK-11 upstream-watch for rewritten modules (PLAN.md §4)
- What: `scripts/upstream-watch.py`: when a LEDGER-ed `rs_path` has no `//@ upstream: <path>` section (`:337-339` today only notes it), map the hunks against `git show <ref>:<rs_path>` where `<ref>` = `last-1to1:<sha>` from the LEDGER notes, else `port-1to1-baseline`; print the range as `<ref>@a-b` in .md and .csv. Add a "Rewritten modules" section to `docs/upstream-watch/RUNBOOK.md`. Also split `main` (`:257-484`) into md/csv writers and merge `hunk_range_old/new` (A15 simplification).
- Low · rerun `scripts/upstream-watch.py --to origin/4.1.x` before any rewrite: output byte-identical to `docs/upstream-watch/worklist-4.1.x.md`; a scratch copy of one rs file with markers stripped gives `port-1to1-baseline@a-b` ranges · HK-01 · y · sonnet · S

### HK-12 Audit coverage gap (HK13)
- What: haiku per-file audit (same format as STEP 2) of the uncovered tools: Python `tools/{swarm,soak,rpcdiff,diskcompat,realtorrent,devcheck,depgraph,overloads,gen-mods,pass-compare,u10c,u11}`, `tools/u10d/check.py`, `tools/difftest/*.py`; C/C++ `tools/difftest/cpp/*`, `tools/difftest/timeshim.c`; shell `tools/difftest/*.sh`, `tools/swarm/ut_udp.sh`; then one opus reviewer appends `docs/audit/review/tools-uncovered.md`. Any confirmed bug becomes a new BUG unit (no won't-fix).
- None (read-only) · coverage check script `docs/audit/check-coverage.py` reports 0 missing for these paths · none · y · haiku (auditors) + opus (reviewer, user-requested) · M

### UNS-00 Supply-chain gate for new crates (deps.md P2, PD-2)
- What: `cargo vendor` with `.cargo/config.toml` source replacement (offline Docker `cargo build --locked`, `docker/daemon/Dockerfile:34`); add `cargo deny check advisories` (with a vendored advisory DB snapshot) as `scripts/ci-inner.sh` step `[h]`; `docs/audit/crates.md` table: crate, version, purpose, advisories, own unsafe (cargo-geiger), date checked. Rows are added by each adopting unit.
- Low · G0 offline; GDC · HK-01 · y · sonnet · S
