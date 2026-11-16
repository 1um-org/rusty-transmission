# crates/libtransmission/src/torrent.rs lines 5309-6642
lines: 1334 | unsafe: 63

## BUG?
- crates/libtransmission/src/torrent.rs:6146-6151 — the verify-done callback is `take()`n before the call and put back whenever the field is still None afterwards, so a callback that clears itself is resurrected; upstream invokes the `std::function` in place and leaves it cleared.
- crates/libtransmission/src/torrent.rs:6082 — `total_size / ((1 + duration_secs) as u64)` casts the signed `time_t` to u64: duration -1 divides by zero (panic) and a clock step back (duration < -1) wraps to a huge value, while upstream divides signed.
- crates/libtransmission/src/torrent.rs:6143 — after the callback runs, `(*tor).verify_done_callback_.is_none()` reads the torrent through a raw pointer even though the callback may have freed it (acknowledged residual, torrent.558).
- crates/libtransmission/src/torrent.rs:6029-6049 — `on_piece_checked` runs on the verify worker and reads/writes `has_piece`, `dirty`, `checked_pieces_`, `verify_progress_` and `metainfo_` without the session lock; the race is mirrored from upstream and flagged only by comment.
- crates/libtransmission/src/torrent.rs:6193-6195 — `ResumeHelper::new(self)` holds a borrow of the torrent while `self as *mut tr_torrent` is passed to `resume::save` alongside it, so two live paths reach the same torrent.
- crates/libtransmission/src/torrent.rs:6397 and crates/libtransmission/src/torrent.rs:6633 — the signal is emitted through a raw `this_ptr` while the `&mut self` receiver is still live, so an observer re-entering the torrent aliases the `&mut` (acknowledged, D-111(a)).
- crates/libtransmission/src/torrent.rs:5316 — `stats(&mut self)` is a read-only accessor upstream (`const`); the `&mut` receiver lets a caller holding a shared borrow be aliased, and the function writes `error_c_` at 5360.
- crates/libtransmission/src/torrent.rs:5894 — `verify_progress_ = {}` (upstream reset to nullopt) becomes `0.0`; `stats()` maps both to 0.0 at 5406, so only other readers of `verify_progress_` could observe the difference (unverified).
- crates/libtransmission/src/torrent.rs:5523 — `(seed_ratio_bytes_goal - seed_ratio_bytes_left)` is an unguarded u64 subtraction; if left exceeds goal it panics in debug builds and wraps in release (upstream also wraps unsigned).
- crates/libtransmission/src/torrent.rs:5569-5583 and crates/libtransmission/src/torrent.rs:5591 — `file` indexes `file_priorities_`, `files_wanted_`, `file_subpath_c_[file as usize]` with no range check, so an out-of-range index panics across the C ABI.
- crates/libtransmission/src/torrent.rs:6287 and crates/libtransmission/src/torrent.rs:6304 — `let _ =` discards the results of `tr_sys_dir_create` and `tr_sys_file_close`; upstream also discards them, so a failed directory create is silent here too.

## UNSAFE
- crates/libtransmission/src/torrent.rs:5548,5551,5564,5604,5629,5664,5710,5779,5793,5796,5808,5811,6433,6524,6539,6562,6576 — FFI-required — C-ABI entry points that take a raw `tr_torrent` pointer and dereference it after the null check.
- crates/libtransmission/src/torrent.rs:5750 — FFI-required — `Box::from_raw` reclaims the peer-stats slice that the C caller hands back; the length must be the count the peer manager reported.
- crates/libtransmission/src/torrent.rs:5323,5950,6184,6339,6371,6403,6495,6504 — removable-with-refactor (hold the session as a typed `&`/`&mut tr_session` supplied by the caller, and take `&tr_torrent` instead of `*const tr_torrent` in `IsStalled`) — the session back-pointer is a raw field, so every dereference of it needs an unsafe block.
- crates/libtransmission/src/torrent.rs:5329,6322,6448,6485,6625 — removable-with-refactor (`unique_lock` taking `&self` or a guard owned by the torrent instead of `self as *const tr_torrent`) — the raw receiver exists only to sidestep the `&mut self` aliasing (D-081).
- crates/libtransmission/src/torrent.rs:5827,5829,5830,5832 — removable-with-refactor (session-thread dispatch takes a `Send` handle plus the torrent id and re-resolves the torrent inside the session, so the closure captures no raw torrent pointer) — the closure runs on the session thread and captures raw pointers.
- crates/libtransmission/src/torrent.rs:5907,5919 — removable-with-refactor (VerifyMediator holds a borrowed or per-call `&tr_torrent` instead of a `*mut` back-pointer) — `metainfo()` and `find_file()` dereference `tor_` on every call.
- crates/libtransmission/src/torrent.rs:5996,6000,6011,6017,6030,6034,6037,6043,6046,6049,6064,6077,6090,6095,6097,6099 — removable-with-refactor (VerifyMediator state split out of `tr_torrent` so the verify worker writes through its own handle or a message queue to the session thread) — the worker thread mutates torrent fields through a raw back-pointer without the lock.
- crates/libtransmission/src/torrent.rs:6108,6113,6117,6126,6130,6136,6144,6159 — removable-with-refactor (run the completion work through a safe session API that returns `&mut tr_torrent` for a live id) — these dereference the session and torrent pointers inside the session-thread closure.
- crates/libtransmission/src/torrent.rs:6397,6633 — removable-with-refactor (make the signal `emit` take `&self` with interior mutability so no raw `this_ptr` is needed) — the emit path aliases the live `&mut self`.

## RUSTIFY
- crates/libtransmission/src/torrent.rs:5355,5447,5449,5459,5480 — the idle-seconds and ETA results use integer sentinels (-1, `TR_ETA_NOT_AVAIL`, `TR_ETA_UNKNOWN`) instead of `Option`/an enum; the sentinels belong only in the C `tr_stat` conversion.
- crates/libtransmission/src/torrent.rs:5366,5368 — `TR_DOWN.0 as usize` and `TR_UP.0 as usize` index arrays with integer-as-enum constants.
- crates/libtransmission/src/torrent.rs:5374-5378 — manual index loop copying `peer_from_count` and `known_peer_from_count` element by element; an array copy or `zip` expresses it directly.
- crates/libtransmission/src/torrent.rs:5442-5443 — `tr_torrentGetSeedRatioBytes` returns through `*mut u64` out-params; a tuple or `Option<(u64, u64)>` return removes the raw pointers.
- crates/libtransmission/src/torrent.rs:5562 — `tr_file_view` zero-initialised as the error value (null name, zero fields); the Rust core should return `Option` and let the C shim build the sentinel.
- crates/libtransmission/src/torrent.rs:5716-5722 — `buf: *mut u8, buflen` out-buffer API; the core already produces a `Vec<u8>` (5703), so only the C shim should carry the raw buffer.
- crates/libtransmission/src/torrent.rs:5730-5736 — `peer_count: *mut usize` out-param; the core should return a `Box<[tr_peer_stat]>` or `Vec` and the shim writes the count.
- crates/libtransmission/src/torrent.rs:5742-5750 — manual memory management: the peer-stats slice is leaked as a thin pointer and rebuilt from a caller-supplied length (torrent.353, D-097).
- crates/libtransmission/src/torrent.rs:5756-5767 — `tab: *mut i8, size: i32` should be `&mut [i8]`; `size as u32` is a sign-changing cast after the `> 0` check.
- crates/libtransmission/src/torrent.rs:5773 — `tabs: *mut f32, n_tabs: i32` should be `&mut [f32]`.
- crates/libtransmission/src/torrent.rs:5936-5944 — `if found.is_none() { return; }` followed by `found.unwrap()` should be `let Some(found) = self.find_file(file) else { return };`.
- crates/libtransmission/src/torrent.rs:5970-5983 — `tr_error` out-param via `Some(&mut error)` followed by a bool test; a `Result` return with `if let Err(e)` is the idiomatic form.
- crates/libtransmission/src/torrent.rs:6061-6066 — `is_some()` then `self.time_started_.unwrap()`; use `if let Some(started) = self.time_started_`.
- crates/libtransmission/src/torrent.rs:6026,6029-6049 — `VerifyMediator` holds a raw `tor` back-pointer that every method re-derives; the mediator should own or borrow the state it mutates.
- crates/libtransmission/src/torrent.rs:6142-6152 — manual take-and-restore dance around `verify_done_callback_` (see BUG? 6146); a method that owns the callback slot avoids the raw re-entry.
- crates/libtransmission/src/torrent.rs:6213-6234 — `match` on C constants through guard arms (`t if t == TR_PARTIAL_SEED`); `tr_completeness` as a Rust enum makes the arms exhaustive.
- crates/libtransmission/src/torrent.rs:6278,6281-6284 — `base.sv().to_vec()` copies per file and the directory is derived by building a path then calling `popdir()`; compute the parent of the subpath once.
- crates/libtransmission/src/torrent.rs:6295-6306 — C-style fd flags OR'd as `i32` with the `TR_BAD_SYS_FILE` sentinel; `std::fs::OpenOptions` with `create` and `write` returns a `Result`.
- crates/libtransmission/src/torrent.rs:6390 — `std::ptr::null_mut()` passed as the "no error out" argument to `set_location`; `Option<&mut tr_error>` says the same thing.
- crates/libtransmission/src/torrent.rs:6429-6436 and crates/libtransmission/src/torrent.rs:6622 — `files: *const tr_file_index_t` plus `n_files`/`file_count` should be a slice at the core boundary.
- crates/libtransmission/src/torrent.rs:5535,5549,5616,5641,5653,5697,5722,5736,6527,6579 — trailing `return x;` where the tail expression is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent.rs:5544,5562,5600,5613,5625,5638,5650,5662,5706,5719,5733,5758,5775,5789,5804,5821,5536,6431,6535,6560,6574 — the `tr_return_if_fail!(tr_isTorrent(tor))` plus `unsafe { &*tor }` preamble is repeated in about 20 wrappers; one helper returning the checked reference removes the repetition.
- crates/libtransmission/src/torrent.rs:5787-5796 and crates/libtransmission/src/torrent.rs:5800-5811 — `tr_torrentStart` and `tr_torrentStartNow` are identical except for the bypass-queue flag; a shared helper taking the flag suffices.
- crates/libtransmission/src/torrent.rs:5597-5606, 5622-5631, 5647-5655 — `tr_torrentFileCount`, `tr_torrentWebseedCount` and `tr_torrentTrackerCount` have the same shape; a generic helper would collapse them.
- crates/libtransmission/src/torrent.rs:5616,5641,5653,5736 — pure forwarders (`tr_peerMgrWebseed`, `tr_announcerTracker`, `tr_announcerTrackerCount`, `tr_peerMgrPeerStats`) that add only the null check; the checks could live in the callees if the C shim is the only caller.
- crates/libtransmission/src/torrent.rs:5996,6011,6063,6077,6090,6099 — `unsafe { &*self.tor_ }` with a separate SAFETY comment is repeated in every mediator callback; one `fn tor(&self)` accessor holds the single comment.
- crates/libtransmission/src/torrent.rs:6029,6033,6036,6042,6045,6048 — the same six-line SAFETY comment is copied verbatim six times within one method.
- crates/libtransmission/src/torrent.rs:5957-5959, 6277-6278 and 6282 — the `base + '/' + subpath` path concatenation is written three times; one helper builds it.
- crates/libtransmission/src/torrent.rs:5693-5694 — `file_count()` is called twice in the `is_folder` expression; binding it once reads more clearly.
- TEST-ONLY: none. All functions in this chunk have production callers (`transmission.rs`, `rpcimpl.rs`, `resume.rs`, `session.rs`, `cache.rs`, `torrent_ctor.rs`) or are called from production code in this file.

## COMPLEXITY
- crates/libtransmission/src/torrent.rs:5316 `stats` — about 14 decision points (if/else-if/else chains, nested `if let`, a `for` loop and three `TR_ASSERT!`), nesting depth 3, lines 5452-5525.
- crates/libtransmission/src/torrent.rs:5819 `tr_torrentVerify` — about 6 branches inside a session-thread closure with nested `unsafe`, nesting depth 4, lines 5832-5880.
- crates/libtransmission/src/torrent.rs:6058 `VerifyMediator::on_verify_done` — about 8 branches (two `if`s, `for`-free callback dispatch, `if let`, `if start_when_stable_`), nesting depth 5 inside the session-thread closure, lines 6095-6170.
- crates/libtransmission/src/torrent.rs:6316 `recheck_completeness` — about 7 branches (completeness change, verify short-circuit, `recent_change`, two `is_done()` checks, incomplete-dir check), nesting depth 4, lines 6330-6412.
- crates/libtransmission/src/torrent.rs:6245 `create_empty_files` — about 5 branches (`for`, three-way `||` guard, `if fd`), nesting depth 3, lines 6262-6307.

## REWRITE?
no — the C-ABI shims must stay as they are, and the raw-pointer verify and session-thread paths need targeted refactors (listed under UNSAFE), not a rewrite of the chunk.
