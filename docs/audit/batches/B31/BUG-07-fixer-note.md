# BUG-07 rest (B31-BW): bandwidth tree without raw pointers

Status: done. Completes D-3220 (C26 left the Arc/Weak tree).

## What changed
- `bandwidth.rs`: `tr_bandwidth` is now a cheap handle `{ node: Arc<Node> }`. `Node` holds `band_` (Mutex), `links_` (Mutex of `Weak` parent + `Vec<Weak>` children), `peer_` and `priority_` (Mutex). `Drop for Node` deparents (removes itself from the live parent's child list); a child of a dropped parent is unparented (`Weak::upgrade` fails) instead of keeping a dangling `*mut`. Moving a handle (`*tr_bandwidth::new(..)` into a torrent/session field) no longer invalidates links. `set_parent` keeps its `Option<&mut tr_bandwidth>` signature (torrent.rs/session.rs compile unchanged); new `set_parent_shared(&self, Option<&tr_bandwidth>)` and `new_shared(Option<&tr_bandwidth>, bool)` take shared refs. Cycle check walks the chain via upgrades. New `pub(crate)` helpers `child_count`, `has_parent`. DEV bandwidth.010 (anchor `[deviation: bandwidth.010]`).
- `peer_io.rs`: `new`, `create`, `new_incoming`, `new_outgoing`, `set_bandwidth` take `Option<&tr_bandwidth>` (no `*mut tr_bandwidth`).
- `peer_mgr.rs` (two call-site lines + set_bandwidth line), `webseed.rs` (one line): pass shared refs.
- Compiler-forced: `tests/peer_msgs_test.rs`, `tests/handshake_test.rs` (call sites), `tools/difftest/src/bin/difftest_peer/session_modes.rs` (call sites; appended to inflight-B.txt).
- Tests: `p6_bandwidth_tests` adapted to `child_count/is_parented/has_parent` (same assertions). New `tests/bug07b_regress.rs` (track A holds bug07_regress.rs) + one line in tests/mod.rs.

## GR
- `Bug07bRegress_child_outliving_its_parent_is_unparented_not_dangling`, `Bug07bRegress_moving_the_parent_handle_keeps_the_links`.
- Before (ci-logs/gr-B31-BUG-07-before.log, tests then lived in bug07_regress.rs under suite Bug07Regress): the child-outliving test hangs (parent walk reads freed node); run killed after >8 min. Type-level aspect: the old API stores `*mut` links.
- After (ci-logs/gr-B31-BUG-07-after.log): both pass; bandwidth, p6_bandwidth, Phase4Regress, peer_io, peer_mgr, webseed, handshake filters: 62 passed. cargo check/clippy -D warnings/fmt clean, line-check OK on 4 files.

## Unsafe (grep -c unsafe, before -> after)
bandwidth.rs 7 -> 4, peer_io.rs 60 -> 59, webseed.rs 92 -> 92, peer_mgr.rs 244 -> 244, session_modes.rs 30 -> 30, handshake_test.rs 26 -> 26, peer_msgs_test.rs 15 -> 15.

## Behaviour changes / records
- DEV bandwidth.010: nodes are Arc-shared with Weak links; a child outliving its parent is unparented. UPSTREAM_BUGS: no (Rust-port aliasing hazard; UB-bandwidth-001/-002 already fixed in C26).
- Miri on p6_bandwidth_tests: not run.

## DEFERRED
- torrent.rs / session.rs keep the old API (`set_parent(Some(&mut ..top_bandwidth_))`, `tr_bandwidth::new(Some(&mut ..))`): they still compile unchanged but could move to `set_parent_shared` (torrent.rs:4681, 6516; session.rs:7272). No pointers are passed there any more besides the `(*session)` deref.
