# BUG-46: observable rewrite (A12-B3, UB-observable-001, core-utils R3)

Status: fixed on branch B04-BUG-46 (not integrated on port).

## What changed
- `crates/libtransmission/src/observable.rs`: `SimpleObservable` holds `Rc<RefCell<Inner>>`; observers are `Rc<RefCell<Box<dyn FnMut>>>` in a `BTreeMap`; the key counter is a field.
- `ObserverTag` holds a closure over a `Weak` handle and the key. Dropping a tag after its observable moved still works. Dropping a tag never reenters a live RefCell borrow.
- `emit` snapshots the observer handles and skips any removed meanwhile. Self-drop and remove-another during emit are safe.
- `observe` is `#[must_use]`. `new_move` and `operator_move_assign` are deleted (UB-observable-001 is gone with them).
- No `unsafe` left in the file (was 2). Public names used by torrent.rs, blocklist.rs, peer_mgr.rs, peer_mgr_wishlist.rs are unchanged, so no ripple edits.
- Known limit: an observer that calls `emit` on its own observable re-borrows its handle and panics. No caller does this today.

## Tests (observable.rs, cfg(test))
- `observable::tests::observable_self_drop_during_emit`
- `observable::tests::observable_move_then_drop_tag`
- `observable::tests::observable_first_removes_second_during_emit`

Parent: the move-then-drop and first-removes-second tests fail (SIGTRAP), see ci-logs/gr-audit-BUG-46-before.log. The self-drop test passes without Miri; its UB shows only under Miri. After: all three pass, see ci-logs/gr-audit-BUG-46-after.log. Miri (Stacked and Tree Borrows) clean for all three, see ci-logs/miri-audit-BUG-46.log.

## Records
- DEVIATIONS: observable.007 (new); observable.001-006 marked WITHDRAWN.
- UPSTREAM_BUGS: UB-observable-001 "Fixed in audit" (BUG-46, D-1300).
- DECISIONS: D-1300.
