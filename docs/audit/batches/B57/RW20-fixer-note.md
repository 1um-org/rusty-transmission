# RW-20 fixer note (B57, partial)

Base ae1ce980. Branch B57-RW20. Files: tests/announcer_test.rs, announcer.rs, DEVIATIONS.md.

## Done
- Four golden tests (`rw20_*`, tests/announcer_test.rs) pin, through a recording torrent callback and the `onAnnounceDone`/`onScrapeDone` entry points (no network): event order on announce success (ErrorClear, Warning, Peers v4, Peers v6, Counts) and without a warning; Error event only for a one-tracker list; tracker rotation and wrap-around on connect error, timeout and tracker error; per-tracker failure counts; `last_announce_str`/`last_scrape_str`; scrape result fields and the Counts event; the `tr_announcerTracker` view fields RPC reads (`host_and_port`, `tier`, `hasAnnounced`, `lastAnnounceResult`, counts, scrape result) and `tr_announcerNextManualAnnounce` (manualAnnounceTime). They pass on the base and after the change (4 of 4).
- `upkeep` takes the session lock via the safe `session_lock(&self)` (covered by DEV session.051; the separate row announcer.660 was dropped in the review fixes) instead of `tr_session::unique_lock(ptr)`.

## Not done (reasons)
- The safe-ownership rewrite itself (remove the `unsafe fn` markers, tier/torrent state keyed by ids, transport callbacks capturing ids, events dispatched after the borrow). It cannot keep the callers' API with a small change: `tr_tier.tor` and `tr_torrent.torrent_announcer` are raw pointers that torrent.rs, rpcimpl.rs and session.rs reach, the trait methods `addTorrent`..`removeTorrent` and `tr_announcerManualAnnounce` etc. are `unsafe fn` and their callers sit in `unsafe {}` blocks (making them safe would trip `unused_unsafe` in files outside this unit), and the `*mut Self` receivers exist for re-entry from the event callback. Doing it needs the torrent to hold an id instead of `*mut tr_torrent_announcer`, so it is a multi-file change; the module stays 1:1 (`//|` lines in order), not declared rewritten.
- Stop-flush-at-close golden test: `stops_` is private and the flush goes straight to the HTTP/UDP transports (real network); no mock transport exists in the announcer API. Left to the rewrite, which introduces the transport seam.

## Unsafe before -> after
announcer.rs 194 -> 194; announcer_common.rs 0 -> 0; tests/announcer_test.rs 4 -> 4; total unchanged (the raw `unique_lock` call became one safe call plus the existing session deref).

## Evidence
`cargo test -p libtransmission --lib announce -- --test-threads=4`: `test result: ok. 79 passed; 0 failed; 1 ignored`. `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` clean. devcheck (copy root, `announcer`): 0 findings.

## Step 2 (escalation options, fixer 2; head 6679c143)
Options done, in order, each followed by `cargo test -p libtransmission --lib announce -- --test-threads=4` (79 passed, 1 ignored; the four `rw20_*` goldens green every time):
- 1+2: `tr_announcerAddBytes/ManualAnnounce/TorrentCompleted/ChangeMyPort/CanManualAnnounce/TrackerCount/Tracker`, `torrentAddAnnounce`, and trait/impl `startTorrent/stopTorrent` take `&tr_torrent` and are safe fns. One private `for_each_tier_mut(&tr_torrent, f)` holds the single unsafe. Callers (line-level exception): torrent.rs 4346/4412 (`&*this`), 5365, 5391, 5421, 5754, 5767, 6502 lost their `unsafe {}`; peer_mgr.rs 2519/2938/3003 pass `&*tor`; tests/announcer_test.rs `rw20_view` lost its unsafe. Doctests on TrackerCount/AddBytes are now `compile_fail,E0308` (pass).
- 3: `tr_tier::new(&mut announcer, tor_in, &[&info])` is safe and builds a Box directly; `tr_torrent_announcer::new(&mut announcer, tor)` stays `unsafe fn` (derefs `tor`); `addTorrent` sets the callback before `into_raw`.
- 4: `tr_announcer_root::impl_mut` (one unsafe) serves start/stop. Net only -1: add/reset/remove still call `unsafe fn`, so their blocks stay.
- 6: `tr_tier::torrent(&self) -> &tr_torrent` (one unsafe) replaces 5 per-site derefs (buildLogName, scheduleNextScrape, compareAnnounceTiers x2, onAnnounceDone announce_list, tierAnnounce is_running). The two multiscrape `(*(*tier).tor)` reads are covered by option 7.
- 7: multiscrape first loop derives one `&mut tr_tier` per iteration (nothing re-enters there).
- 8: trackerView: `format_into_nul` over `clients::format_into` replaces the four `format_to_n(..).out = 0` (same bdecode and truncation).
- 9: `on_announce_error` / `on_scrape_error` read the retry interval via `currentTracker__2()` after `useNextTracker()` (`expect` in the announce path, where upstream dereferenced unchecked).
- 10: `NonNull::new(..).expect` instead of `new_unchecked`; the upkeep-timer blocks in `tr_announcer_impl::new` are merged (concentration into one block, not removal of unsafe; the -1 comes from elsewhere).
- 5: `resetTorrent` holds `older` as `Option<Box<_>>` and `newer` as a Box; `findTracker` returns `Option<(&tr_tier, &tr_tracker)>` (its only caller); the torrent field is written once at the end (nothing between reads it). `tor` stays raw (H2). Existing tests cover the callback move and tier-event merge (phase6_announcer_reset_*).
- 12: `removeTorrent` takes the announcer out of the torrent as an owned Box in one block (field nulled then, nothing reads it before upstream's null), iterates and drops it safely; `create_announce_request` takes `&tr_torrent` (its `tierAnnounce` caller now passes `&*tor` instead of `&mut *tor`).
Not done: 11 (fusing publish with the tier re-derive): the publish helpers are `unsafe fn`s, so a fused helper needs a closure with its own unsafe block; no net removal, only an unbounded-lifetime reference. Skipped, no behaviour risk taken.
All signatures stay raw receivers where H1-H4 say (add/reset/remove `*mut tr_torrent`; announce/scrape/flushCloseMessages/upkeep raw). No `unsafe fn` body relies on the crate-wide allow.

## Unsafe before -> after (count-unsafe.sh)
announcer.rs 194 -> 133; torrent.rs 226 -> 220; peer_mgr.rs 248 -> 248; tests/announcer_test.rs 4 -> 3; announcer_common.rs 0 -> 0; total 3144 -> 3076 (-68). Removed, not just moved: five fn markers (`unsafe fn` on start/stop and the tr_announcer* fns), the per-site derefs; concentrated in `for_each_tier_mut`, `tr_tier::torrent`, `impl_mut`, and the two Box takes in resetTorrent/removeTorrent (a new unsafe each, but counted in the totals above).

## Evidence
`cargo test -p libtransmission --lib announce -- --test-threads=4`: `79 passed; 0 failed; 1 ignored`. `cargo test -p libtransmission --doc announcer`: `10 passed; 0 failed`. `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` clean. devcheck (copy root): 0 findings. No DEV row added; no wire/log/RPC/event-order change. Miri not run (COORD gate).

## Review fixes
- tests: `rw20_record` reads the event text through a shared deref (`&*ev.text`, SAFETY comment) instead of a `&mut [u8]` made from shared data (+1 unsafe, accepted); `rw20_impl` takes `announcer_.as_deref_mut()` before the pointer cast, so the `&mut` keeps write provenance (`phase6_announcer_done_huge_interval_clamped` unchanged).
- `resetTorrent` nulls `(*tor).torrent_announcer` in the same block that takes `older` as a Box, as `removeTorrent` does.
- DEV announcer.660 and its `[deviation: announcer.660]` marker dropped (now `[gap: Rust-only]`); DEV session.051 covers the session_lock switch. DEV announcer.250-253 reworded to `format_into_nul` over `clients::format_into`.
- `for_each_tier_mut`, `tr_announcerCanManualAnnounce`, `tr_announcerTrackerCount`, `tr_announcerTracker`: the null check is `as_ref()/as_mut().expect(..)`, so a null field panics instead of UB.
- Unsafe after review fixes: announcer.rs 133 (unchanged by the fixes), tests/announcer_test.rs 3 -> 4 (the shared deref in `rw20_record`, accepted), total 2966 -> 2967. Evidence: `cargo test -p libtransmission --lib announce -- --test-threads=4` 85 passed, 0 failed, 1 ignored; `--doc announcer` 10 passed; clippy -D warnings and fmt --check clean; devcheck 0 findings.
