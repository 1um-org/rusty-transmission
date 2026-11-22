# RS-17 P1 note (fixer 103-F1), branch B103-17-P1, edit-only (not compiled or run here)

Sites changed
- test_fixtures.rs zeroTorrentInit: byte-wise write loop replaced by one buffer + chunked write loop (`n > 0` asserted, short-write safe); tagged `[deviation: test_fixtures.018]`; the 014 comment text updated. BUG-63 mtime block untouched. New helper `peer_socket_pair() -> (UnixStream, OwnedFd)` appended at the file end.
- BUG-06 sites (OwnedFd, `.into_raw_fd()` only on the argument of `tr_peer_socket::new__2`, never `.as_raw_fd()`): rw15b_regress `Remote::connect`, rw15c_regress (the silent-connection block), rw15f_regress `raw_pair` (now returns `(Remote, OwnedFd)`; both callers convert at the `new__2` calls, so the duplicate-rejection path has a single owner), cache_session_thread_test bug93 (`fd.into_raw_fd() as _`), peer_msgs_test `bug04_feed_with`.
- DEVIATIONS.md: new row test_fixtures.018; row 014 text updated.

Unsafe (`grep -c unsafe`, before -> after): test_fixtures 14->14, rw15b 5->5, rw15c 2->2, rw15f 9->9, cache_session_thread_test 24->24, peer_msgs_test 35->35.

Checks done without cargo: the `//|` line sequence of every file is identical to the base (diff of `grep '//|'`). line-check binary not built (needs cargo).

Left inline: none. peer_msgs_test:45-47 (`peer_end` into_raw_fd, a different shape) and rs03/rw31c sites are out of scope.
Needs the runner: compile, the P1 test groups, and a before/after `cmp` of the fixture files.
