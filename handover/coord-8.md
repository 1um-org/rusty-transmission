# COORD 8 handover (track A: B01 close + all of B02), 2026-11-17

## State
B01 and B02 are closed and on `port`. Track A has nothing in flight: no worktrees, branches or heavy slots (`target/heavyA1.lock`, `heavyA2.lock` released). `target/sched/inflight-A.txt` is emptied. D- block D-1400..D-1499: used D-1400..D-1417 (D-1408 for HK-07).

## Done
- B01 close: batch-end gates at d472cab passed (COORD 5's worker; logs 62a4b62): ci.sh 836/0/14, unsafe 3830, devcheck 0, deny ok; DOCKER-CI PASS amd64 + arm64. `handover/audit-batch-B01.md`, PLAN status, BUG-56..61 slot note (08338ec). Worktree HK-06 and branch B01-HK-06 removed. D-1405.
- B02 (all 11 units; HK-12 was COORD 3): HK-07 bc7a403 24e8f21; BUG-53/61 5b8c695..1eca8c8 (landed before the batch gate, D-1416); HK-08 de0c727 + eb688fa (batch-gate fix: soak-long waits on soaklong-*); BUG-57 fd4da8e; BUG-56 6959ada; BUG-58 311e4eb; BUG-59 9b6d525; BUG-60 2612bf8; HK-10 5bc3581; records 061d0e6, 1c6ceb2; logs 816a3a5; batch doc `handover/audit-batch-B02.md` + PLAN status 27d1a0d.
- B02 batch gate (D-626, one run): G0 `ci-logs/ci-B02-batch.log` CI PASSED 841/0/14, unsafe 3828 (SAFETY 3818), MISSING 0, devcheck 0; GL/GP/GPe identical to p6-VR; u10d 6000/0; GRPC 2944/2925/19/3; GK 41 view diffs (was 42, cold2 peer_port gone); GS swarm + ut_udp PASS; soak 10 min via soak.sh and soak-long.sh (time_to_exit 2.06-2.97 s, spread 0.91 s); u11 PASS; DOCKER-CI PASS amd64 + arm64 (`ci-logs/docker-ci-B02.log`).

## Gate scripts and tools changed by B02 (other tracks gate with these now)
scripts/docker-ci.sh (shared COPY list `docker/daemon/copy-sources.txt`; hash excludes tools/ and upstream/third-party), scripts/docker-build.sh, scripts/dev.sh (`--user`, HOME=/tmp, CARGO_HOME=/cargo), scripts/u11.sh (PROJ regex), scripts/soak.sh, scripts/soak-long.sh (refuses without `collected` unless FORCE=1; stop order; panic_pattern.py copied), scripts/asan-leaks.py, scripts/miri-native/shims.c, docker/daemon/{Dockerfile,Dockerfile.dockerignore,entrypoint.sh}; tools/devcheck/devcheck.py, tools/pass-compare/pass_compare.py, tools/depgraph/depgraph.py (refuses LEDGER wipe without --force), tools/u10d/{check.py,src/main.rs}, tools/difftest/{compare,compare_lib,compare_peer}.py, tools/difftest/src/bin/*, tools/difftest/cpp/* (exit 2 + HARNESS), tools/rpcdiff/*, tools/diskcompat/*, tools/swarm/*, tools/soak/* (+ new panic_pattern.py), tools/u10c/measure.py, tools/u11/stall.py.

## Next
- B02 is done; per schedule.md §2 track A's next cell is step 2 (B04b: BUG-15b W, then BUG-31 W), once B03 and B04a are done.
- Deferred (in audit-batch-B02.md): BUG-61 HARNESS-abort path and Rust fd-1-closed are code-checked only; BUG-59 B25 order fixture not built; HK-10 lists 28 TB-only Miri rows (`docs/audit/miri-tb-baseline.md`), some in observable.rs (rewritten by BUG-46 since).
- The user's long soak in `target/soak-long` (started 2026-11-16, DONE, not collected) is the user's: never collect/FORCE it (D-1417). New soak-long.sh refuses to start over it, which is intended.

## Gotchas
- Haiku workers often end their turn while waiting for a heavy slot or after a mid-task message, instead of looping; twice this needed a sonnet (low) re-run. State "keep looping in foreground calls" and give the whole remaining task in one brief.
- A worker ignored a SendMessage redirect, saying it was "not from COORD". Put rule changes in the brief file as well as in messages.
- Fresh worktrees have an empty `upstream/` (submodule): devcheck on the host reports ~1495 e-locator findings, and the docker image build fails. Copy the needed upstream subdirs (git-ignored) or run devcheck via ci-inner (mounts upstream). A copied upstream/ with its `.git` file breaks `git status` in that worktree.
- `PROJ=swA` is rejected by compose (uppercase): use `PROJ=swa`.
- The gate soaks used MAIN's `target/linux/release` daemon (B02 has no product-code change).
- `git cherry` shows `+` for cherry-picked units because DECISIONS.md merges change patch ids: compare file contents instead.
- Worker brief for this track: `handover/b02-unit-worker.md` (D-625, D-626, D-628 folded in).
