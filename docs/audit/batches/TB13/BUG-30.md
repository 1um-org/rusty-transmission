# BUG-30: file maps and paths (TB13)

Branch TB13-BUG-30. Fix commit a6c6cc1 (fixer note: `BUG-30-fixer-note.md`). Records and unit doc: this commit.

## What changed
- `torrent_files.rs` move trace (~line 790): message is now "Moving file #N from '<old>' to '<new>'". Upstream printed the source twice and never the destination. Anchor `torrent_files.009`. UB-torrent_files-001.
- `torrent_files.rs` sanitize_subpath (~line 1207): the trailing byte is removed only when it is '/'. Upstream removed the last byte of caller data for an empty path. Anchor `torrent_files.010`. UB-torrent_files-002.
- `file_piece_map.rs` file_offset (~line 524-529): an offset at or past the total size maps to the last file, measured past its end; no index past the end, no panic. Anchor `file_piece_map.003`. UB-file_piece_map-001.

## Rows added
- DEVIATIONS.md: `torrent_files.009`, `torrent_files.010`, `file_piece_map.003` (category p6-fix, "deliberate deviation from upstream").
- UPSTREAM_BUGS.md "Fixed in audit": notes for UB-torrent_files-001, UB-torrent_files-002, UB-file_piece_map-001. The "status: open" lines in their sections are unchanged.
- DECISIONS.md: D-1904.
- LEDGER.csv: no row added. No earlier audit fix for these modules (B03 `torrent_files.008`, A07-B1) wrote a LEDGER note, so none is added here.

## Tests (GR, regression)
- `tests::file_piece_map_test::bug30_file_offset_past_end_does_not_panic`
- `tests::torrent_files_test::bug30_sanitize_subpath_empty_path_keeps_append_me`
- `tests::torrent_files_test::bug30_move_trace_names_destination`

## Evidence
- Before (parent code, `ci-logs/gr-TB13-BUG-30-before.log`, exit 101): `test result: FAILED. 0 passed; 3 failed`; file_offset panics at `file_piece_map.rs:526`.
- After (`ci-logs/gr-TB13-BUG-30-after.log`, exit 0): `test result: ok. 3 passed; 0 failed`; torrent_files_test 10 passed; file_piece_map_test 6 passed.
- Devcheck: `ci-logs/devcheck-TB13-BUG-30.log`.

## Open observation (from the fixer note)
- The ledger sketch said `sanitize_subpath(["a","","b"])` gives "a/b". The actual behaviour, unchanged by this fix, is "a//b": empty segments are still appended, and only the trailing '/' is removed. Left as is; the ledger sketch should be corrected or the case reviewed.
