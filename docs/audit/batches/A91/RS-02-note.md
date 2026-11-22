# RS-02 note (peer_mgr.rs, branch A91-RS02 from port 34b6d4e3)

## Done (map: RS-02-map.md)
- tr_pex: `Eq` + `Ord` (body `compare().cmp(&0)`), `partial_cmp` from `cmp`; final pex sort is `sort_unstable()`.
- `partial_sort_by` (select_nth_unstable_by + sort of the prefix) at the five full-sort-then-truncate sites: tr_peerMgrGetPeers, enforceSwarmPeerLimit, enforceSessionPeerLimit, peer_info_pulse, get_peer_candidates (`[gap: stl partial_sort]`, D-097(e); the DEVs peer_mgr.300/350/351/401/403 are withdrawn and corrected in DEVIATIONS.md: same set and prefix order; ties and the order of the non-kept tail are unspecified, as before). The bool-to-Ordering adapters are gone (`compare(a,b).cmp(&0)`, rechoke sort too).
- `#[repr(C)]` dropped (7 sites; no extern "C", offset_of or transmute in the file).
- pex_flags/set_pex_flags: u8 bit-ops, `if let Some`, `== Some(true/false)`, `is_some_and`.
- `tr_peer_info::base` shared by both constructors (the `//|` lines stay where they were).
- `known_peer_from_count_update` and `erase_pool_entry` helpers (same wrapping/saturating arithmetic and order of effects).
- `for` loops for the manual `while` counters (7 loops, plus the mismatch scan as `find`); `'cont` block loop uses `continue`.
- rechokeUploads: `rand_pool` holds indices, so the two raw `*mut ChokeData` derefs (2 unsafe) are gone.
- get_peer_stats: one `push_flag` instead of 12 two-line stores.

## Skipped (reason: would move or merge `//|` lines, D-19050)
pex flag `(flag,getter,setter)` table; on_handshake_done `admit()`; rechokeUploads optimistic-pick split; get_peer_stats predicate table; get_peer_candidates guard hoist; mark_all_upload_only_flag_dirty once after the match; deleting dead `operator_lt`/`operator_call__2`/`CompareAtomsByUsefulness__Deref` (each has its `//|` block); merging single-method impl blocks; `ComparePeerByLeastActive` is now unused (kept with its `//|` block).

## Rests (other files or ownership change)
- peer_common.rs:82-146 `tr_peer_event__Type` enum; peer_common.rs:586 `repr(C)`; `tr_swarm_stats` Default (peer_common.rs:605).
- peer_mgr_wishlist.rs (candidate_list_upkeep split, Ord candidate, `for` loops, chunk_by, `&[_]`) and tests/peer_mgr_wishlist_test.rs, tests/tr_peer_info_test.rs items: not granted.
- `Ord for tr_socket_address` to net.rs; `get_peer_stats`/peer stats Vec shape (torrent.rs:5730-5750); `get_peer_candidates` returning Vec; typed address_type/list_mode; `Vec<Box>` webseeds (touches webseed.rs); null `*mut dyn` sentinel to Option (ownership change, escalate).

## Evidence
- unsafe (scripts/count-unsafe.sh) peer_mgr.rs: before 178 unsafe / 183 SAFETY, after 176 / 181.
- fmt: `cargo fmt -p libtransmission -- --check` rc 0. clippy `cargo clippy -p libtransmission --lib` rc 0, 0 warnings.
- Tests: `cargo test -p libtransmission --lib` (2022 tests, 12 ignored) before: 2016 pass, 6 fail; after: 2018 pass, 4 fail. Same test names. The 4 failing both times are tests::subprocess_test::Subprocess_SubprocessTest_SpawnAsync{Args,CwdExplicit,CwdInherit,Env}_0 ("Child process setup failed", container environment). Two rs03_peer_wire_golden peer_io tests failed in the baseline run only (passed after; not touched by this unit, load flake). Logs: target/base-test.log, target/after-test.log in the worktree.
- Existing test lines changed: none.
- Behaviour note: close order of the peers beyond the session peer limit is now unspecified (was sorted order); the closed set is the same.
- Effect-order changes from the same cause (the dropped tail is no longer sorted):
  - enforceSessionPeerLimit: the order of the `peer_disconnect` emits and trace logs inside `remove_peer` (peer_mgr.rs ~2268-2296).
  - peer_info_pulse: the order in which the truncated tail of `infos` is freed (`Drop for tr_peer_info`, an atomic decrement only).
  - The set of peers closed or dropped is identical. The old order was already an unstable sort, so it was never a guaranteed order. Upstream does not fix these orders (`std::partial_sort` leaves the tail unspecified).

## Skips under D-695 (OWNER ruling)

Items skipped because the change would move or merge `//|` lines. Reason per D-695: the 1:1 line form outranks the rustification.

| item | lines | reason |
|------|-------|--------|
| 5b one `(flag, getter, setter)` table for pex flags | 703-840 | the 1:1 line form outranks the rustification (D-695) |
| 10 `rechokeUploads` split of the optimistic pick | 5534-5740 | the 1:1 line form outranks the rustification (D-695) |
| 11 `get_peer_stats` predicate table (the `push_flag` form is done) | 5160-5250 | the 1:1 line form outranks the rustification (D-695) |
| 12 `on_handshake_done` `admit()` split | 4144-4300 | the 1:1 line form outranks the rustification (D-695) |
| 13 `get_peer_candidates` hoist of guards | 6727-6870 | the 1:1 line form outranks the rustification (D-695) |
| 16 `mark_all_upload_only_flag_dirty` once after the match | 2430-2530, 3073-3085 | the 1:1 line form outranks the rustification (D-695) |
| 17 dead code `operator_lt`, `operator_call__2`, `CompareAtomsByUsefulness__Deref` | 1196, 1959, 1968 | the 1:1 line form outranks the rustification (D-695) |
| merging single-method impl blocks | not numbered (RS-02-note.md, Skipped) | the 1:1 line form outranks the rustification (D-695) |
