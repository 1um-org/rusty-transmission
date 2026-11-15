# RF5d-2 applied (D-115 (a) aliasing, (i) locators)

No `//|` or `//@` line, test or assertion changed. Form: D-081 raw receiver `this: *mut tr_session`, fields through `(*this)` place expressions, SAFETY line per unsafe naming the re-entry path.

## Sites (session.rs unless stated)
- (a1) `fetch` :3072 (raw receiver, DEV session.100 rewritten). Callers: IPCacheMediator::fetch (:~776), `tr_sessionFetch` (:~4400), announcer_http.rs `tr_tracker_http_announce`/`scrape` (params now `*mut tr_session`, the two casts gone; announcer.rs two callers drop `as *const`), webseed.rs:1245. DEV announcer_http.501 WITHDRAWN + CORRECTION.
- (a1) `rpcNotify` :2908, `onIdleLimitHit` :2461, `onRatioLimitHit`, `onMetadataCompleted`, `onTorrentCompletenessChanged` :2563 (raw receiver; torrent.rs callers 3789, 3811, 4908, 6390 updated). DEV session.553.
- (a1) `on_now_timer` :4863 (`alt_speeds_`, `now_timer_` by place), `on_queue_timer` :5031, `on_save_timer` :5086 (snapshot loop, DEV session.554), `onAdvertisedPeerPortChanged` :5834; timer closures in the constructor and `PortForwardingMediator::on_port_forwarded` call `tr_session::..(ptr)`. DEV session.553.
- (a2) `setSettings__2` :5208 (raw `this` derived once after the swap/refresh; `self` unused afterwards), `setDefaultTrackers` :7071 (derived before the snapshot and `announcer_->resetTorrent`), `verify_add` :7793 (raw worker pointer). `maybe_add_dht_node` unchanged: `tr_dht::maybe_add_node` only calls `api().ping_node`, no session re-entry.
- (a3) constructor :8126: `announcer_udp_` reached via `addr_of_mut!` field place; the `&mut dyn` given to `tr_announcer::create` points at the boxed object, not the field.
- (a4) R5d-4 C1: eight mediator sites (`torrents_allowing_dht`, `torrent_info_hash`, `add_pex`, `store_filename`, LpdMediator `onPeerFound`/`torrents`/`setNextAnnounceTime`, `WebMediator::clamp`) have SAFETY notes naming the D-106(a) re-entry class.

## DEV
session.100 rewritten, 553 and 554 new (next free 555), announcer_http.501 withdrawn. (i): `regen.py` re-derived every non-withdrawn session/announcer_http locator from its tag line (session.100/101 now src paths); devcheck `session rpc_server announcer_http`: 0 mismatches for these modules (only session_id.005, an untagged row of module session_id, matches the `session` prefix; pre-existing, out of scope).

## Phase 4 Miri list additions
`fetch` callers (web_ place); `rpcNotify`, the four `on*Hit/Completed/Completeness` callbacks; `on_now_timer` (`alt_speeds_.check_scheduler` re-enters through the alt-speed mediator), `on_queue_timer`, `on_save_timer`, `onAdvertisedPeerPortChanged` (and PortForwardingMediator::on_port_forwarded path); `setSettings__2` (ip_cache_ update_addr, setDefaultTrackers, SetPortForwardingEnabled, `tr_udp_core::new(&mut *this)`, lpd/dht create); `setDefaultTrackers`; `verify_add`; constructor `announcer_udp_` create; the 8 mediator `torrents()` sites (a4).

## Evidence
line-check OK (session, announcer_http, announcer, torrent, webseed). fmt clean. CI PASSED (ci-logs/ci-run-p2w5-RF5d-2.log); cargo test 571/0/9; count-unsafe total 3356/3349.
