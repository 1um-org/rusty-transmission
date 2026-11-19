# RW-20 rest (B65 fixer AN, k=1)

Base 07a54259. Files: announcer.rs, torrent.rs (field + 4 announcer call lines), session.rs (line 7514 only), tests/announcer_test.rs (bug23 helper + stop-flush call shapes), tests/rw20b_regress.rs + tests/mod.rs (one mod line). `//|`/`//@` diff empty; announcer.rs NOT declared rewritten; no `[deviation]` tag removed.

## Done
1. Id-keyed state: `tr_announcer_impl.torrents_: HashMap<tr_torrent_id_t, Box<tr_torrent_announcer>>`. `tr_torrent.torrent_announcer` (field and its init) is gone. `torrent_announcer_of` is now the id lookup (session -> announcer root via new trait method `impl_ptr` -> map); new `torrent_announcer_mut_of/_ptr`. The `&mut self` methods (startTorrent/stopTorrent/removeTorrent/resetTorrent) use `self.torrents_` directly (no second path to the announcer). `tr_tier.tor: *mut tr_torrent` is replaced by `tor_id` + `session`; `tier.torrent()` finds the torrent by id (`torrent_ptr`).
2. `addTorrent/resetTorrent/removeTorrent` are safe fns taking `&tr_torrent` (trait and inherent); addTorrent returns nothing. `tr_tier::new`, `tr_torrent_announcer::new` safe, take `&tr_torrent`.
4. multiscrape, tierAnnounce, scrapeAndAnnounceMore, the sort and compareAnnounceTiers walk `(tor_id, tier index)` keys (`TierKey`, `tier_at/tier_ref`); `compareAnnounceTiers` is a safe fn on `&tr_tier`.
Tests: bug23 helpers look the announcer up by id; `rw20_stop_flush_at_shutdown` calls `removeTorrent(torr(tor))` / `addTorrent(torr(tor), None)` (same assertions). New seam: cfg(test) scrape sink (`announce_test_sink::install_scrape`), test-only.

## Not done (item 3), why
announce/scrape/flushCloseMessages/upkeep/startShutdown/onAnnounceDone/onScrapeDone keep the raw `*mut tr_announcer_impl` receiver. The UDP transport can answer synchronously (`tau_tracker::upkeep` timeouts and failures call the stored response callbacks, which call onAnnounceDone/onScrapeDone), and onAnnounceDone/onScrapeDone dispatch torrent callbacks that re-enter the announcer (manual announce, removeTorrent). An `&mut self` receiver would be a live protected `&mut` across those re-entries. Safe `&mut self` there needs the deferred transport-callback redesign (transport completion queued and drained after the call returns); that changes timing, so left. Home: later unit (RW-21 UDP / announcer R2 tick design).

## Behaviour
- compareAnnounceTiers tie-break (all four keys equal): no behaviour change, no DEV row. `tr_compare_3way<T: PartialOrd>(&T,&T)` on the old `*const tr_tier` parameters already compared the tier addresses; the new code compares the same `Box<tr_tier>` addresses, the cast now goes through `&tr_tier`. (Review 1 item 1 corrected the earlier claim.)
- tierAnnounce/onScrapeDone: a tier or torrent entry that disappeared before use is skipped (was a dangling pointer use).
- `tr_announcerNextManualAnnounce`/CanManualAnnounce/TrackerCount/Tracker still `expect` an announcer for the torrent (as before; now also panics after removeTorrent instead of null-deref).

## Unsafe (scripts/count-unsafe.sh)
announcer.rs 102 -> 82 (-20); torrent.rs 170 -> 170; session.rs 460 -> 460; tests/announcer_test.rs 5 -> 5; tests/rw20b_regress.rs 0 -> 2; total 2065 -> 2045 (this tree's base count; ci-B64r log says 2063). Removed (not moved): `unsafe fn` of add/reset/remove x3 (trait, inherent, root), raw `torrent_announcer` field reads/writes (Box::from_raw/into_raw round trips in remove/reset/add, `getTier`, scrape, upkeep walk, for_each_tier_mut, dispatch), `tier.tor` derefs, compareAnnounceTiers `unsafe fn`/two derefs, the raw `*mut tr_tier` derefs in the walks. Added: `announcer_impl_of`, `torrent_announcer_of/_mut_of/_ptr` (4, concentrated), `tier.torrent_ptr` 1, a few `&*announcer` shared views in the walk (3). Moved into macros/helpers: 0 beyond those concentrated helpers (they replace many per-site reads: counted as removed net). No new crate.

## Tests (docker dev image, Linux)
- before (unchanged code + scrape seam): `ci-logs/gr-B65-RW20-before.log` rw20b 3 passed; after: `ci-logs/gr-B65-RW20-after.log` 3 passed.
- `cargo test -p libtransmission --lib announce`: 89 passed, 1 ignored; `announcer` 46 passed; `bug40` 6; `phase6_announcer` 6; `--doc announcer` 10; (`ci-logs/test-B65-RW20.log`, `test-B65-RW20-announcer.log`).
- `cargo check --workspace --all-targets`, `clippy -D warnings`, `fmt --check` clean (`ci-logs/*-B65-RW20.log`). Not run: Miri, devcheck, GS/GRPC (COORD gates).

## Review round 1 (fix1)
- Item 1: comment and Behaviour text above corrected (no behaviour change).
- Item 2: `torrent_announcer_mut_of` (safe fn, `&mut` from `&`) removed; `for_each_tier_mut` (its only caller) takes `torrent_announcer_ptr` and has one `unsafe { &mut *ta }` with a SAFETY comment. Unsafe sites in announcer.rs: 82 before, 82 after (one fn body unsafe moved from helper into the walk).
- Item a: `tier.torrent()` now `.as_ref().expect("torrent of tier")` on `torrent_ptr()`, a failed lookup panics instead of UB.
- Item b: tests/rw20b_regress.rs re-fetches `rw20b_announcer(tor)` after each `tr_announcerNextManualAnnounce` call; the manual-announce check asserts directly `EXPECT_EQ!(torr(tor).is_running(), can)`, where `can = tr_announcerCanManualAnnounce`: it equals the torrent's running state because tier 1 is running with manualAnnounceAllowedAt 4242 (in the past) (strengthening only).
- Leave (not done): item 3 raw receivers (sound reason in "Not done" above; possible later step: `startShutdown`/`flushCloseMessages` `&mut self` if UDP announce only queues); item d, tierAnnounce key reused after a resetTorrent between collect and use (rare; was UB, now an assert at worst).
