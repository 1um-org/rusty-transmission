# UNS-17a rest: fixer note (B79, worker B79-5): NO CODE CHANGE, needs a ruling

Ask: `tau_tracker::sendto` (announcer_udp.rs:787 `unsafe { (*self.mediator_).sendto(buf, ss) }`) without a raw mediator pointer,
without moving the unsafe into a helper or macro (D-685), datagrams and order unchanged. Paths under `crates/libtransmission/src/`.

## Why no change was made

Every mediator deref in announcer_udp.rs: 787 (tracker sendto), 1613 (impl `announce_ip`); the pointer is created at 735/748
(`tau_tracker::new`, transmute), 1393/1396 (impl `new`), 1762 (`create`, transmute) and handed down at ~1661
(`get_tracker_from_url`). The mediator is the session's field `announcer_udp_mediator_` (session.rs:3682, set at 8324), passed
as `&mut dyn Mediator` to `<dyn tr_announcer_udp>::create` (announcer_udp.rs:1757; caller in session.rs, not my file).

Two safe shapes exist; neither is reachable in the allowed files without adding unsafe:
1. Per-call `&mut dyn Mediator` from the owner: the owner of the tracker is `tr_announcer_udp_impl`, which has only the same raw
   pointer (the trait methods `announce/scrape/upkeep/handle_message` take no mediator; changing them changes
   announcer.rs call sites for the udp announcer and session.rs, which the cell does not hold). Inside the allowed files the
   impl would deref the pointer once per entry (4 entries: announce 1408, scrape 1438, upkeep 1460, handle_message 1481), i.e.
   4 unsafe replace 1 (+ announce_ip 1613 stays): worse, and one shared accessor would be exactly the D-685 helper.
2. An owned shared handle (`Rc<RefCell<dyn Mediator>>` or the udp impl owning a `Box<dyn Mediator>`): changes `create`'s
   signature and the session's field (session.rs:3682, 8324), outside the cell's files.

## What a ruling would need

Either session.rs/announcer.rs call-site lines added to the cell (shape 2: `create(Box<dyn Mediator>)` or an `Rc<RefCell<_>>`
the session keeps a clone of; the tracker then needs no unsafe at 787, 1613, 1761-1764, 735-748, 1393), or the unit stays open.
Expected gain with shape 2: -6 to -7 production unsafe in announcer_udp.rs (787, 1613, 748, 1762, 1764 call, `new`s).

Test-change table (D-697): none. Unsafe count: unchanged (TOTAL 1855 after RW-20 task 1; announcer_udp.rs production 26).
