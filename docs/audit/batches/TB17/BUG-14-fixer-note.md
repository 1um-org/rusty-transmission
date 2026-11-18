# BUG-14 tail (B17, B18) fixer note, TB17-S

File: crates/libtransmission/src/tests/session_test.rs only (test-only; no production change).

## Changes
- B17 (`SessionTest_propertiesApi`, blocklist-enabled loop, ~line 373-374): the second setter call was `tr_sessionSetIncompleteDirEnabled(session, value)` (upstream copy-paste slip); now `tr_blocklistSetEnabled(session, value)`. Anchor `[deviation: session_test.014]` added (needs a DEV row, test-only fix of an upstream test slip). The `//|` mirror lines are untouched.
- B18 (`snapshotDir`, ~line 781): the `tr_file_read` result is now `ASSERT_TRUE!`d (helper used by `SessionTest_doesNotWriteToAConfigDirAnotherSessionHolds`). Same anchor family: a DEV row can cover both (anchor placed on B17 only; B18 has no behaviour change in passing runs).

## Evidence
- `ci-logs/gr-TB17-BUG-14-before.log` (parent test) and `-after.log` (new): `cargo test -p libtransmission --lib session_test`, 15 passed 0 failed both (these are test-strengthening changes, so the parent test passes too, by design).
- `ci-logs/gr-TB17-BUG-14-mutation.log`, temporary mutations, all reverted (session.rs and session_test.rs clean in git status):
  - A: `tr_blocklistSetEnabled` stores `!enabled`: NEW `propertiesApi` FAILED, OLD `propertiesApi` ok (old test never exercised the function).
  - B: snapshot read pointed at a missing file: NEW `doesNotWriteToAConfigDirAnotherSessionHolds` FAILED (the old code ignored the failed read).
- clippy -D warnings (libtransmission --all-targets), fmt --check, line-check on session_test.rs clean. `grep -c unsafe` session_test.rs: port 64, branch 64.
