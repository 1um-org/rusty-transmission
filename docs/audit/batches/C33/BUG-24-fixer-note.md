# C33 BUG-24 fixer note (ANNOUNCER-B7..B12, MIRI-M-02)

## Changes
- B7 `announcer.rs` (onAnnounceDone): `tracker_lacks_scrape_info` is read right after `tier.currentTracker()`, before any publish call; the later `(*tracker).scrape_info` read is gone.
- B9 `announcer.rs`: `tr_announcer_impl::new` is `unsafe fn` returning `NonNull<Self>` (the one `Box::into_raw` root the upkeep timer also captured, no `Box::from_raw` re-box). New `tr_announcer_root { inner: NonNull }` implements `tr_announcer`, forwards through the raw root and frees it in `Drop`; `<dyn tr_announcer>::create` returns `Box<tr_announcer_root>`; `session.announcer_` type unchanged.
- B8 step 1 `announcer.rs`: `unsafe fn` + `# Safety`: `tr_announcer_impl::new`, `tr_tier::new`, `tr_torrent_announcer::new`, `addTorrent`, `startTorrent`, `stopTorrent`, `removeTorrent`, `resetTorrent` (inherent and the `tr_announcer` trait methods), `tr_announcerManualAnnounce/TorrentCompleted/ChangeMyPort/AddBytes/CanManualAnnounce/TrackerCount/Tracker`, `compareAnnounceTiers`, `scrapeAndAnnounceMore`. `announcer_http.rs` funnels `announce_data_mut`, `scrape_data_mut`, `session_ref` are `unsafe fn` (22 call-site hunks, each `unsafe { .. }` with SAFETY line). `announce_list::set(&[&CStr], &[tier])` (n = shorter slice). Call-site hunks: `torrent.rs` (6), `tests/announcer_test.rs` (2), `tests/announce_list_test.rs` (set calls, `Urls` as `&CStr`).
- B10 `announcer.rs`/`announcer_udp.rs`/`session.rs`: `tr_announcer_udp__Resolver = Arc<dyn Fn(..) + Send + Sync>`; new provided trait method `tr_announcer_udp__Mediator::dns_resolver() -> Option<..>` (default `None`); `create` calls it once; `tau_tracker` holds it; the DNS thread then runs on owned inputs (`host_lookup.to_vec()`, port, `authority.to_vec()`) and never touches tracker or mediator. The session mediator returns `Some(tr_announcer_udp__Mediator__dns_lookup)`. `shim::SendPtr` stays only for the `None` path (see DEFERRED).
- MIRI-M-02 `announcer_udp.rs`: `tau_tracker::new` takes the raw `*mut` mediator (no `&mut *self.mediator_`).

## Tests
`cargo test -p libtransmission --lib bug24`: `announce_list::bug24_tests::bug24_set_takes_slices_and_stops_at_the_shorter_one`, `announcer_udp::bug24_tests::bug24_dns_lookup_runs_on_the_resolver_not_the_mediator` (mediator `dns_lookup` panics; connect request still sent). Doctests `compile_fail,E0133`: `tr_announcerAddBytes`, `tr_announcerTrackerCount`.
Before (`ci-logs/gr-C33-BUG-24-before.log`): lib tests do not compile before (the new API: `set` slice signature, `dns_resolver`/`tr_announcer_udp__Resolver`); both doctests FAILED ("compiled successfully, but marked compile_fail"). After (`gr-C33-BUG-24-after.log`): all pass; module filters announce_list 34, announcer_udp 14, announcer 29, announcer_http 0, doctests 2: 0 failed.
B7, B9 and the aliasing half of B10/MIRI-M-02 are Stacked-Borrows defects: no runtime test can fail before; they are covered by the compile-level tests above and need `scripts/miri.sh` (not run here).

## DEFERRED
- `tests/announcer_udp_test.rs:526-538` (B11 `sendError` arr/`to_buf`), `:756-1153` (B12 `Rc<RefCell>` announcer, MIRI-M-02 fixture side): forbidden file.
- B10 for the test mock: `tests/announcer_udp_test.rs:209` mock overrides `dns_lookup` and returns no `dns_resolver`, so its lookup still runs through the mediator pointer (the `None` path); it must implement `dns_resolver` instead for the alias to disappear there. `AssertSend` removal only possible then (`SendPtr` remains for the `None` path).
- `rpcimpl.rs:1609` calls `tr_announcerNextManualAnnounce` (BUG-44 file): that fn stays safe; `tests/announcer_test.rs:504,509` unchanged.
- `peer_mgr.rs`: no hunk needed (its `tr_announcerAddBytes` calls already sit in `unsafe`).

## Unsafe counts (`scripts/count-unsafe.sh`, `unsafe` keywords, before -> after)
announce_list 5->4, announcer 189->225, announcer_http 11->31, announcer_udp 120->123, session 333->333, torrent 329->335, tests/announce_list_test 26->26, tests/announcer_test 2->4. TOTAL 3578 -> 3644 (+66). Justification: step 1 of B8 moves the `unsafe` from inside safe fns to `unsafe fn` declarations (+~22 keywords, no new operation) and to call-site blocks (+22 http, +7 torrent/tests); every one has a SAFETY line. Step 2 (RW-20/RW-21) removes them. No new unsafe operation.

## Suggested rows
- DEV announce_list.NNN (anchor comment at `announce_list.rs` `set`, plain comment, no `[deviation:]` anchor placed): `set(&[&CStr], &[tier])` replaces `(urls*, tiers*, n)`; n = shorter slice. LEDGER: ANNOUNCER-B8 step 1 done except rpcimpl.rs:1609.
- DEV announcer.NNN: `dns_resolver` provided method, `tr_announcer_root` handle (Rust-only; `[gap:]` comments placed). LEDGER: ANNOUNCER-B7, B9, MIRI-M-02 fixed; B10 production fixed, mock path DEFERRED; B11, B12 DEFERRED.
