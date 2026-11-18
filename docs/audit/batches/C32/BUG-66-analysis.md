# BUG-66 analysis: rename_test loop checks discarded (D-1652)

## Verdict
Test-flow artefact inherited from upstream, not a product bug. Files 1 and 2 are absent because the test itself deletes them and never recreates them.

Evidence:
- `upstream/tests/libtransmission/rename-test.cc:310-322` ("Test it an incomplete torrent"): removes the on-disk files for index 1 and 2 (`tr_sys_path_remove(str)` twice), then removes the dirname of file 2, `sync()`, `blockingTorrentVerify`. It then checks that `tr_torrentFindFile(tor, i)` is "" for i=1..2 (cc:~346-350; Rust `rename_test.rs:640-648` does the same, with `EXPECT_EQ`).
- Nothing after that point recreates files 1 and 2. The following steps only rename in metadata (cc:354-396): `catus -> foo -> catus`, `Felidae -> gabba`, then `gabba -> Felidae`, `Tiger -> Snow Leopard`, `Tony -> 10.6`. The torrent stays incomplete, so rename only renames what exists on disk (file 3 and file 0 live in other dirs).
- `testFileExistsAndConsistsOfThisString` (cc:88-98, Rust `rename_test.rs:181-198`) returns `false` when `tor->find_file(i)` is none. So for i=1,2 the loop helper returns false in C++ as well. Upstream discards the return value in these loops (cc:379 and cc:394; Rust `rename_test.rs:707` and `:735`), so the C++ test never notices. Wrapped in EXPECT_TRUE it would fail in C++ too.
- The earlier same-pattern calls at cc:344 and cc:352 (files 0 and 3, which do exist) are already wrapped in EXPECT_TRUE in the Rust port (`rename_test.rs:638`, `:653`) and pass. That confirms the helper, fixtures and `find_file` work for present files.
- `torrent.rs:5197-5206` `find_file` is a straight port of upstream (buildSearchPathArray + `files().find`); no divergence found. Files 0 and 3 are found after every rename in the same loops (fixture and rename path are good for them).

## Ranked hypotheses (for the record)
1. (confirmed by reading) Upstream test bug: deleted files 1,2 never restored; assertion would fail in C++ too. Confirm in the cell: run with a temporary `eprintln!` of `find_file(i).is_some()` per i in both loops; expect `[true,false,false,true]` in both loops.
2. (ruled out) Fixture creates only some files: the same fixture passes at `rename_test.rs:539-609` for 1 and 2 in the complete state.
3. (ruled out) Partial suffix / wrong path base after rename: files 0 and 3 resolve in the same loops, and files 1,2 reported absent by `tr_torrentFindFile` already at :640-648, before any rename.
4. (low, optional) Product bug that rename of an incomplete torrent loses track of existing files: not indicated, file 0 and 3 survive 5 renames. Cheap extra check: after the final loop assert `find_file(1/2).is_none()` (see below), which would also catch a rename that wrongly materialised files.

## Proposed fix (test only, no product change)
File: `crates/libtransmission/src/tests/rename_test.rs`, lines 705-708 and 733-736 (both loops, `i` in 0..4). Keep the `//|` upstream comment lines as they are; add the Rust-side logic only. Sketch:

```rust
    while i < 4 {
        EXPECT_STREQ!(cs_opt(strings[i]), cs_opt(tr_torrentFile(tor, i).name));
-       RenameTest::testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]);
+       // files 1 and 2 were deleted above and the torrent is incomplete, so they must stay absent (D-1652, BUG-66)
+       if i == 1 || i == 2 {
+           EXPECT_TRUE!(torr(tor).find_file(i).is_none());
+       } else {
+           EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]));
+       }
        i = i.wrapping_add(1);
    }
```
Add a `//@ deviation:` / DEV-row note per RULEBOOK-OPS for the stricter checks (upstream discards them), and replace the D-1652 note with a closing decision. Nothing is weakened: the loops gain assertions (files 0,3 contents; files 1,2 absent).

Alternative (not preferred): re-create files 1,2 before the loops; this changes test semantics, so rejected.

## Expected regression evidence
- Before: with the naive `EXPECT_TRUE` wrap, `SandboxedTest`/`RenameTest_multifileTorrent` fails twice per loop (i=1,2), as in D-1652 (this confirms hypothesis 1; may be shown in the cell log from a scratch run, not committed).
- After: `RenameTest_multifileTorrent` passes with the new asserts; run the rename_test filter plus G0 (full lib tests). Sanity mutation (optional, not committed): make a loop expectation wrong (e.g. require file 1 present) and see failure.

## Files the unit needs
- `crates/libtransmission/src/tests/rename_test.rs` (held by track B now; start when released)
- `DECISIONS.md` (close D-1652), DEV row file per rulebook for the stricter-than-upstream asserts
- No `torrent.rs`/`torrent_files.rs`/`test_fixtures.rs` change.

## Unit block draft for docs/audit/PLAN-units-bugs.md

### BUG-66 rename_test loop checks discarded (D-1652)
- What: In `RenameTest_multifileTorrent` the two loops after the "incomplete torrent" section call `testFileExistsAndConsistsOfThisString` with the result discarded (as upstream does). Analysis (`docs/audit/batches/C32/BUG-66-analysis.md`): files 1 and 2 are deleted by the test itself and never recreated, so an EXPECT_TRUE fails in C++ too (upstream test bug, no product bug). Make both loops assert: contents for files 0 and 3, `find_file` is none for files 1 and 2. No check is removed or weakened; record the stricter-than-upstream asserts as a DEV row.
- Where: `tests/rename_test.rs` (lines ~705 and ~733); `DECISIONS.md` (close D-1652).
- Low (test only) · G0 · none; rename_test.rs is held by track B, start when free · y · sonnet · XS
