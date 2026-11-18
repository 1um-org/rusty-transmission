# BUG-43b rest: tr_announcer_udp__Mediator::sendto (A39-UDP)

DEFERRED: session.rs:289 (impl `tr_session__AnnouncerUdpMediator::sendto`, trait impl at session.rs:328) and announcer.rs:~303 (trait `tr_announcer_udp__Mediator::sendto` declaration).
The trait lives in announcer.rs (not in the UDP PART) and its only production impl is in session.rs (forbidden). Changing the raw signature to `(&mut self, &[u8], &sockaddr_storage)` breaks session.rs, so the trait, the mock impl (tests/announcer_udp_test.rs) and tau_tracker::sendto's call (announcer_udp.rs:773) are left unchanged. No parallel API added. When session.rs is free: change trait + impl + the three in-crate mock impls (announcer_udp_test.rs MockMediator, announcer_udp.rs bug24/43b/25 test mediators) in one step.
