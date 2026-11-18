# UNS-13c rest (B31-PM) fixer note

## Changed
- peer_msgs.rs: block write calls `write_block_in(&session.torrents_, ..)`; the block read calls `read_block_slice(&session.torrents_, tor, loc, &mut buf[..req.length])`; the sent piece data is `&buf[..req.length]` (the unsafe `slice_from_raw_parts` is gone).
- webseed.rs: `write_block_in(&(*session).torrents_, ..)`.
- cache.rs: raw `write_block` and `Cache::read_block` removed. The stored `torrents_: *mut tr_torrents` field is dropped too: nothing read it any more. `Cache::new(&mut tr_torrents, ..)` keeps its signature (the parameter is now `_torrents`), so session.rs:8265 is untouched and no `#[allow]` was needed. Compile_fail doctests on `write_block_in` show the raw entry points are gone.
- tests/move_test.rs: it already called `write_block_in` (the C26 conversion); only a `//|` comment mentions the raw name. Nothing to move.
- tests/test_fixtures.rs: safe accessors `torr`, `torr_mut`, `tor_stat`, `tor_file_name`, `c_sv` and `SessionTest::session()/session_mut()`, one unsafe each, shared by the tests (rename_test's two local accessors moved here).
- tests: move_test, rename_test, remove_test use the accessors; watchdir_test callbacks capture `Rc<Cell<bool>>` / `Rc<RefCell<Vec|BTreeSet>>` instead of raw pointers. Same assertions. copy_test already had 0 unsafe.

## Evidence
- GR (type-level): `cache::Cache::write_block_in (line 436/440) - compile fail` doctests. Before (ci-logs/gr-B31-UNS-13c-before.log, base cache.rs with the doctests added): both FAILED (the raw entry points still compiled), 1 passed. After (ci-logs/gr-B31-UNS-13c-after.log): all 3 ok.
- Lib filters after: cache 19, peer_msgs 17, webseed 1, move 27, rename 3, watchdir 6 (+2 ignored, as before), copy 12, remove 10, open_files 10, file_test 19, bug38 10: all pass. cargo check --workspace --all-targets, clippy -D warnings, fmt --check and line-check (peer_msgs, webseed, cache) clean.

## Unsafe (grep -c unsafe, base -> now)
cache.rs 9 -> 4; peer_msgs.rs 94 -> 92 (both units; this unit net 0: the read site needs two SAFETY blocks, the piece_data slice lost one); webseed.rs 92 -> 92; tests: test_fixtures 44 -> 52 (+8: the new accessors, which replace ~25 call-site unsafes); move_test 18 -> 12; rename_test 24 -> 7; watchdir_test 8 -> 4; remove_test 2 -> 0; copy_test 0.

## Behaviour changes / records
None in behaviour. DEV cache.004/cache.005 text: stored `torrents_` and the raw `write_block`/`read_block` are gone. UPSTREAM_BUGS: no.

## Remaining / DEFERRED
- Not done: move_test 12 (Arc::from_raw refcount, session-thread callback pointers, read_volatile), rename_test 7 (ctor `&mut *ctor`, resume helper, Arc::from_raw), watchdir_test 4 (event_base FFI), file_test and open_files_test unchanged (no accessor fits them; file_test C-string/FFI helpers need `&CStr` signatures).
- The `Cache::new(&mut tr_torrents, ..)` parameter is now unused: dropping it needs session.rs:8265 (track C). DEFERRED: session.rs:8265 pass nothing, then remove `_torrents`.
