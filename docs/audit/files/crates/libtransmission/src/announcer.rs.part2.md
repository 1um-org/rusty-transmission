# crates/libtransmission/src/announcer.rs lines 1257-2512
lines: 1256 | unsafe: 65

## BUG?
- crates/libtransmission/src/announcer.rs:1464 — `#[derive(Clone)]` on `tr_tier` duplicates `id`, the raw `tor` back-pointer and the trackers, so raw pointers from `currentTracker`/`findTracker` can point into different copies; upstream `tr_tier` is not copyable.
- crates/libtransmission/src/announcer.rs:1749 — `publishPeerCounts` dereferences `tier.tor` and its `torrent_announcer` with no null check, unlike `publishMessage` at 1680; same as upstream 1750 but undefined behaviour in Rust if null.
- crates/libtransmission/src/announcer.rs:1787 — `publishPeersPex` has the same unchecked `tor` → `torrent_announcer` dereference as upstream 1788.
- crates/libtransmission/src/announcer.rs:2026 — `tier_announce_event_pull` calls `front().unwrap()` without an emptiness check, so it panics on an empty queue where upstream is undefined behaviour.
- crates/libtransmission/src/announcer.rs:2099 — `getRetryInterval()` is called on `current_tracker` returned by `useNextTracker` (2078) with no null check, which is null when the tier has no trackers (mirrors upstream 2097).
- crates/libtransmission/src/announcer.rs:2497 — `tracker` captured at 2389 is reused after re-entrant callbacks (2447, 2466, 2477, 2485) that may mutate `tier.trackers`, a dangling-pointer hazard the upstream pattern shares.

## UNSAFE
- crates/libtransmission/src/announcer.rs:1288,1294,1296,1339,1514,1570,1647,1680,1683,1695,1699,1844,1849,1862,2060,2068,2099,2135,2138,2141,2182,2186,2194,2210 — removable-with-refactor (hold `tor`, `session` and tracker as borrowed references or indices instead of raw back-pointers from `tr_tier`) — these are raw-pointer hops tier → tor → torrent_announcer → session/tracker with no C ABI requirement.
- crates/libtransmission/src/announcer.rs:1675,1706,1715,1718,1725,1728,1735,1738,1749,1753,1773,1778,1787,1791,1801,1806 — removable-with-refactor (queue tracker events on the announcer and dispatch them after the tier borrow ends, replacing the raw `*mut tr_tier` receivers of the `publish_helpers` `unsafe fn`s) — the unsafe exists only so a callback can re-enter while a tier pointer is live.
- crates/libtransmission/src/announcer.rs:2229,2237,2246,2327,2329,2357,2360,2362,2384,2386,2395,2400,2409,2418,2429,2447,2449,2466,2468,2477,2479,2485,2487,2497 — removable-with-refactor (collect the state changes and callbacks, apply them through one `&mut tr_tier`, then dispatch; this removes the `tier_raw` re-derivation after every call) — `onAnnounceDone` is an `unsafe fn` taking `*mut Self` purely for re-entrancy.
- crates/libtransmission/src/announcer.rs:1829 — removable-with-refactor (own the `tr_torrent_announcer` in the announcer's map and return an index or handle, not a `Box::into_raw` pointer) — `addTorrent` leaks a box that the caller must free by raw pointer.

## RUSTIFY
- crates/libtransmission/src/announcer.rs:1263 — `indexOf` manual `while i < n` index loop with `wrapping_add`; use `self.trackers.iter().position(|t| t.announce_url == announce_url)`.
- crates/libtransmission/src/announcer.rs:1461 — `next_key` is a global `static AtomicUsize`; a counter owned by the announcer (or a per-session allocator) removes the global.
- crates/libtransmission/src/announcer.rs:1525 — `for (tier_num, infos) in tier_to_infos.iter()` never uses `tier_num`; iterate `.values()`.
- crates/libtransmission/src/announcer.rs:1538 — `getTier` returns `*mut tr_tier` with null as "not found"; return `Option<&mut tr_tier>`.
- crates/libtransmission/src/announcer.rs:1560 — `getTierFromScrape` returns `*mut tr_tier` with null as "not found"; return `Option<&mut tr_tier>`.
- crates/libtransmission/src/announcer.rs:1598 — `findTracker` uses out-parameters `setme_tier`/`setme_tracker` plus a bool; return `Option<(&tr_tier, &tr_tracker)>`.
- crates/libtransmission/src/announcer.rs:1787 — `publishPeersPex` takes `pex: &Vec<tr_pex>` and clones it; take `&[tr_pex]`.
- crates/libtransmission/src/announcer.rs:1857 — `tr_announcerNextManualAnnounce` uses `!(0 as i64)` (-1) as its "none" sentinel; return `Option<i64>`.
- crates/libtransmission/src/announcer.rs:1907 — `tr_logAddTrace_tier_announce_queue` manual `while i < n` index loop with `wrapping_add`; use `for (i, e) in events.iter().enumerate()`.
- crates/libtransmission/src/announcer.rs:1929 — `tier_update_announce_priority` loops with `std::cmp::max` to compute a maximum; use `.iter().map(|e| e.0 as i32).max().unwrap_or(-1)`.
- crates/libtransmission/src/announcer.rs:1945 — `tier_announce_remove_trailing` checks `!is_empty() && *back().unwrap() == e` in a while loop; use `while tier.announce_events.back() == Some(&e)`.
- crates/libtransmission/src/announcer.rs:1983 — `has_completed` is computed as `position(...).unwrap_or(len) != len`; use `tier.announce_events.contains(&TR_ANNOUNCE_EVENT_COMPLETED)`.
- crates/libtransmission/src/announcer.rs:2171 — `getTier` takes `Option<&mut tr_announcer_impl>` to emulate a nullable pointer, and the only caller (2237) always passes `Some`; take `&mut tr_announcer_impl`.
- crates/libtransmission/src/announcer.rs:2324 — `response.external_ip.is_some()` followed by `.unwrap()`; use `if let Some(ip) = response.external_ip`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer.rs:1963 — `TR_ASSERT!(true)` is a no-op left over from the C++ `TR_ASSERT(tier != nullptr)`; delete it.
- crates/libtransmission/src/announcer.rs:2163 — `tier.buildLogName().to_vec()` copies a `Vec<u8>` that is already owned; move it.
- crates/libtransmission/src/announcer.rs:2174 — the `announcer == nullptr` early return in `getTier` is unreachable given the only caller passes `Some`.
- crates/libtransmission/src/announcer.rs:1680 — the "call tracker callback with a `tr_tracker_event`" block is repeated in `publishMessage` (1680-1706), `publishPeerCounts` (1749-1778) and `publishPeersPex` (1791-1806); extract one helper.
- crates/libtransmission/src/announcer.rs:1286 — duplicate method names with `__N` suffixes (`currentTracker__2` at 1286, `scheduleNextScrape__2` at 1336, `add__3` at 1647, `get__2` at 2182) are name-mangling workarounds; use one name per method.
- crates/libtransmission/src/announcer.rs:2402 — `scrape_fields = ((scrape_fields as i32) + 1) as u8` is repeated three times (2402, 2411, 2420); use `scrape_fields += 1` on a `u8`.
- crates/libtransmission/src/announcer.rs:2125 — `create_announce_request` takes `tor: &mut tr_torrent` but only reads it; take `&tr_torrent`.
- crates/libtransmission/src/announcer.rs:1449 — the loop `while ret % 10 != 0 { ret += 1 }` rounds up to a multiple of 10 one step at a time; `(ret + 9) / 10 * 10` does the same for non-negative `ret`.

## COMPLEXITY
- onAnnounceDone (crates/libtransmission/src/announcer.rs:2229, continues past 2512 outside this chunk) — about 20 branches in this chunk, nesting depth 4 (errmsg/publish branch at 2349-2364 and tracker updates at 2392-2432).

## REWRITE?
yes — the raw tier → torrent → tracker back-pointers and re-entrant callbacks cause almost all of the unsafe here; the state machine itself ports cleanly with indices and deferred callbacks, though a full rewrite is not needed.
