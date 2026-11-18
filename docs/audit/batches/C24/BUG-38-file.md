# BUG-38 file part (DISKIO-B13): records

Branch C24-FILE, code commit 9e88a28c, records commit "BUG-38: records (file part)". Fixer note: BUG-38-file-fixer-note.md.

## What
- file_posix.rs: tr_sys_file_read/write/write_at take slices (the slice length is the size); tr_sys_file_read_at_slice added; the raw tr_sys_file_read_at stays only for verify.rs:437 (DEFERRED).
- tr_sys_dir_create takes &[u8] (embedded NUL gives EINVAL); tr_sys_dir_create_temp takes &mut [u8]; tr_sys_dir_read_name returns Option<&CStr> borrowed from the handle.
- inout.rs: read_entire_buf/write_entire_buf take slices; get_fd, read_or_write_bytes, read_or_write_piece take &mut tr_session and a PieceBuf enum; the session is dereferenced once (inout.008 tag moved to that line). Public tr_ioRead/tr_ioWrite/tr_ioTestPiece unchanged.
- makemeta.rs: blocking_make_checksums indexes the piece buffer instead of a raw pointer.
- Callers: file.rs, utils.rs, open_files.rs, torrent_files.rs, daemon.rs (pid file), tests copy_test, file_test, open_files_test, test_fixtures.

## Rows (DEVIATIONS.md)
- file_posix.102 (reworded: borrowed CStr instead of addr_of! over d_name), file_posix.109 (slice / CStr signatures), inout.008 (reworded), inout.011 (slices and &mut tr_session threaded), makemeta.303 (index instead of bufptr).
- Anchors: `// [deviation: <id>]` at file_posix.rs (8 signature sites), inout.rs (6 sites), makemeta.rs:873.

## Tests
- GR: bug36_regress::bug38f_file_io_is_bounded_by_the_slice, bug38f_dir_functions_take_slices_and_borrow. Before: type-level compile failure on the parent (ci-logs/gr-C24-BUG-38f-before.log). After: 2 passed (ci-logs/gr-C24-BUG-38f-after.log).
- Module tests (file_test, copy_test, open_files_test, inout) pass in the UNS-13a run (ci-logs/C24-UNS-13a-libtests.log).

## Unsafe (scripts/count-unsafe.sh)
- file_posix.rs 40 -> 39; file.rs 2 -> 0; inout.rs 5 -> 5; TOTAL 3713 -> 3700. No module grew.

## Deferred
- verify.rs:437 to tr_sys_file_read_at_slice, then drop the raw tr_sys_file_read_at (wide unit, track A/B file list).
- Path C-string parameters other than tr_sys_dir_create (tr_sys_file_open_temp template, tr_sys_path_native_separators) and tr_buffer/watchdir (BUF part).
