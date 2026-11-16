# crates/libtransmission/src/announcer.rs lines 1-1256
lines: 1256 | unsafe: 31

## BUG?
- crates/libtransmission/src/announcer.rs:574 — safe `tr_announcer_impl::new` transmutes the borrowed `announcer_udp` to `'static`, so a udp announcer that is dropped first leaves `announcer_udp_` dangling.
- crates/libtransmission/src/announcer.rs:577 — safe `tr_announcer_impl::new` dereferences the raw `session_in` pointer without being an `unsafe fn`, so any safe caller can pass an invalid session.
- crates/libtransmission/src/announcer.rs:1082 — safe `tr_tier::new` takes raw `announcer`, `tor_in` and `infos` pointers and dereferences them (1114-1128), so it is unsound as a safe API.
- crates/libtransmission/src/announcer.rs:1150 — `currentTracker` returns a raw pointer into `trackers`, which dangles after any later push; it is safe only because all pushes happen in the constructor before use (1117-1125), which nothing enforces.
- crates/libtransmission/src/announcer.rs:506 — `PartialEq` for `tr_announce_request` compares only up+down, info_hash and announce_url, so `==` reports unequal requests as equal.

## UNSAFE
- crates/libtransmission/src/announcer.rs:574 — removable-with-refactor (give `tr_announcer_impl` a lifetime parameter, or store the udp announcer as an owned `Box<dyn tr_announcer_udp>`) — transmute erases the borrow lifetime to `'static`.
- crates/libtransmission/src/announcer.rs:577 — removable-with-refactor (pass `&mut tr_session` into `new` instead of a raw session pointer) — raw deref of `session_in` to create the timer.
- crates/libtransmission/src/announcer.rs:583,586,591,596 — removable-with-refactor (register the timer callback through a `Weak`/handle and build the `Box` without `into_raw`/`from_raw`) — the timer closure captures raw `this_ptr` to reach `upkeep`.
- crates/libtransmission/src/announcer.rs:605,634,637,640,684,687,698,706,724,727,738,746,769,773,778,784,836,840 — removable-with-refactor (make these plain `&mut self` methods and keep callbacks from re-entering the announcer; the trait shims at 834-841 already hold `&mut self`) — raw receiver exists only to avoid a live `&mut` across callbacks.
- crates/libtransmission/src/announcer.rs:1114,1120,1125,1128,1131 — removable-trivially (build the `Box` with empty `trackers`, then push and call `useNextTracker`/`scrapeSoon` through `&mut`) — no raw pointer is needed.
- crates/libtransmission/src/announcer.rs:1191,1204 — removable-with-refactor (make `currentTracker` return `Option<&tr_tracker>` so no raw deref is needed) — raw deref of the tracker pointer after a null check.

## RUSTIFY
- crates/libtransmission/src/announcer.rs:76 — `tr_tracker_event__Type` is a `repr(transparent)` u8 wrapper with one `impl` block per variant (76-94); use a real `#[repr(u8)] enum`.
- crates/libtransmission/src/announcer.rs:126 — `text: *const [u8]` is a raw slice pointer with no lifetime; use `&'a [u8]` or an owned buffer.
- crates/libtransmission/src/announcer.rs:181 — trait methods take and return raw `*mut tr_torrent` / `*mut tr_torrent_announcer`; use `&mut tr_torrent` and an owned handle.
- crates/libtransmission/src/announcer.rs:207 — `TR_ANN_UP`/`TR_ANN_DOWN`/`TR_ANN_CORRUPT` are u8 consts (207-211); use an enum.
- crates/libtransmission/src/announcer.rs:242 — `tr_announce_event` is a u8 newtype with consts (234-240); use a real enum.
- crates/libtransmission/src/announcer.rs:285 — `Mediator::sendto` takes raw `buf`/`addr` pointers; use `&[u8]` and `&SocketAddr`.
- crates/libtransmission/src/announcer.rs:320 — `handle_message` takes a raw `msg` pointer and `from` sockaddr pointer; use `&[u8]` and a typed address.
- crates/libtransmission/src/announcer.rs:456 — `StopsCompare::compare` returns i32 from `tr_compare_3way`; return `std::cmp::Ordering` and implement `Ord` directly.
- crates/libtransmission/src/announcer.rs:473 — manual `while i < size_of` index loop over the info_hash bytes; use `one.info_hash.cmp(&two.info_hash)` or an iterator.
- crates/libtransmission/src/announcer.rs:659 — `scrape_info` returns `*mut tr_scrape_info` with a null sentinel; return `Option<&mut tr_scrape_info>`.
- crates/libtransmission/src/announcer.rs:1082 — `infos: &Vec<*const tr_announce_list__tracker_info>` holds raw pointers; use `&[&tr_announce_list__tracker_info]`.
- crates/libtransmission/src/announcer.rs:1098 — tier ids come from a global `tr_tier__next_key` atomic static; use a per-session counter.
- crates/libtransmission/src/announcer.rs:1138 — `currentTracker` returns `*mut tr_tracker` with null sentinel and two `unwrap()`s; return `Option<&mut tr_tracker>` using `let Some(i)` (also 1157 for the const variant).
- crates/libtransmission/src/announcer.rs:1211 — `useNextTracker` returns a raw `*mut tr_tracker` that callers do not need; return nothing or `Option<&tr_tracker>`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer.rs:496 — `operator_call` on `StopsCompare` is never called in this crate; delete it.
- crates/libtransmission/src/announcer.rs:935,962,989,1016 — `set_seeder_count`, `set_leecher_count`, `set_download_count`, `set_downloader_count` are four copies of the same guard-and-assign; fold into one helper.
- crates/libtransmission/src/announcer.rs:1138,1157 — `currentTracker` and `currentTracker__2` duplicate the same body differing only in mutability; keep one.
- crates/libtransmission/src/announcer.rs:1191,1204 — both re-derive the same tracker pointer via `currentTracker__2()` followed by a raw deref; share one accessor.
- crates/libtransmission/src/announcer.rs:890 — `getRetryInterval` repeats the same `tr_rand_int(60) + 60*N` shape in five arms (890-917); a table of multipliers suffices.
- crates/libtransmission/src/announcer.rs:541 — `scrape_info::new` builds `let mut this = Self{..}; this`; return the struct literal directly (same at 867-881 in `tr_tracker::new`).
- crates/libtransmission/src/announcer.rs:847 — `tr_announcer::create` returns `Option` that is always `Some`; return `Box<dyn tr_announcer>`.
- crates/libtransmission/src/announcer.rs:406 — four `tr_logAddXTier` macros (406-428) are identical apart from the log level; one macro with a level argument suffices.
- crates/libtransmission/src/announcer.rs:1100 — tier field defaults (1100-1102) duplicate the resets in `useNextTracker` (1234-1239); set them once.
- crates/libtransmission/src/announcer.rs:784 — `stops_.clear()` after `std::mem::take` at 773 is a no-op; remove it.
- crates/libtransmission/src/announcer.rs:809 — `#[repr(C)]` on `tr_announcer_impl`, also at 122, 550, 1059 on types holding Vec/BTreeMap/Option<Box<dyn>>; no FFI use of these layouts is visible in this range.
- crates/libtransmission/src/announcer.rs:866 — every method sits in its own `impl tr_tracker { }` / `impl tr_tier { }` block (866-930, 1081-1252); merge into one impl per type.

## COMPLEXITY
- crates/libtransmission/src/announcer.rs:884 — `getRetryInterval`, 6 match arms; none above threshold (highest in range).
- crates/libtransmission/src/announcer.rs:1211 — `useNextTracker`, 3 branches; below threshold.
- crates/libtransmission/src/announcer.rs:456 — `StopsCompare::compare`, 4 branches plus loop; below threshold.

## REWRITE?
yes — the announcer core is a line-by-line transliteration built on raw self-pointers (`unsafe fn` receivers, `*mut tr_tier` back-links, raw tracker pointers into `Vec`); an owned `&mut self` design with `Option<&T>` accessors would remove most of the UNSAFE and BUG? items.
