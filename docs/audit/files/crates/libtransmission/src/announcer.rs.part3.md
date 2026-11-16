# crates/libtransmission/src/announcer.rs lines 2513-3770
lines: 1258 | unsafe: 92

## BUG?
- crates/libtransmission/src/announcer.rs:2725 — `errmsg.expect(...)` panics when errmsg is None and a current tracker exists, while line 2730 maps None to "" (inconsistent; unreachable from current callers at 2906-2921, which always pass Some).
- crates/libtransmission/src/announcer.rs:2621 — `r#type as usize` indexes `byteCounts` with an unchecked i32 cast; a negative type becomes a huge index and panics in release, the only guard being the TR_ASSERT at 2614.
- crates/libtransmission/src/announcer.rs:2856 — the comment at 2855 says `tier` is re-derived after re-entrant calls, but the `&mut tr_tier` created here stays in scope across `publishPeerCounts(tier_raw, ...)` at 2961, which the comment itself says can re-enter; benign only because `tier` is not read afterwards.
- crates/libtransmission/src/announcer.rs:2930 — `scrapeIntervalSec` takes the tracker-supplied `min_request_interval` with no upper bound, so a hostile tracker can park a tier arbitrarily long (faithful to upstream, but a logic flaw).
- crates/libtransmission/src/announcer.rs:3312,3344-3351 — `scrape_me`/`announce_me` hold raw `*mut tr_tier` gathered at 3286-3299; `multiscrape` and `tierAnnounce` can run callbacks that reach `resetTorrent` (frees `older` tiers at 3768) or `removeTorrent` (frees the announcer at 2669), leaving later entries dangling with no revalidation.
- crates/libtransmission/src/announcer.rs:3717,3719,3726 — tier-level state (`announce_events`, `announce_event_priority`, `current_tracker_index_`) is overwritten for every matching old tracker in the inner loop, so the last match wins; the result is order-dependent when one new tier's trackers come from different old tiers (same as upstream).
- crates/libtransmission/src/announcer.rs:3446,3448,3450,3452 — `Option<i64>` counts are narrowed with `as i32` after `unwrap_or(-1)`; values above i32::MAX wrap silently.
- crates/libtransmission/src/announcer.rs:3536 — `lastAnnouncePeerCount` (usize) is narrowed with `as i32`; silent truncation.

## UNSAFE
- crates/libtransmission/src/announcer.rs:2565,2574,2584,2593,2602 — `unsafe { &mut *tor }` inside the public safe fns startTorrent/tr_announcerManualAnnounce/stopTorrent/tr_announcerTorrentCompleted/tr_announcerChangeMyPort — removable-with-refactor (take `&mut tr_torrent` at the boundary so the raw pointer is confined to a shim) — these are safe `pub fn`s that dereference a raw pointer, so the API itself is unsound.
- crates/libtransmission/src/announcer.rs:2619 — `(*(*tor).torrent_announcer).tiers` deref in tr_announcerAddBytes — removable-with-refactor (torrent owns `Option<Box<tr_torrent_announcer>>` instead of a raw pointer) — the only reason for the deref is the raw link.
- crates/libtransmission/src/announcer.rs:2639,2651,2657,2666,2669 — removeTorrent raw ownership: deref, null-out and `Box::from_raw` — removable-with-refactor (torrent owns `Option<Box<tr_torrent_announcer>>` and removes it with `take()`, dropping the manual null-out and from_raw) — ownership is currently managed by hand.
- crates/libtransmission/src/announcer.rs:2710,2720,2722,2742 — on_scrape_error derefs `*mut tr_tracker` returned by `currentTracker()`/`useNextTracker()` — removable-with-refactor (tier accessors return `Option<&mut tr_tracker>` / index, not `*mut`).
- crates/libtransmission/src/announcer.rs:2779,2787,2789,2794,2802 — checkMultiscrapeMax reads and writes `(*scrape_info).multiscrape_max` through a raw pointer — removable-with-refactor (announcer returns `Option<&mut tr_scrape_info>` from its owned tracker data).
- crates/libtransmission/src/announcer.rs:2817 — `pub unsafe fn onScrapeDone(this: *mut Self, ...)` — removable-with-refactor (queue re-entrant callbacks so `&mut self` is not live across them; the raw receiver exists only for that reason).
- crates/libtransmission/src/announcer.rs:2836,2847,2856,2901,2942,2945,2948,2951,2955,2961,2971 — onScrapeDone derefs of session, torrent, announcer, tier and tracker raw pointers — removable-with-refactor (same deferred-callback refactor as 2817; index-based lookup instead of raw tor/tier pointers).
- crates/libtransmission/src/announcer.rs:2995,3008,3034,3043,3051,3056,3059,3075,3078,3082,3087,3090 — multiscrape reads and writes `tier`, `current_tracker`, `scrape_info` and `tier.tor` through raw pointers — removable-with-refactor (pass indices into the tier list, or `&mut` tiers, instead of raw `*mut tr_tier`).
- crates/libtransmission/src/announcer.rs:3115,3117,3119,3121 — closure captures raw `announcer` and `session` into a `Box<dyn Fn>` for the async scrape callback — removable-with-refactor (capture a Weak/handle to the announcer and check liveness with upgrade, instead of the raw `session.announcer_` check) — lifetime of captures is not enforced by the type system.
- crates/libtransmission/src/announcer.rs:3139,3141,3165,3167 — compareAnnounceTiers derefs raw tier pointers and tor pointers — removable-with-refactor (sort over `&tr_tier` references instead of `*const tr_tier`).
- crates/libtransmission/src/announcer.rs:3209,3213,3231,3242,3254,3256,3259,3261 — tierAnnounce raw announcer/tier/tor derefs and callback capture — removable-with-refactor (same callback-handle refactor as 3117; pass `&mut tr_tier` once and drop the raw receiver).
- crates/libtransmission/src/announcer.rs:3282,3286,3347,3351 — scrapeAndAnnounceMore iterates session torrents and tier lists through raw pointers and calls tierAnnounce with a raw tier — removable-with-refactor (iterate owned `&mut` torrents in one pass, collect indices rather than raw pointers).
- crates/libtransmission/src/announcer.rs:3366,3372,3377,3383,3391 — `pub unsafe fn upkeep(this: *mut Self)`, session unique_lock, raw session/udp-announcer derefs — removable-with-refactor (`&mut self` with flushCloseMessages and udp upkeep split so no `&mut` is live across callbacks).
- crates/libtransmission/src/announcer.rs:3410,3412 — `&*announce.host` and `&*announce.sitename` turn raw pointers into slices with no length guarantee — removable-with-refactor (store host and sitename as owned or lifetime-bound slices on the tracker).
- crates/libtransmission/src/announcer.rs:3427,3431,3486,3542 — `format_to_n` writes into fixed C char arrays followed by a manual NUL store via raw out-pointer — removable-trivially (copy truncated bytes with `copy_from_slice` and store the NUL by index; the C-layout struct itself is FFI-required).
- crates/libtransmission/src/announcer.rs:3436 — `(*tracker.scrape_info).scrape_url.c_str()` raw read with a `c"".as_ptr()` sentinel — removable-with-refactor (`scrape_info` as `Option<&tr_scrape_info>`).
- crates/libtransmission/src/announcer.rs:3595,3600,3620,3630,3639 — tr_announcerTrackerCount and tr_announcerTracker deref raw `tor` and its torrent_announcer — removable-with-refactor (take `&tr_torrent` at the boundary).
- crates/libtransmission/src/announcer.rs:3674,3677,3680,3689,3702,3704,3706,3726,3741,3747,3768 — resetTorrent: `Box::into_raw`/`from_raw` swap of the torrent's announcer, findTracker out-params as raw pointers, and derefs of old and new tiers — removable-with-refactor (`mem::replace` on an owned `Box<tr_torrent_announcer>`; findTracker returns `Option<(&tr_tier, &tr_tracker)>`).

## RUSTIFY
- crates/libtransmission/src/announcer.rs:2610,2614,2621 — `r#type: i32` compared against `TR_ANN_* as i32` and used as an index; take a `tr_ann_type` enum.
- crates/libtransmission/src/announcer.rs:2565,2574,2584,2593,2602 — TR_ANNOUNCE_EVENT_* passed as integer-like constants into torrentAddAnnounce; take an enum.
- crates/libtransmission/src/announcer.rs:2828-2829,2966,2992,3025-3027,3064,3100-3103,3126 — manual `while` index loops with `i = i.wrapping_add(1)` and labeled blocks (`'cont_1`, `'cont_2`) used only to emulate `continue`; use `for` with `continue`.
- crates/libtransmission/src/announcer.rs:2692 — `let mut too_long_errors` array is never mutated; a `const` slice suffices.
- crates/libtransmission/src/announcer.rs:3143-3201 — compareAnnounceTiers is a C-style three-way compare chain with early returns and `-val` negations; use `Ordering` with `then_with` chaining.
- crates/libtransmission/src/announcer.rs:3316-3338 — STL `partial_sort` emulated by a full `sort_unstable_by` whose comparator calls compareAnnounceTiers twice per comparison, then truncate; use `select_nth_unstable_by` with one call per comparison.
- crates/libtransmission/src/announcer.rs:3623-3656 — manual `tier_index`/`tracker_index` counters and a `TR_ASSERT!(false)` followed by a default-constructed sentinel view; return `Option<tr_tracker_view>` via a flat iterator with `nth`.
- crates/libtransmission/src/announcer.rs:3694-3702 — `for ti in 0..new_tier.trackers.len()` index loop because the borrow of `new_tier.indexOf` conflicts with iter_mut; keep only if the borrow cannot be restructured.
- crates/libtransmission/src/announcer.rs:3695-3698 — `tr_tier const* old_tier = nullptr` / `tr_tracker const* old_tracker = nullptr` out-param sentinels; return `Option` from findTracker.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer.rs:2704 — `session` parameter of on_scrape_error is unused (upstream `/*session*/`); callers at 2907,2914,2921 and the `session` local at 2901 exist only to pass it through; remove the parameter.
- crates/libtransmission/src/announcer.rs:2779,2787,2789,2794 — `(*scrape_info).multiscrape_max` is read six times across three branches; bind it once.
- crates/libtransmission/src/announcer.rs:2942-2955 — four identical single-statement `unsafe { (*tracker).set_*_count(...) }` blocks each with its own SAFETY comment; one block suffices.
- crates/libtransmission/src/announcer.rs:3049-3059 and 3080-3090 — duplicated info_hash copy and `isScraping`/`lastScrapeStartTime` updates; factor into one helper.
- crates/libtransmission/src/announcer.rs:3117-3123 and 3257-3263 — two closures with the same `if session.announcer_.is_some() { announcer.onXDone(...) }` shape; one helper.
- crates/libtransmission/src/announcer.rs:2562-2565 and 2599-2602 — startTorrent and tr_announcerChangeMyPort have identical bodies (STARTED); faithful to upstream, but a duplicate.
- crates/libtransmission/src/announcer.rs:1138,1157 (used at 3442, 2995, 3722) — `currentTracker()` (mut, `*mut`) and `currentTracker__2()` (const, `*const`) are two accessors for the same thing with a `__2` suffix; collapse into one.
- crates/libtransmission/src/announcer.rs:3722-3726 — `old_current` and the new index are recomputed inside the per-tracker loop at 3694; the value does not depend on `ti`, so hoist it out of the loop.
- crates/libtransmission/src/announcer.rs:3427,3431,3486,3542 — four copies of the format_to_n-then-NUL pattern; one helper.
- crates/libtransmission/src/announcer.rs:3476-3486 and 3530-3542 — near-identical last_scrape and last_announce result blocks; one helper.
- crates/libtransmission/src/announcer.rs:3446,3448,3450,3452 — four identical `.unwrap_or(-1) as i32` lines; one helper or a mapping.

## COMPLEXITY
- onScrapeDone — line 2817 — about 10 branches, nesting depth 4 (while, labeled block, if/else-if chain, if tracker).
- multiscrape — line 2980 — about 12 branches, nesting depth 4 (for, while, if, if-let), two loops over requests.
- trackerView — line 3406 — about 13 branches across if/else-if chains, nesting depth 3.
- resetTorrent — line 3667 — about 7 branches, nesting depth 5 (if older, for tier, for ti, if findTracker, if old_current).
- scrapeAndAnnounceMore — line 3270 — about 8 branches, nesting depth 4 (for tor, for tier, if, push).

## REWRITE?
yes — this chunk's tier/tracker/torrent object graph is raw-pointer-linked and re-entrant (raw receivers, `Box<dyn Fn>` closures holding raw pointers, `Box::into_raw`/`from_raw` swaps), and the logic is a faithful port that a safe owner-indexed redesign would keep while removing most unsafe.
