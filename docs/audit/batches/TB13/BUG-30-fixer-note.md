# BUG-30 fixer note

Changes (branch TB13-BUG-30):
- torrent_files.rs move trace (~line 787): message is now "Moving file #N from '<old>' to '<new>'" [deviation: torrent_files.009]. UB-torrent_files-001.
- torrent_files.rs sanitize_subpath (~line 1204): last byte stripped only when it is '/' [deviation: torrent_files.010]. UB-torrent_files-002.
- file_piece_map.rs file_offset (~line 523-528): it >= len clamps to the last file, offset measured from its begin (past its end); no panic [deviation: file_piece_map.003]. UB-file_piece_map-001.

Tests (appended, plain #[test]):
- tests::file_piece_map_test::bug30_file_offset_past_end_does_not_panic
- tests::torrent_files_test::bug30_sanitize_subpath_empty_path_keeps_append_me
- tests::torrent_files_test::bug30_move_trace_names_destination

Before (ci-logs/gr-TB13-BUG-30-before.log): "test result: FAILED. 0 passed; 3 failed" (file_offset panics at file_piece_map.rs:526).
After (ci-logs/gr-TB13-BUG-30-after.log): "3 passed; 0 failed"; torrent_files_test 10 passed, file_piece_map_test 6 passed; clippy -D warnings, fmt, line-check OK.

Note: the ledger sketch says sanitize_subpath(["a","","b"]) gives "a/b"; actual (unchanged) behaviour is "a//b" since empty segments are still appended; left as is.
Unsafe count: torrent_files.rs 4 (port) / 4 (branch); file_piece_map.rs 5 / 5.
Upstream-inherited: yes, all three.
