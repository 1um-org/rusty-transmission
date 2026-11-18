# BUG-66 fixer note (A39-T)
- rename_test.rs:~697 and ~730 (both loops after the incomplete-torrent section): files 1,2 assert `find_file(i).is_none()`, files 0,3 `EXPECT_TRUE(testFileExistsAndConsistsOfThisString)`. Stricter than upstream (discarded result).
- Before (temporarily inverted `is_none` -> `is_some`, not committed): ci-logs/gr-A39-BUG-66-before.log: RenameTest_multifileTorrent FAILED (asserts fire for i=1,2). After: gr-A39-BUG-66-after.log: RenameTest_* 3 passed.
- Unsafe: no change (rename_test.rs 7/22, TOTAL 3365 on base and after).
- Suggested DEV row (anchor not placed, devcheck orphan rule): rename_test.rs ~697,~730 | test | rename-test.cc:379,394 | BUG-66 loops assert instead of discarding (files 1,2 absent, 0,3 contents). Close D-1652.
