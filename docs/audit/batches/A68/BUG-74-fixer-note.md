# A68 BUG-74 fixer note

## Bug
`tr_peerIo::try_read` (peer_io.rs, after `can_read_wrapper`): `(*this).socket_.handle.utp().filter(|_| utp_io)` read the io's `socket_.handle` BEFORE testing `utp_io`. On the TCP path (event_read_cb holds no ref) the io can be freed inside `can_read_wrapper`, so that read is a heap-use-after-free (ASan: peer_io.rs:1614:55). Introduced by UNS-09a (3bf6728a), which replaced `socket_.handle.utp` (a union field) with the `utp()` accessor but kept the old `if (is_utp)` guard order only on the filter side. Present since A52; found by A63 ASan run (D-6940 item 1).

## Fix
`if utp_io { if let Some(utp) = (*this).socket_.handle.utp() { ... } }`: liveness (keep_alive held iff utp_io) is established before any read of `*this`. TCP path now touches nothing after `can_read_wrapper`, exactly as upstream peer-io.cc try_read. Behaviour otherwise unchanged. 1 file, +2/-1 lines.

## Upstream-inherited?
No. C++ `try_read` does `can_read_wrapper(n_read);` then returns `n_read` (no read of `this` after). The utp_read_drained after the pulse read is a Rust-port fix (p6-fix UB-peer_io-001) and the order bug was introduced by UNS-09a in that port-only code. Proposed DEV row: "peer_io.121 / p6-fix UB-peer_io-001: after can_read_wrapper in try_read, uTP-only utp_read_drained call; guarded by `utp_io` tested before any read of the possibly freed io (BUG-74). Upstream has no such call (upstream only calls utp_read_drained from utp_on_read)."

## Sibling audit (peer_io.rs, peer_socket.rs): read of `*this`/io after a callback that may free it
- try_read error branch: call_error_callback is last; locals only. OK.
- try_read can_read branch: the fixed site; only one with a post-callback read. FIXED.
- try_write: after call_error_callback / did_write_wrapper returns n_written (local). OK.
- did_write_wrapper: holds keep_alive (as upstream shared_from_this) across did_write_; later reads of outbuf_info_ safe from UAF. (Note, not UAF: if did_write_ calls close(), `outbuf_info_.front().unwrap()` after the callback panics on an empty deque; upstream has a dangling reference there. Pre-existing, no unit; mention for triage.)
- can_read_wrapper: keep_alive held for the whole loop; callback args evaluated before the call. OK. Lock guard is the session mutex, not the io. OK.
- call_error_callback: args (`this`, user_data_) evaluated before the call; nothing after. OK.
- event_read_cb / event_write_cb: try_read/try_write is the last statement. OK.
- flush / flush_outgoing_protocol_msgs: tail call of try_read/try_write; `self` unused after. OK.
- utp_on_read: keep_alive held across can_read_wrapper; after it only `args->socket` (libutp's socket) is used, not the io. OK.
- utp_on_error / utp_on_state_change / on_utp_error / on_utp_state_change: the callback or try_write/call_error_callback is the last use of the io (uTP callbacks hold no ref; upstream same). OK.
- utp_get_read_buffer_size: no callback. OK.
- close(): `&mut self`, no callbacks. OK.
- Drop / handle Drop (peer_socket.rs): no callbacks into the io (utp_set_userdata(null) before utp_close). OK.
- peer_socket.rs try_read/try_write/close: no callbacks, no io access. OK.
Result: one real site (the reported one); no other fixes.

## Regression test
Existing `p6_utp_drained_tests::SessionTest_p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read` (peer_io.rs) is the reproducer: it frees the io inside can_read_ on the TCP path. It CANNOT fail without ASan: the faulty read is a discriminant read whose result is discarded by `.filter(|_| false)`, so poisoned or stale bytes give the same observable outcome (None) and no state change. A custom GlobalAlloc cannot be added: the libtransmission lib test binary already has one `#[global_allocator]` (torrent.rs bug01 CountingAlloc) and only one is allowed; even a poisoning allocator would not change the outcome for the reason above. So the test is pinned under ASan: before = unfixed cf912ccc, `asan.sh test peer_io` -> ASAN-ERROR heap-use-after-free peer_io.rs:1614:55 (ci-logs/gr-A68-BUG74-before.log); after = clean (ci-logs/gr-A68-BUG74-asan-after.log). No new test added.

## Evidence
- ci-logs/gr-A68-BUG74-before.log: ASan, unfixed: heap-use-after-free at try_read peer_io.rs:1614:55, freed by can_read_wrapper.
- ci-logs/gr-A68-BUG74-after.log: `cargo test -p libtransmission --lib peer_io -- --test-threads=4` 3 passed (docker, non-ASan; also passes on unfixed code).
- ci-logs/gr-A68-BUG74-asan-after.log: `asan.sh test peer_io libtransmission-bins`: peer_io 3 passed, no ASAN-ERROR; only leak is ip_cache.rs:498 (BUG-75's). libtransmission-bins (non-lib): no ASAN-ERROR; 3 test failures unrelated to peer_io, none a sanitizer error: announcer_udp::bug25_tests::bug25_unspec_request_fails_only_when_no_other_family_is_up, tests::c30_tor_regress::SessionTest_c30Bug12CreateEmptyFilesLogsFailure, tests::port_forwarding_natpmp_test::natpmp_mock_gateway_transcript (container-environment asserts; other units' homes, not investigated). Non-lib leaks: harness/intentional-static/rust-project, as in A63 baselines.
- gr-A68-BUG74-peer_socket.log (4 passed), -fmt.log (rc 0), -clippy.log (clippy -p libtransmission --all-targets -D warnings rc 0).
- Line check `git diff cf912ccc | grep '^[-+] *//[|@]'`: empty.

## Unsafe (scripts/count-unsafe.sh, `unsafe` keywords)
peer_io.rs 45 -> 45; peer_socket.rs 2 -> 2. Removed 0, moved 0, added 0.
