# Batch B03 closed (track B, COORD 9; COORD 6 started it)

Units (8, one squashed commit each on branch `B03`, rebased on port after B02/B04a, integrated on `port`; shas as of B03 HEAD 78fc22e, see `git log` on port for the integrated ones): BUG-27 332bc7b, BUG-20 375821f, D-1207 a9d2b59, BUG-05 feb197b, BUG-26 bdbd90a, BUG-28 f0df7ff, BUG-35 b0051df, BUG-23 45c3e57, BUG-04 c27985f, D-1212 78fc22e. Unit docs: `docs/audit/batches/B03/<unit>.md`. Decisions D-1200..D-1213.

Method (D-626, D-1207): unit branches from `B03`, unit tests only (GR before/after by name, module tests, devcheck, clippy, fmt), review by a second agent, squash onto `B03`, one batch gate run, then integration. Every unit was reviewed; reviews rejected 7 of 8 first versions (unsafe growth, incomplete rows, helper-only regression tests, wrong DEV ranges) and all were fixed before the gates.

Gate evidence (B03 HEAD 78fc22e, baselines from port after B02/B04a):
- G0 `ci-logs/ci-B03-batch.log`: CI PASSED, 886 passed / 0 failed / 14 ignored (baseline 842/0/14), count-unsafe TOTAL 3822 SAFETY 3819 MISSING 0 (baseline 3810). Production per-module counts unchanged (cache.rs 12 -> 11); test files +12 lines: announcer_test +2, cache_test +4, peer_msgs_test +3, resume_test +4 (D-1213). devcheck 0 findings.
- Earlier runs: `ci-logs/ci-B03-pre.log` (line-check failure, fixed by fixups in BUG-23/BUG-26), first `ci-B03-batch.log` run pre-rebase failed count-unsafe MISSING (BUG-28 squash had lost its review commit; restored).
- GPe `ci-logs/GPe-B03-batch.log`: 2724 differing records vs 0, all intended, each record checked against its fix condition: `docs/audit/batches/B03/gpe-differences.md` (bitfield 2111 BUG-05; announce 1145 + scrape 163 BUG-23 interval clamp / peer port; msgs 293 BUG-04/BUG-05/BUG-27).
- GP `ci-logs/GP-B03-batch.log`: metainfo differ 49 -> 139 (+90: 40 piece length < 16 KiB, 40 negative length, 10 block count > u32), magnet 0 -> 13 (btmh info_hash2 string), all intended: `docs/audit/batches/B03/gp-differences.md`; DEV torrent_metainfo.013 extended.
- GK `ci-logs/disk-compat-B03-batch.log`: 57 file / 41 view differences, same as baseline.
- GRPC `ci-logs/rpc-diff-B03-batch.log`: 19 differing of 2944, same 3 classes as baseline (no manualAnnounceTime difference observed).
- GW `ci-logs/smoke-webui-B03-batch.log`: 0 failures.
- GS `ci-logs/swarm-B03-batch-<scenario>.log`: 19/20 PASS; u7-transport-mixed failed once (round 5, ref2>rs2 tcp/both) and passed on rerun (`...-rerun1.log`); it failed before on port (p6-I3), judged flaky.
- GDC `ci-logs/docker-ci-B03.log`: arm64 PASS; amd64 failed only the timing check `verify-ran` ("verify finished too fast to observe", tools/realtorrent/rt_driver.py:401, payload checks all ok); rerun `ci-logs/docker-ci-B03-rerun.log` amd64 PASS.

Deferred / notes:
- BUG-04 PW-B6 has a helper-level regression test only (D-1212).
- BUG-20 A05-B9 (libevent allocation failures) has no fault-injection test (unit doc).
- The rpc-diff allowlist for `manualAnnounceTime` (BUG-23 unit text) was not needed: no difference appeared; tools/rpcdiff is track A's if it ever is.
- Flaky harness checks for track A: rt_driver.py `verify-ran` (0.1 s poll) and swarm u7-transport-mixed round 5.

Next for track B (schedule.md): B10a (BUG-50b, 50c, 52) once B04 is done; BUG-24/25 need BUG-23 (done) and BUG-32.
