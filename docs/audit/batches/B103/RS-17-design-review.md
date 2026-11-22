# RS-17 design review (103-V1, opus) of 3a751201 — ACCEPT WITH CHANGES. Binding for fixers.

Must-fix:
1. move_test.rs:172/289 (completeness `Arc::from_raw` after unregister): `setTorrentCompletenessCallback` (session.rs:2599) is a plain field write from the test thread; a callback already running on the session thread may still hold the old pointer -> UB-move_test-202 returns. Do the unregister plus `from_raw` inside a synchronous `run_in_session_thread` round trip so no callback can still run; update the :164 comment ("a late callback never dangles") accordingly.
2. test_fixtures.rs zeroTorrentInit chunked write: assert `n > 0` (no endless loop). Tag the new loop `[deviation: test_fixtures.0NN]` + DEVIATIONS.md row (the `//|` lines then have no 1:1 Rust under them); update deviation 014's "written byte by byte" text. BUG-63 mtime block untouched; file bytes identical.
3. BUG-06 (rw15f :167/:169, cache_session_thread :285 `fd as _`): OwnedFd becomes the raw fd only via `.into_raw_fd()`, NEVER `.as_raw_fd()` (tr_peer_socket closes it with tr_net_close_socket, incl. rw15f duplicate-rejection path -> double close otherwise).

Should-fix:
- Design text: move_test leak objects are the data Box and its `done` Arc (not "data, with its buf").
- move_test incompleteDir: free with `drop(Box::from_raw)` inside the block after the while loop; derive every access incl. `done_flag` (today `&data.done` :228) from `data_p`.
- P4 timer_test: helper return type matches the bound `set_callback` needs (Fn/FnMut).
- P3: check each of the 25 bodies' ends and element type.
- P5: low value (-24 lines/file; 3 `//|` constexpr lines bare in each of 8 ported bodies): allowed, optional.
- +2 unsafe in move_test accepted (P2 net -13); no static alternative (TEST_P instances run in parallel).
- After fix bug40_regress should be ASan rc=0 `clean`.
Out of scope (COORD homes them): rw18_regress harness-test:14, peer_io/rw31c_peer_io 136 leaks; remote.rs get_status_string (production, RW-24).
