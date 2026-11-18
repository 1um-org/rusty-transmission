# BUG-07 (bandwidth part): partial, D-3220

Finding: UB-bandwidth-001 (get_speed cutoff wraps when now < interval) and UB-bandwidth-002 (set_parent cycle check only one level, debug only). Fixer note: docs/audit/batches/C26/BUG-07-fixer-note.md. Commits on branch C26-PEER: fix and tests in ecde173d, f0a9812c (line-check restore).

Changed (bandwidth.rs):
- get_speed cutoff: `saturating_sub` (DEV bandwidth.008).
- set_parent: walks the full parent chain of the new parent; refuses the link on a cycle in release and debug (DEV bandwidth.009).
- allocate, allocate_bandwidth, notify_bandwidth_consumed take &self; new pub(crate) is_parented().

Rows: DEVIATIONS bandwidth.008, bandwidth.009; UPSTREAM_BUGS "Fixed in audit (BUG-07)" (UB-bandwidth-001, -002); LEDGER bandwidth.cc note; DECISIONS D-3220.

Tests (tests::bug07_regress): Bug07Regress_speed_window_with_small_now_counts_recent_bytes, Bug07Regress_set_parent_refuses_a_cycle_deeper_than_one_level, Bug07Regress_tree_is_usable_through_shared_refs_on_scoped_threads. Logs: ci-logs/gr-C26-BUG-07-before.log, ci-logs/gr-C26-BUG-07-after.log. tests/phase4_regress.rs scoped-thread test moved to &self (same assertions).

Unsafe (grep -c unsafe): bandwidth.rs 7 -> 7; phase4_regress.rs 3 -> 2.

Deferred (BUG-31, peer_mgr.rs): Arc<tr_bandwidth> nodes with Weak parent/children, and owners holding Arc (torrent.rs, session.rs, peer_io.rs, webseed.rs). Needs peer_mgr.rs:4242 and :6659 to pass an Arc instead of *mut tr_bandwidth. Miri on p6_bandwidth_tests stays open for the same reason. Status of BUG-07: partly done.
