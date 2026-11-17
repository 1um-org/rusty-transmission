# C10 BUG-39: disk test bugs (DISKIO-B16..B19, UB-rename_test-200, UB-move_test-200/201/202)

Commit: branch C10-BUG-39 (one commit). Files: tests/rename_test.rs, tests/file_test.rs, tests/move_test.rs only.

Changed:
- DISKIO-B16: rename_test.rs discarded checks at the three named sites (548, 640, 655) wrapped in EXPECT_TRUE!. Loop checks at 709 and 737 are not in the row's sites and fail on files that are absent in that state (diagnostic: files 1 and 2 are not on disk there), so they are left as they were. Flagged for the COORD.
- DISKIO-B17: file_test.rs truncate-after-close replaced by a truncate on a read-only fd (opened and closed in the test); same EXPECT_FALSE/EXPECT_TRUE(error) assertions.
- UB-rename_test-200: torrentRenameAndWait state is Arc<AtomicI32>; user_data is Arc::into_raw of a clone, read back via ManuallyDrop.
- UB-move_test-202: completeness is Arc<AtomicI32>; the callback is unregistered (tr_sessionSetCompletenessCallback None) before the body returns.
- UB-move_test-200: setLocation state is Box::leak'd and read with read_volatile (the production side writes it with write_volatile).
- Not done: UB-move_test-201 (IncompleteDirTest done flag), DISKIO-B18 (ResumeHelper raw constructor needs a torrent.rs change, outside this unit's files), and ASSERT in place of EXPECT on the waits.

Records: DECISIONS D-1650; UPSTREAM_BUGS "Fixed in audit (BUG-39, C10)" section.

Tests: rename_test, file_test, move_test: 32 passed (logs/BUG-39-acceptance.log). file_test --test-threads=16, 5 loops: all 19 passed each (logs/loop-C10-BUG-39.log). clippy -D warnings (--all-targets) and cargo fmt --check: exit 0.
GR: with the expected string at rename_test.rs:548 broken, the strengthened check fails: `rename_test.rs:548: Failure` (logs/BUG-39-gr-before-mutated.log). The file was restored and the logs/BUG-39-acceptance.log run is the after state.

## Part 2 (D-1651, D-1652)
- UB-move_test-201 fixed: leaked data, `done` Arc<AtomicBool>, waits ASSERT_TRUE (move_test.rs 258, 279, 368).
- DISKIO-B18 fixed test-side: `tr_torrent__ResumeHelper { tor_: tor }` (two sites in rename_test.rs); torrent.rs untouched.
- Finding (D-1652): rename_test.rs ~709/737 loop checks fail when wrapped in EXPECT_TRUE (files 1, 2 absent in that state); left unchanged.
- Evidence: ci-logs/gr-C10-BUG-39-2-before.log (HEAD, done never set: 6 failures at line 257, 20.3s) vs -after.log (1 failure per case at 258, 11.2s, then real run: file_test --test-threads=16 5x 19 passed, rename_test 3 passed, move_test 10 passed, clippy -D warnings and fmt exit 0).
