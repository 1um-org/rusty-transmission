# BUG-14 tail: B17 and B18 (session_test), TB17-S

Decision: D-2305. Commit cb0be27 (code), this commit (records).

## What changed
- `crates/libtransmission/src/tests/session_test.rs`, propertiesApi blocklist-enabled loop (lines 373-374): the second setter call was `tr_sessionSetIncompleteDirEnabled` (upstream copy-paste slip, session-test.cc:179); now `tr_blocklistSetEnabled`. Anchor `[deviation: session_test.014]`.
- Same file, snapshot helper (~line 781): the `tr_file_read` result is `ASSERT_TRUE!`d. B18 has no DEV row of its own; it is covered by the same anchor family and changes no behaviour in passing runs.
- Test-only change; no production code touched. `//|` mirror lines unchanged. `unsafe` count in session_test.rs unchanged (64 on port and branch).

## Rows
- DEVIATIONS.md: `DEV session_test.014` appended (lines 373-374, category test).
- DECISIONS.md: D-2305.

## Tests
- `run cargo test -p libtransmission --lib session_test`: 15 passed, 0 failed before and after (the parent test passes too: the change strengthens the test, by design).
- Mutation checks (temporary, reverted): A, `tr_blocklistSetEnabled` stores `!enabled`: new propertiesApi FAILS, old passes. B, snapshot read pointed at a missing file: new doesNotWriteToAConfigDirAnotherSessionHolds FAILS, old ignored the failed read.
- clippy -D warnings (libtransmission --all-targets), fmt --check, line-check on session_test.rs: clean.

## Evidence
- ci-logs/gr-TB17-BUG-14-before.log
- ci-logs/gr-TB17-BUG-14-after.log
- ci-logs/gr-TB17-BUG-14-mutation.log
- Fixer note: docs/audit/batches/TB17/BUG-14-fixer-note.md
