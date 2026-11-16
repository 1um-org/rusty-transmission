# Phase 6 unit U-A: input-file bug fixes (blocklist, resume, session)

Unit `ua`, branch `p6-ua`. Bugs from `docs/phase6/U0-ub-triage.md` section U-A. Three fixed with a regression test each; one (UB-session-551) not fixed because the triage premise is wrong (see below). No `unsafe` in the fixes; the added tests carry 4 `unsafe` blocks, each with a SAFETY note.

## Fixes

| Bug | File | Fix | Regression test | Before the fix | After |
|---|---|---|---|---|---|
| UB-blocklist-001 | `blocklist.rs` `parseCidrLine` | `pflen > 32` returns `None`; `pflen == 32` uses mask `u32::MAX`; the translated `assert!(pflen < 32)` is removed | `BlocklistTest.p6CidrPrefix32IsASingleAddress` (blocklist_test.rs, appended): file `1.2.3.4/32` + `5.6.7.8/33`; 1 rule, only 1.2.3.4 blocked | FAILED: `panicked at blocklist.rs:666:5` (the assert) | ok |
| UB-resume-150 | `resume.rs` `load_progress` | `ll.first().and_then(value_if::<i64>).unwrap_or(0)` instead of `ll[0]` | `ResumeTest.p6TimeCheckedEmptyListLoads` (resume_test.rs, appended): `progress.time_checked` = two empty lists | process SIGABRT (index panic on `ll[0]` during `tr_torrentNew`, then the abort from the observable-drop assert while unwinding) | ok |
| UB-session-552 | `session.rs` `bandwidthGroupRead` | `value_if::<i64>(k).or_else(|| value_if::<f64>(k).map(|d| d as i64))` for `upload_limit` and `download_limit` | `SessionTest.p6BandwidthGroupLimitsSurviveRestart` (session_test.rs, appended): set group limits 77/33 KB/s, `tr_sessionSaveSettings`, close, init again on the same dir, read the group's limits | FAILED (`EXPECT_EQ(77.0, down)` in gtest.rs; limit read back as 0) | ok |

Logs: before `ci-logs/ua-before.log`, after `ci-logs/ua-after.log` (main tree, not committed). Command: `cargo test -p libtransmission p6<Name>` per test, one run each.

## Not fixed: UB-session-551

The triage says `--log-level` / `message-level` 3-5 are ignored by the daemon. Measured on this code: a session initialised with `message-level = 5` (DEBUG) ends with `tr_logGetLevel() == 5` even without the fix (the test passed before any change; I then removed it, as a test that passes before and after proves nothing). Cause: `tr_sessionInit` merges the same `message-level` into the session `Settings` (`log_level` field, session.rs:1695), and `initImpl` calls `setSettings(settings, force = true)`, which runs `tr_logSetLevel(new_settings.log_level)` (session.rs:5232). So the level is applied a few calls later regardless.

The `value_if::<bool>` read only affects the early-start window between the top of `tr_sessionInit` and `initImpl` (`tr_session::new` and `bandwidthGroupRead`), in which no code logs; there is no observable difference and no seam to assert on. A "fails before the fix" test is therefore impossible, so per the brief the bug is left. If the integrator wants it anyway (harmless, matches the evident intent), the change is the single call at session.rs:4814 `value_if::<i64>(TR_KEY_message_level)` and `tr_logSetLevel(tr_log_level(val.unwrap() as _))`.

UPSTREAM_BUGS text for UB-session-551: status `open (not a visible bug: initImpl re-applies the level through settings_.log_level (session.rs:5232); only the early-start read is wrong, with no observable effect; P6 U-A left it, see docs/phase6/ua.md)`.

## unsafe counts (`scripts/count-unsafe.sh`)

Baseline TOTAL unsafe=4274 SAFETY=4258 -> now 4278 / 4262, MISSING 0. The +4 are in the new tests (session_test.rs, resume_test.rs, blocklist_test.rs); no production module changed its count.

## Test numbers

CI PASSED: 765 passed / 0 failed / 14 ignored (baseline 762 / 0 / 14; +3 new tests). fmt, clippy, line-check, count-unsafe 0 MISSING all pass.

CI log: `ci-logs/ci-p6-ua.log` (main tree).

## Rows for the integrator

### DEVIATIONS.md (append)

```
DEV blocklist.101 | crates/libtransmission/src/blocklist.rs | 665 | fix | libtransmission/blocklist.cc:211 | parseCidrLine: the translated assert!(pflen < 32) is replaced by: prefix > 32 returns None (not a valid CIDR mask), prefix == 32 uses mask u32::MAX; upstream shifts a uint32_t by 32 or more (undefined behaviour; blocks all of IPv4 on x86); fixes UB-blocklist-001 (P6 U-A)
DEV resume.101 | crates/libtransmission/src/resume.rs | 1219 | fix | libtransmission/resume.cc:663 | load_progress: an empty per-file time_checked list gives base 0 (ll.first()...unwrap_or(0)) instead of indexing ll[0] (out of bounds: UB in C++, panic in the port); fixes UB-resume-150 (P6 U-A)
DEV session.101 | crates/libtransmission/src/session.rs | 3901, 3910 | fix | libtransmission/session.cc:122 | bandwidthGroupRead: upload_limit and download_limit are also read as a double (cast to i64) because bandwidthGroupWrite saves them as doubles; upstream reads int64 only, so group speed limits were lost on restart; fixes UB-session-552 (P6 U-A)
```
(Check the next free `.101`-style ids against DEVIATIONS.md before appending; line numbers are Rust lines in the p6-ua tree.)

### UPSTREAM_BUGS.md ("fixed in P6" notes: replace `status:`)

- UB-blocklist-001: `status: fixed in P6 (U-A): prefix > 32 ignored, /32 = single address; regression test BlocklistTest.p6CidrPrefix32IsASingleAddress; DEV blocklist.101`
- UB-resume-150: `status: fixed in P6 (U-A): empty time_checked list gives base 0; regression test ResumeTest.p6TimeCheckedEmptyListLoads; DEV resume.101`
- UB-session-552: `status: fixed in P6 (U-A): group limits also read as double; regression test SessionTest.p6BandwidthGroupLimitsSurviveRestart; DEV session.101`
- UB-session-551: see "Not fixed" above.

### Other integrator notes

- Run `scripts/disk-compat.sh` (G3: resume, blocklist, session settings). The Phase 4 U4 disk-compat group that showed the lost bandwidth-group limits (docs/phase4/U4-disk.md) is expected to flip to "bug-fix difference" (Rust keeps 77 after restart, reference 0).
- LEDGER notes: none (no Rust line removed from the mapping; the removed `assert!` and replaced `let mask` / `let base` / `if let` lines sit between the same `//|` upstream comments).
