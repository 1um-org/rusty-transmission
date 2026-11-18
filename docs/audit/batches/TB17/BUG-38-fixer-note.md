# BUG-38 fixer note (TB17-F)

## What changed
- DISKIO-B11 `watchdir_inotify.rs`: the "Couldn't read filename: expected ..." log now passes `ev.len` (was sizeof(inotify_event)); the message is built by `filename_short_read_message` (watchdir_inotify.010).
- DISKIO-B12 `tr_buffer.rs` `reserve_space`: compaction is `buf_.copy_within(begin..end, 0)` (tr_buffer.004), no raw-pointer copy under a live shared slice. Removes one `unsafe`.
- DISKIO-B14: `watchdir_base.rs` new `Leaked<T>` (defined in watchdir_generic.rs to keep the per-file unsafe count down; NonNull from Box::leak, freed in Drop, never re-boxed before). `BaseWatchdir::new` returns `Leaked<BaseWatchdir>` (watchdir_base.004); `GenericWatchdir` holds it and its rescan timer captures a pointer to the base allocation, not to the outer box (no into_raw/from_raw of the outer; 3 `unsafe` removed); `INotifyWatchdir::new` returns `Leaked<INotifyWatchdir>` and `create` boxes that (libevent keeps a pointer into the leaked allocation, which never moves).
- Rust-only trait method `Watchdir::base_mut` (watchdir.006) replaces the `repr(C)` layout cast in `tests/watchdir_test.rs::base_watchdir_of`.
- BUG-36 follow-up: ONE function remains, `tr_sys_dir_get_files_checked(folder, test) -> Result<Vec<Vec<u8>>, tr_error>` (file.rs, file.102; the `//|` mirror lines stay on it; internal `tr_sys_dir_get_files_impl`). The old Vec+error form is gone. Name kept `_checked` on COORD's instruction (session.rs untouched: it already called `_checked`). `watchdir.rs` `scan` uses it; makemeta/blocklist already did. `tests/bug36_regress.rs` test adapted to the one API (same assertions).
- Behaviour note for DEV rows: watchdir `scan` on a listing error no longer processes the files found before the error (upstream does); the warning is unchanged.

## Not done (left, with reason)
- Full `StackBuffer { buf, begin, end }` rewrite and `u8` slice API for tr_buffer (`to_buf`, `add`, `starts_with`): callers in peer_msgs/webseed/tests; too wide for KISS. DISKIO-B13 stays open.
- `file_posix` read/write over slices, `tr_sys_dir_read_name -> Option<&CStr>` tied to `&mut Dir`: callers in torrent_files.rs, test_fixtures.rs, file_test.rs (not on my list).
- `inout` with `&mut tr_session`: needs callers in cache.rs/torrent.rs (off limits).

## Tests (tests/bug38_regress.rs, registered in tests/mod.rs)
- `bug38_short_name_read_message_uses_expected_length`: before: does not compile on parent (helper absent; the inotify path cannot produce a short read through an entry point); after: ok.
- `bug38_stackbuffer_compaction_keeps_content`: content check of forced compaction; behaviourally correct on the parent too (B12 and B14 are UB-in-form, visible only under Miri), after: ok.
- Existing `watchdir_test` (generic and native, mock timer maker) pass after the re-box change.
Logs: ci-logs/gr-TB17-BUG-38-before.log, ci-logs/gr-TB17-BUG-38-after.log (after also: buffer_test, watchdir_test, file_test, bug36, makemeta, blocklist, peer_io, handshake, peer_msgs, announcer_udp: all pass).

## Checks
clippy -D warnings clean, fmt clean, line-check OK on all changed mirrored files. unsafe count (grep -c unsafe) parent/branch: file 2/2 tr_buffer 18/17 watchdir 1/1 watchdir_base 3/1 watchdir_generic 5/4 watchdir_inotify 22/21.
