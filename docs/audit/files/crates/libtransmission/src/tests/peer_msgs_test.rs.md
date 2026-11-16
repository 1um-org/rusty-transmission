# crates/libtransmission/src/tests/peer_msgs_test.rs
lines: 133 | unsafe: 7

## BUG?
- crates/libtransmission/src/tests/peer_msgs_test.rs:90-95 — the first frame is parsed without a minimum-length check, so a payload of length 0 or 1 makes `got[4]`, `got[5]` or `got[6..4 + len]` index out of range and panic instead of skipping the frame.
- crates/libtransmission/src/tests/peer_msgs_test.rs:84-86 — `r <= 0` treats a read error (r = -1, e.g. EINTR) the same as EOF and breaks silently, leaving `v` empty.
- crates/libtransmission/src/tests/peer_msgs_test.rs:75 — when the 10 s deadline expires the loop exits and returns an empty `v` with no assertion, so a timeout surfaces later as a value mismatch at :130 rather than as a timeout.

## UNSAFE
- crates/libtransmission/src/tests/peer_msgs_test.rs:41,78,84,118 — removable-with-refactor (std::os::unix::net::UnixStream::pair for the test end, with set_read_timeout and Read instead of raw poll/read/close; only the peer end needs into_raw_fd for tr_peer_socket) — raw libc calls on the test's own socket end need no FFI.
- crates/libtransmission/src/tests/peer_msgs_test.rs:50,110 — removable-with-refactor (pass run_in_session_thread a safe session handle instead of a raw `*mut tr_session` wrapped in AssertSend) — the unsafe exists only because the session pointer travels raw.
- crates/libtransmission/src/tests/peer_msgs_test.rs:58 — removable-with-refactor (build the socket, io and peer msgs from borrowed session and torrent references instead of raw `*mut` and the `(*session)` and `(*io.get())` derefs at :60-61) — the block exists only for the raw-pointer derefs.

## RUSTIFY
- crates/libtransmission/src/tests/peer_msgs_test.rs:41-118 — raw socketpair, poll, read and close calls; std UnixStream::pair removes them.
- crates/libtransmission/src/tests/peer_msgs_test.rs:72-105 — manual length-prefix framing with index arithmetic and a `break` loop; `read_exact` for the 4-byte prefix and then the payload expresses the same steps.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/peer_msgs_test.rs:50-66, 110-114 — captured values are passed twice, once through the closure's typed tuple parameter and once through the trailing args tuple; plain move captures remove the duplication.
- crates/libtransmission/src/tests/peer_msgs_test.rs:69,73,116 — the same 10-second timeout is repeated as a literal three times; one const would do.
- TEST-ONLY: crates/libtransmission/src/tests/peer_msgs_test.rs:38 ltep_handshake_v_via_socketpair — test helper with no production caller; not removed now.

## COMPLEXITY
- crates/libtransmission/src/tests/peer_msgs_test.rs:38 ltep_handshake_v_via_socketpair — about 5 branch points (while, three if) plus 4 asserts; nesting 3 (while, if, if).

## REWRITE?
no — the file is one helper and one placeholder; the raw-socket framing can be simplified locally without a rewrite.
