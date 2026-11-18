# A19 BUG-43b (DHT-UDP-B4, B8, B9, B11; A19 part)
Changed:
- `tr_udp.rs`: `sys_bind`/`sys_recvfrom` clamp the length to `size_of::<sockaddr_storage>()` (tr_udp.115, B4); new `event_add_or_close` used at both `sys_event_add` sites: a failed `event_add` or null `event_new` warns, frees the event and closes/resets the socket to TR_BAD_SOCKET (tr_udp.116, B9); `sendto` captures errno right after `set_errno(EAFNOSUPPORT)` and right after the failing `sys_sendto`, message built by `sendto_failed_message` (tr_udp.117, B8).
- `tr_lpd.rs`: same clamps in `sys_bind`/`sys_recvfrom` (tr_lpd.203, B4).
- `tr_utp.rs`: `utp_getpeername` result checked: warn "couldn't get peer name" and `utp_close` (tr_utp.010, B11); `timer_callback` is a typed `unsafe fn(*mut tr_session)` called from a `create__2` closure, the C-style void* path is gone (tr_utp.011, B4).
- `tr_dht.rs` + `tests/dht_test.rs`: `tr_dht__API` methods are `unsafe fn` with `# Safety` docs; the mock impl follows (tr_dht.026, B4).
Behaviour change: oversized lengths no longer reach the kernel; a socket whose event cannot be added is closed (callers see "no socket"); the sendto warning shows the true errno; a failed utp_getpeername closes the socket with a clearer log.
Tests (tr_udp::p6_u13_tests, tr_lpd::p6_u13_tests): `bug43b_sys_recvfrom_clamps_an_oversized_fromlen` and `bug43b_sys_bind_clamps_an_oversized_sslen` (both modules; fail before at runtime: "fromlen 4096 exceeds the storage", bind rc != 0), `bug43b_event_add_failure_closes_and_resets_the_socket` (B9), `bug43b_sendto_failed_message_names_the_given_errno` (B8). The last two cannot fail before: the helpers they call are new (a compile error is not evidence). B11 and the `tr_dht__API`/timer_callback signature changes: code review / compiler.
Logs: ci-logs/gr-A19-BUG-43b-before.log (4 FAILED), gr-A19-BUG-43b-after.log (module tests dht_test lpd_test timer_test p6_u13 tr_utp tr_udp: 46 passed, 0 failed). clippy -D warnings and fmt --check clean.
Unsafe counts (grep -c unsafe, before -> after): tr_udp 27 -> 27, tr_utp 10 -> 10, tr_lpd 25 -> 25, tr_dht 64 -> 64 (tests/dht_test.rs 12 -> 19: seven mock `unsafe fn` impls of the now-unsafe trait methods).
Deferred hunks (callers outside the allowed files):
- `tr_udp.rs:~578` `tr_udp_core::sendto(buf: *const c_void, .., to: *const sockaddr, ..)` -> `(&self, &[u8], &tr_socket_address)`: caller session.rs:292.
- `tr_dht.rs` `tr_dht::handle_message` (-> `&[u8], &sockaddr_storage, socklen_t`) and `mediator.add_pex` (-> `&[tr_pex]`): callers session.rs:427 and the session mediator.
- utils_ev.rs guard `new`/`reset` -> `unsafe fn` or NonNull: track C file.
- B3 (see BUG-43a.md).

## Session part (worker A19-SES, DHT-UDP-B4 signatures with session-side callers)
Changed: `tr_udp.rs` `tr_udp_core::sendto(&self, &[u8], &sockaddr_storage)`: the sockaddr length comes from the family, the `from_sockaddr` and `&*to` unsafe reads and the raw-slice unsafe are gone; new `pub unsafe fn sockaddr_to_storage(*const sockaddr, socklen_t)` copies a raw address (clamped to the storage size) for the callers that still get raw pointers (tr_udp.203). `tr_utp.rs` `utp_send_to(&tr_session, &[u8], &sockaddr_storage)`, built at the libutp callback (tr_utp.012). `session.rs` `AnnouncerUdpMediator::sendto` keeps its raw signature (announcer_udp.rs:768 unchanged) and converts inside (session.569). `tr_dht.rs`: `tr_dht::handle_message(&mut self, msg: &[u8], from: &sockaddr_storage, fromlen)` where `msg` is the datagram plus the NUL libdht requires (so the NUL read stays inside the slice); `tr_dht__Mediator__virtual::add_pex(.., &[tr_pex])`; `tr_udp.rs` caller passes `&buf[..=n_read]` and `&from` (tr_dht.027); `session.rs` `DhtMediator::add_pex` takes the slice and passes pointer and length on to `tr_peerMgrAddPex` (session.571).
Behaviour change: none for valid input; `sendto` ignores the caller's `tolen` and uses the family size (a shorter or longer length from a caller was never meaningful).
Test: `DhtTest_BUG43b_handleMessageTakesASlice` (new API, so no meaningful before; the existing tr_udp and dht tests cover the rest). Logs: see BUG-43a session part (gr-A19-BUG-43s-*.log).
Unsafe: tr_udp.rs 27->27, tr_utp.rs 10->10 (see the table in BUG-43a).
Deferred: `announcer_udp.rs` mediator trait `sendto` and `tau_tracker::sendto` (forbidden file); `utils_ev.rs` guard `unsafe fn`/NonNull (track C).
