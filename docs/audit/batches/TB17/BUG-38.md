# BUG-38 PARTIAL (D-2304, cell TB17, branch TB17-F)

Fixer note: `BUG-38-fixer-note.md` (same folder). Code commits: dd2cd08, 9c13df3, 832a382 (record of compaction test on the parent).

## Done
- DISKIO-B11: watchdir_inotify.rs short-read message uses ev.len (watchdir_inotify.010).
- DISKIO-B12: tr_buffer.rs reserve_space compacts with copy_within (tr_buffer.004); one unsafe fewer.
- DISKIO-B14: watchdir_base.rs Leaked<T> owner (watchdir_base.004), watchdir_generic/watchdir_inotify hold it; base_mut trait method (watchdir.006).
- tr_sys_dir_get_files kept as one function with the upstream signature; callers check the error (watchdir.rs unchanged).

## Open (DISKIO-B13)
- tr_buffer StackBuffer { buf, begin, end } rewrite and u8 slice API: callers in peer_msgs, webseed and tests; too wide for this unit.
- file_posix read/write over slices; tr_sys_dir_read_name -> Option<&CStr> tied to &mut Dir: callers in torrent_files.rs, test_fixtures.rs, file_test.rs.
- inout with &mut tr_session: callers in cache.rs (track C) and torrent.rs (off limits this wave).

## Rows
DEVIATIONS.md: watchdir_inotify.010, tr_buffer.004, watchdir_base.004, watchdir.006. No WITHDRAWN rows.
DECISIONS.md: D-2304.

## Tests (crates/libtransmission/src/tests/bug38_regress.rs, registered in tests/mod.rs)
- bug38_short_name_read_message_uses_expected_length: before: does not compile (helper absent); after: ok.
- bug38_stackbuffer_compaction_keeps_content: passes before and after (UB-in-form, visible only under Miri; not a before-fail GR).
- Existing watchdir_test (generic and native, mock timer maker) pass after the re-box change.

Logs: ci-logs/gr-TB17-BUG-38-before.log, ci-logs/gr-TB17-BUG-38-after.log (after also runs buffer_test, watchdir_test, file_test, bug36, makemeta, blocklist, peer_io, handshake, peer_msgs, announcer_udp: all pass).

## Checks
Fixer reports clippy -D warnings and fmt clean, line-check OK. unsafe count parent/branch: file 2/2, tr_buffer 18/17, watchdir 1/1, watchdir_base 3/1, watchdir_generic 5/4, watchdir_inotify 22/21.
