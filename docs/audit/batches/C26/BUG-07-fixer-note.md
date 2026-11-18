# BUG-07 fixer note (C26-PEER, D-3220)

Status: partly done. The full Arc/Weak node tree is deferred: `peer_mgr.rs:4242` and `:6659` pass `&mut (*session).top_bandwidth_ as *mut tr_bandwidth` to `tr_peerIo::new_incoming/new_outgoing`, and owners hand out `*mut tr_bandwidth` parents. An `Arc<tr_bandwidth>` owner changes that type, so `peer_mgr.rs` (BUG-31, forbidden) would have to change.

## Changed
- `bandwidth.rs`: `get_speed` window cutoff uses `saturating_sub` (UB-bandwidth-001). `set_parent` walks the whole parent chain of the new parent and refuses the link (node stays unparented) when it finds `self`, in release and debug (UB-bandwidth-002; the old check was debug-only and one level). `allocate`, `allocate_bandwidth` and `notify_bandwidth_consumed` take `&self` (state is behind `band_: Mutex`; the parent walk uses `parent_ref`). New `pub(crate) is_parented()`.
- `tests/phase4_regress.rs`: `bandwidth_cross_thread_raw_speed_read_does_not_panic` uses `std::thread::scope` and `&self` calls, no raw pointers, same assertions (unsafe 3 -> 2).
- New `tests/bug07_regress.rs` (3 tests), `tests/mod.rs` one line.

## Evidence
- Before log `ci-logs/gr-C26-BUG-07-before.log`: cycle test stack-overflows (infinite parent walk, process abort); `speed_window_with_small_now_counts_recent_bytes` FAILED; scoped-thread test does not compile on the original `&mut self` API (E0596, three errors), and passes once the API is `&self`.
- After log `ci-logs/gr-C26-BUG-07-after.log`: 3 passed.
- Module tests: `bandwidth` (p6_bandwidth_tests), `Phase4Regress` pass.

## Unsafe counts (grep -c unsafe): bandwidth.rs 7 -> 7, phase4_regress.rs 3 -> 2. count-unsafe TOTAL (whole tree, before the BUG-43b/38 units) 3619.

## DEFERRED (peer_mgr / owners)
- `Arc<tr_bandwidth>` nodes with `Weak` parent/children, owners holding `Arc` (torrent.rs:392, 4684, 6495, 6505, session.rs:7146, 8080, peer_io.rs:904, webseed.rs:457): needs `peer_mgr.rs:4242, :6659` to pass an `Arc`/`&Arc` instead of `*mut tr_bandwidth`. Leave to BUG-31 follow-up.
- Miri GM `p6_bandwidth_tests` (aliasing of stored raw links) stays open for the same reason.

## Suggested rows
- UPSTREAM_BUGS UB-bandwidth-001 and -002: status fixed in audit (C26-PEER BUG-07), anchors kept.
- DEV: `allocate`/`notify_bandwidth_consumed` take `&self` (bandwidth.007 family); set_parent refuses a cycle in release too.
