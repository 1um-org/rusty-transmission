# RF4f-1 applied (review-fix for R4f-2, R4f-3 and the D-097 (a)-(e), (g) items of R4f-4)

Files: crates/libtransmission/src/peer_mgr.rs, crates/libtransmission/src/tests/tr_peer_info_test.rs, crates/libtransmission/src/stubs/torrent.rs, DEVIATIONS.md.
Result: CI PASSED (ci-logs/ci-run-p2w4-RF4f-1.log, first run); cargo test --workspace 544 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w4-RF4f-1.log); pass-compare 367/367/0/0, extra 7 as before (ci-logs/pass-compare-p2w4-RF4f-1.log); line-check OK on peer_mgr.rs (2 sections, 3579 lines) and tr_peer_info_test.rs; count-unsafe MISSING 0. No `//|`/`//@` line edited; no test weakened.

## D-097 (a) wrong-behaviour (R4f-3 1, 2)
Applied. `MaxConnectionsPerPulse = (MaxConnectionsPerSecond as i64 * BandwidthTimerPeriod.0 / 1000) as usize` (9, was 9000); `OutboundCandidateListCapacity` follows (36, was 36000). CORRECTION peer_mgr.201 and .203 (reasons were wrong for the old code). C4 re-verify: `make_new_peer_connections` (`min(len, 9)`) and the candidate cap (`min(36, len)`) now see the right values.

## R4f-2 (peer_mgr.rs)
1. std::transform in place: applied. `shim::transform(&buf_src, buf.as_mut_ptr(), htons)` on a copy; new DEV peer_mgr.600 (the rulebook form needs a copy because a slice and an output pointer into it cannot alias).
2. R4.10 for-form (`update_canonical_priority`): applied, `{ let mut i … while … { …; i += 1; } }` with the `} }` after the `//|     }`.
3. R4.10 for-form (`rebuild_webseeds`): applied (same shape, body after its `//|` line).
4. 12 member functions with the Rust body after the whole `//|` run (rebuild_webseeds, add_strike, stop, maybe_send_cancel_request, cancel_all_requests_for_block, mark_all_upload_only_flag_dirty, on_torrent_doomed, on_torrent_done, on_swarm_is_all_upload_only, on_piece_completed, on_got_bad_piece, on_got_metainfo): applied; head after `//| {`, each statement after its `//|` lines, `}` after `//| }`.
5. 24 WishlistMediator out-of-line definitions: applied (scripted, mechanical: impl+fn head after `//| {`, body after the `//|` body lines, `} }` after `//| }`; `count_piece_replication` by hand).
6. peer_callback_common / on_client_got_piece_data as module-level fns with DEV 154: applied. Both are in `impl tr_swarm`, called `Self::…`; DEV peer_mgr.154 WITHDRAWN.
7. `CompareAtomsByUsefulness(*info_this, *info_that)` overload: applied, `.operator_call(&*info_this.get(), &*info_that.get())` (ordinal 1).
8. count_piece_replication `+`: applied (`wrapping_add` in both folds and the sum).
9. `WishlistMediator::new(&mut *this_ptr)`: applied. `new(swarm: *mut tr_swarm)` reads `tor` as a place expression; the call passes `this_ptr`. DEV peer_mgr.602.
10. on_got_bad_piece SB: applied. One raw `this: *mut tr_swarm` from `self`, no `self` use afterwards; peers, torrent and `webseeds.iter_mut()` through `(*this)`; the closure is `move` (a non-move closure captured `*this` by shared reference and conflicted with the `iter_mut`). Comment corrected. CORRECTION peer_mgr.155.
11. `buf.sort_unstable()`: applied (`sort_unstable_by(|a, b| a.cmp(b))`).
12. Rust `/* … */` copy in on_piece_completed: applied (removed).
13. match head before `//| {` in peer_callback_webseed and peer_callback_common: applied.
COORD C1: applied per D-097(c) (below). C2, C3: accepted as no path back (D-097(b)); not changed. C4 (`rebuild_webseeds` `self as *mut` user data): not applied, Phase 4 Miri list (D-097(h)); not covered by (b). C5/C6: carried (D-097(i)).

## R4f-2 test (tr_peer_info_test.rs)
SIGN-OFF, no finding. The C5(c) provenance form was fixed because it is listed in scope: `client_sockaddr__p` is `*const` from `&client_sockaddr` (the closure only reads, the test reads through the owner first). New DEV tr_peer_info_test.302. No assertion touched.

## R4f-3 (peer_mgr.rs)
3. `std::partial_sort` in tr_peerMgrGetPeers: applied per D-097(e): `sort_unstable_by` with `// [gap: stl partial_sort]`; the upstream `infos.resize(n)` stays as `truncate(n)`; DEV peer_mgr.300 WITHDRAWN. Same form at the other partial_sort sites (R4f-4 R8): `partial_sort_copy` (tag `[gap: stl partial_sort_copy]`, DEV .350 WITHDRAWN), enforceSessionPeerLimit (.351 WITHDRAWN) and, for consistency, peer_info_pulse (.401, now `sort_unstable_by`, WITHDRAWN) and get_peer_candidates (.403, was stable `sort_by`, WITHDRAWN). The latter two were not named by D-097(e) but are the same construct.
4. `std::sort(pex)` stable `sort_by`: applied (`sort_unstable_by`).
5. `char* pch` as a `Vec<u8>`: applied. `*mut u8` from `stats.flagStr.as_mut_ptr()`, `*pch = b'x'; pch = pch.add(1)` per site with SAFETY, `*pch = 0` at the end (12 sites + terminator).
6. `std::transform` into `ret` as `extend`: applied. `shim::transform(&peers, shim::back_inserter(&mut ret), …)`; DEV peer_mgr.603. (`peer_info_pulse` and `pumpAllPeers` `extend` sites are R4f-4 R11, left for RF4f-2.)
7. `desired_available +=`: applied (`wrapping_add`).
8. `&mut self` across rechoke_pulse: applied. `unsafe fn rechoke_pulse_marshall(this: *mut Self)`, `rechoke_pulse(this: *const Self)`; the timer closure calls them with `this_ptr`. DEV peer_mgr.604.
9. `get_peer_stats` const pointer: applied. `*const dyn tr_peerMsgs__virtual`, `base_peer_msgs()` in `get_peer_stats` and the read-only uses in tr_peerMgrGetPeers and on_blocklists_changed (`disconnect_soon` keeps `_mut`).
10. tr_peer::new init order: applied (declaration order; the Rust field lines of the default-initialised members now sit before the `//| , active_requests` line).
11. always-true `contains_key` guard in tr_peerMgrAddIncoming: not applied. R4.15 maps `try_emplace`/`emplace` to `if !contains_key { insert }`, so the guard is the rule form; the reviewer's "remove or tag" is optional cosmetic.
12. `#[allow(unused_variables)]`: applied (plain `let addr`; clippy `-D warnings` passes).
13. DEVIATIONS locators naming deleted part files: not applied here, RF4f-2 sweeps all peer_mgr DEV locators (D-097(j)). The rows I touched were not re-keyed either (they keep the old line); the new rows .600-.605 and .302 carry current lines.
14. Column-0 bodies: not applied (cosmetic, module is under `rustfmt::skip`).
COORD C1 (`Wishlist::new(&mut self.wishlist_mediator)`): Phase 4 Miri list (D-097(h)). C2 (timer callees): applied, see (b). C3, C5, C6: notes.

## D-097 (b) aliasing (R4f-4 K1 sites)
Applied with the raw-receiver form (DEV peer_mgr.604): `rechokeUploads(s: *mut tr_swarm, …)` (no `&mut` across `set_choke`; the `optimistic_unchoke_time_scaler -= 1` line is now `wrapping_sub`), `rechoke_pulse`, `bandwidth_pulse(this: *mut Self)` with `pumpAllPeers(*const tr_peerMgr)` across `peer.pulse()`, `reconnect_pulse`, `peer_info_pulse`, `make_new_peer_connections(this: *mut Self)`, and `on_handshake_done(manager: *mut tr_peerMgr, …)` so the done-callback no longer retags the whole manager under the stored `*mut dyn Mediator` (both call sites pass the raw pointer). The heads of the converted functions are placed after their `//| {`.

## D-097 (c) guards (R4f-2 C1, R4f-4 K2)
Applied. `tr_swarm::unique_lock(this: *const tr_swarm) -> RecursiveRawGuard` and the stub `tr_torrent::unique_lock(this: *const tr_torrent)` (unimplemented body kept) are D-081 raw receivers; all 13 swarm/torrent call sites adjusted and tagged DEV peer_mgr.601; CORRECTION peer_mgr.104. The manager's own `unique_lock(&self)` (session raw guard) is unchanged.

## D-097 (d) §7 hoist (R4f-4 R6/K4)
Applied. The three macro-argument `unsafe` sites are hoisted to `let` lines with a SAFETY (close_bad_peers `peer_swarm`, peer_info_pulse `tor_swarm`, initiate_connection `mediator` and `encryption_mode`); the redundant caller-side `unsafe` around `tr_logAddTraceSwarm!` (two sites in on_handshake_done) and the stale SAFETY in the done-closure are removed.

## D-097 (e) partial_sort / sort
Applied (see R4f-3 3, 4). R4.15 does not list `partial_sort`, so the gap form is used; DEV .300, .350, .351 (and .401, .403) WITHDRAWN.

## D-097 (g) URBG
Applied. The `thread_local!` URBG keeps the bandwidth.003 form; its tag is the new DEV peer_mgr.605, DEV .402 WITHDRAWN (superseded).

## DEV ids
New: peer_mgr.600, .601, .602, .603, .604, .605; tr_peer_info_test.302. CORRECTION: peer_mgr.104, .155, .201, .203. WITHDRAWN: peer_mgr.154, .300, .350, .351, .401, .402, .403.

## Counts
Applied: R4f-2 findings 13/13 (+ C1 and the test provenance form), R4f-3 findings 11 of 14 (1-10, 12), D-097 (a)-(e), (g). Not applied: R4f-3 11 (rule-conformant), 13 (RF4f-2), 14 (cosmetic); R4f-2 C4 and R4f-3 C1 (Phase 4 Miri list); R4f-2 C2, C3 (accepted).

## Notes for RF4f-2
Rust line numbers shifted; locate by upstream line. The `//|` placement of the other peer_mgr sections (R4f-1/R4f-4 R1), R9 (`Msec`), R10 other `+=` sites, R11 `extend` sites, DEV locators, and `stubs/torrent.rs` `CumulativeCount` body remain.
