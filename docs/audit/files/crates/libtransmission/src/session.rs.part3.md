# crates/libtransmission/src/session.rs lines 2740-4107
lines: 1368 | unsafe: 17

## BUG?
- crates/libtransmission/src/session.rs:2999 — `*tgt = limit.count(SpeedUnits::KByps) as usize;` truncates the fractional f64 and saturates negatives to 0, where the C++ implicit conversion is undefined for negatives.
- crates/libtransmission/src/session.rs:3949 — `group.as_deref().unwrap()` panics on a `None` entry in `bandwidth_groups_`; C++ dereferences unchecked and no `None` is built in this range, so this is a latent failure only.
- crates/libtransmission/src/session.rs:4084 — `(*self.session_).torrents()` forms a `&mut tr_session` while `self` (a `DhtMediator` field of that session) is still borrowed, an aliasing violation the SAFETY note does not cover.
- crates/libtransmission/src/session.rs:3903,3913 — the `f64 as i64` fallback silently maps NaN to 0 and clamps out-of-range reals, so a corrupt saved limit loads without error.

## UNSAFE
- crates/libtransmission/src/session.rs:2908,2912,2915,2917 — FFI-required — the C `tr_rpc_func` signature takes the raw `tr_session*` and the callback may re-enter the session.
- crates/libtransmission/src/session.rs:2938,2953,2977 — removable-with-refactor (borrow `ip_cache_` through a safe accessor instead of the raw `get()` deref) — the `&self` methods only read through a raw pointer taken from a field.
- crates/libtransmission/src/session.rs:2962,2965 — removable-with-refactor (take `&mut self` instead of a `*mut tr_session` receiver) — the body only touches `ip_cache_`, so the raw receiver is not needed inside.
- crates/libtransmission/src/session.rs:3072,3076,3079 — removable-with-refactor (take `&mut self` and borrow `web_` directly) — the body touches only the `web_` field.
- crates/libtransmission/src/session.rs:3880,3942 — removable-with-refactor (change the helper parameters to `&mut tr_session` / `&tr_session`) — the helpers take raw pointers only to dereference them once.
- crates/libtransmission/src/session.rs:4084,4093,4097 — removable-with-refactor (iterate the torrent collection by reference instead of raw `session_` and `*tor` derefs) — the mediator holds raw pointers to the session and to each torrent.

## RUSTIFY
- crates/libtransmission/src/session.rs:2912-2917 — check-then-`unwrap()` on `rpc_func_` with three separate unsafe reads; a single `if let Some(cb)` read would fold them into one block.
- crates/libtransmission/src/session.rs:3107-3109 — `if self.dht_.is_some() { self.dht_.as_mut().unwrap()... }` should be `if let Some(dht) = self.dht_.as_mut()`.
- crates/libtransmission/src/session.rs:3132-3142,3160-3170 — C++-style if-chains over the `TrScript` enum with a fallthrough else should be `match i`.
- crates/libtransmission/src/session.rs:3617-3627 — a nullable raw `*mut tr_peerMgr` with a manual null-check in `Drop`; an RAII wrapper around `NonNull` drops the null check.
- crates/libtransmission/src/session.rs:3630,3636,3643,3644 — `Option<Box<...>>` on `verifier_`, `announcer_`, `cache` and `web_`, which C++ always initializes (3609, 3584, 3552, 3546), so every use pays an `unwrap`.
- crates/libtransmission/src/session.rs:4015-4017 — casts through i32/u32 and `wrapping_add` for a u16-bounded range; computing the range once as u32 removes the three casts.
- crates/libtransmission/src/session.rs:4050-4062 — a C++ pointer walk translated to a manual `usize` cursor; a `for` over `iter_mut` on the suffix with the running `total` expresses the same loop.
- crates/libtransmission/src/session.rs:4079-4106 — reserve-plus-push loop; `.iter().filter_map(...).collect()` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:3903,3913 — the same `value_if::<i64>(...).or_else(|| value_if::<f64>(...).map(...))` expression is duplicated for upload and download limits; extract a helper.
- crates/libtransmission/src/session.rs:3132,3160 — `scriptEnabledFlag` and `scriptFilename` repeat the same three-way selection on `TrScript`; one selector would avoid two copies that must stay in sync.

## COMPLEXITY
- crates/libtransmission/src/session.rs:3835 — `bandwidthGroupRead`, roughly 12 branches (3 early returns, 3 let-else, 1 loop, 5 if-let, 2 or_else), nesting depth 2.

## REWRITE?
no — the range is mostly one-line accessors over C-API state and thin wrappers; the raw-pointer receivers and the two bandwidth-group helpers need local refactors, not a rewrite.
