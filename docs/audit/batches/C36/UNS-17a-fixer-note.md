# UNS-17a fixer note (C36): DHT/LPD/UDP local unsafe removal

Base `port` b48a2efc, branch C36-UNS17a. Behaviour unchanged (the one visible difference: the real `dht_nodes` now also receives a `cached` out-pointer; upstream passed nullptr and ignored it).

## Changes
- New `sys_net.rs` (+ `pub mod sys_net;` in lib.rs): the safe wrappers that were duplicated in `tr_udp.rs` and `tr_lpd.rs` (`sys_socket`, `sys_setsockopt<T: CPlain>`, `sys_getsockopt_int`, `sys_bind`, `sys_recvfrom`, `sys_make_listen_socket_reuseable`, `sys_make_socket_nonblocking`, `sys_event_add`, `strerror_sv`, `address_of_storage`) and the `CPlain::zeroed()` trait (now also for the libdht `sockaddr_in/in6` and `libc::addrinfo`). The two `tr_udp.rs`/`tr_lpd.rs` copies are deleted; only the file-specific `sys_sendto` (raw `to`/generic `T`), `copy_sockaddr`, `torrent_info_hash_str` stay. DEV rows tr_udp.115 and tr_lpd.203 now point at sys_net.rs.
- `tr_dht.rs`: `save_state` builds the compact v4/v6 node strings with `Vec::extend_from_slice` over `&sins[..num]` (18 unsafe blocks gone; one `in6_addr_bytes` helper holds the single unsafe for the bindgen union). `mem::zeroed` sites (`maybe_add_node` x2, `sins4/6`, `addrinfo` hints) use `CPlain::zeroed()`. `tr_dht__API::nodes` is now a safe `fn nodes(&mut self, af) -> tr_dht__NodeCounts` (struct of good/dubious/cached/incoming; DEV tr_dht.030). `dht_hash` views its output once as a slice (DEV tr_dht.031).
- `tr_udp.rs`: `from` and `sockaddr_to_storage` use `CPlain::zeroed()`. `tr_utp.rs`: `utp_on_accept` uses `CPlain::zeroed()` and `address_of_storage`.
- Tests: `dht_test.rs` mock `nodes` returns the counts struct (4 unsafe + 1 unsafe fn gone; DEV dht_test.014). `lpd_test.rs`: one `session_event_base` helper replaces seven `unsafe { (*this.session_).event_base() }`. No test removed or weakened.
- DEVIATIONS.md: rows tr_dht.030, tr_dht.031, dht_test.014 added; tr_udp.115, tr_lpd.203 retargeted.

## DEFERRED / not done
- DEFERRED: timer_ev.rs:194 and tests/timer_test.rs (track A).
- DEFERRED: `info_hash_str: *const [u8]` -> `[u8; 40]` (tr_lpd.rs:71, tests/lpd_test.rs:143,351,433): the struct is built in session.rs:4252-4260 (forbidden); `torrent_info_hash_str` and the three test derefs stay.
- DEFERRED: announcer_udp `sendto` Mediator trait (BUG-43b rest, session.rs); `tr_udp.rs` `sys_sendto` keeps its raw `to` pointer.
- Not done: one checked `&mut tr_session` per UDP/uTP callback (`tr_udp.rs event_callback`, `tr_utp.rs timer_callback`): the existing SAFETY text documents that `handle_message`/`utp` re-enter the session, so a long-lived `&mut` would be unsound until the session borrow work (D-106(a)) lands. `getaddrinfo` walk kept (`std::net::ToSocketAddrs` loses the gai error code/text the warning prints); only its `hints` zeroed is gone. Mediator derefs (`(*self.mediator_)`, B3) and self-pointer trampolines untouched (not in the listed scope). `tr_rand_buffer` raw form in tr_dht.rs:410 kept (the slice form would add an unsafe at the FFI callback).
- tr_dht.rs `unsafe fn` API methods (`get_nodes`, `periodic`, `ping_node`, ...) stay: FFI-required.

## Evidence
- `ci-logs/gr-C36-UNS-17a-before.log` / `-after.log`: `cargo test -p libtransmission --lib -- dht lpd udp utp`: 57 passed, 0 failed, 3 ignored, before and after.
- fmt clean; clippy `-D warnings` (libtransmission, all targets) clean; line-check OK on tr_dht, tr_udp, tr_lpd, tr_utp, dht_test, lpd_test; devcheck 0 findings (1743 rows).
- `scripts/count-unsafe.sh`: tr_dht 64 -> 45, tr_udp 24 -> 13, tr_lpd 22 -> 14, tr_utp 10 -> 9, dht_test 16 -> 11, lpd_test 11 -> 5, sys_net new 10 (moved wrappers, deduplicated), lib.rs 0. TOTAL 3604 -> 3564 (-40). No pre-existing module grew.

## Follow-up: difftest caller
- tools/difftest/src/lib_dht.rs: MockDht::nodes moved to the new safe `fn nodes(&mut self, af) -> tr_dht__NodeCounts` (all zeros, as before); workspace --all-targets build and clippy -D warnings clean, difftest lib_regress dht test and module tests pass. Unsafe in that file -1 block.
