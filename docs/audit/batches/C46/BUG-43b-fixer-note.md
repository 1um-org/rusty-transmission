# BUG-43b rest (C46-L, D-5220): fixer note

Changes (crates/libtransmission/src):
- announcer.rs: trait `tr_announcer_udp__Mediator::sendto(&mut self, buf: &[u8], addr: &libc::sockaddr_storage)`; trait `tr_announcer_udp::handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool`. Each has a `compile_fail` doctest (old raw-pointer form) and a compiling sibling doctest (new form).
- announcer_udp.rs: `tau_tracker::sendto` passes `buf` and the stored `sockaddr_storage` straight to the mediator (no pointer cast, the stored socklen_t is unused: the udp core derives the length from the family, as it did before through `sockaddr_to_storage`). `tr_announcer_udp_impl::handle_message` takes the slice and the storage; `fromlen` is checked: the sender address counts only when `fromlen` covers the sockaddr its family needs (no raw `from_sockaddr`, two unsafe blocks gone). It stays `unsafe fn` only for the raw receiver `this`.
- session.rs: `tr_session__AnnouncerUdpMediator::sendto` is a safe fn over `&[u8]`/`&sockaddr_storage` (one unsafe block for `session_`); the trait impl lost `#[allow(clippy::not_unsafe_ptr_arg_deref)]`.
- tr_udp.rs: caller passes `&buf[..n_read]` and `&from`.
- tests/announcer_udp_test.rs: MockMediator::sendto, `Sent::new__2`, `sendError`, `sendConnectionResponse`, SharedAnnouncer::handle_message and all call sites adapted (from_ptr kept only for `waitForAnnouncerToSendMessage`); announcer_udp.rs unit mocks adapted.
- tools/difftest, daemon, utils: no use of these traits (build checked).

Tests: announcer_udp.rs `bug43b_tests::bug43b_tracker_sendto_takes_a_slice` now also asserts the destination family/port reaches the mediator; doctests as above; announcer_udp_test (whole file), lib tests, doctests: see ci-logs/gr-C46-BUG-43b-after.log. Before log: ci-logs/gr-C46-BUG-43b-before.log (the base cannot compile the new-form doctests; no separate base run, shared worktree).

Behaviour: same bytes on the wire. Only difference: handle_message with a `fromlen` shorter than the family's sockaddr now yields no socket address (upstream ignored fromlen).

Unsafe (count-unsafe): TOTAL 3559 -> 3541. session.rs 468 -> 466; announcer_udp.rs 143 -> 139; tests/announcer_udp_test.rs 46 -> 34; announcer.rs 225, tr_udp.rs 13 unchanged.

Deferred: none. Suggested rows: DEV for the handle_message fromlen check and the trait signatures (announcer.sendto/handle_message), UPSTREAM_BUGS DHT-UDP-B4/B9 fixed.

## Regression evidence (GR completion)
- New runtime test `tests/announcer_udp_test.rs::bug43b_handle_message_drops_a_sender_whose_fromlen_is_too_short`: a valid connection response is refused with `fromlen` 0, 2 and `sizeof(sockaddr_in)-1` and accepted with the real `fromlen`.
- Before (ci-logs/gr-C46-BUG-43b-before.log, parent d68f2f47 code files; new doctests re-added to the parent announcer.rs): the 2 compile_fail doctests FAIL (the raw form compiles), the 2 sibling new-form doctests FAIL (E0061). The new test file cannot compile against the old signatures; the same test adapted to the old signature (old announcer_udp_test.rs + adapted copy) FAILS on the parent ("fromlen 0 should drop the sender": upstream ignored fromlen).
- After (ci-logs/gr-C46-BUG-43b-after.log): doctests 10/10 ok, announcer_udp lib tests 19/19 ok incl. the new test.
- Suggested DEV row: `announcer_udp.NNN` (id to be assigned): `tr_announcer_udp_impl::handle_message` takes the sender's address only when `fromlen` >= the sockaddr size of its family (AF_INET: sockaddr_in, AF_INET6: sockaddr_in6, other: never); upstream ignored `fromlen`. Anchor `[deviation: announcer_udp.NNN]` at the `family_len` line; regression: the test above.
