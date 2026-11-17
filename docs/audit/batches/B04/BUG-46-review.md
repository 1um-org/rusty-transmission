# BUG-46 review (branch B04-BUG-46, diff 56da65e..B04-BUG-46)

Verdict: FAIL (documentation/record fixes required; the code itself is sound for all callers found).

## 1. Spec items
- Rc<RefCell<Inner>>: done. observable.rs:161-163 (`inner_: Shared<Args>`), Inner at :140.
- Tag holds Weak + key: done in substance. ObserverTag stores `Option<Box<dyn FnOnce()>>` (:124); the closure captures `Weak` and `key` (:194-202). Not a literal Weak field, acceptable.
- emit snapshots observers, skips removed: done. Snapshot at :238-240, `contains_key` skip at :243-245.
- Key counter is a field: done (`next_key_`, :142, :189-190).
- #[must_use] on observe: done (:185).
- new_move / operator_move_assign deleted: done (grep confirms neither exists in the file); UB-observable-001 anchor removed with them.

## 2. Behaviour vs upstream (observable.h:40-110)
- Observer added during emit: upstream iterates the live small::map while inserting (UB-like); new code skips it (not in snapshot). Deviation not recorded in DEVIATIONS.md observable.007 (must-fix, see below).
- Observer removed during emit: upstream erases a live map entry (UB-like); new code skips it. Matches the spec and tests (observable.rs:cfg(test) tests 1 and 3).
- Tag dropped after observable dropped/moved: Weak upgrade (:197) makes it a no-op; move keeps the same Rc. Test 2 covers it.
- Re-entrant emit of the same observable: the code PANICS. emit holds `handle.borrow_mut()` (:248) across `(*observer)(args.clone())` (:249), so a nested emit reaching the same handle re-borrows and panics. Upstream allows it (nested range-for over a const map; no guard), so this is a behaviour gap. It is not a regression: the parent `&mut self` emit with iter_mut (parent observable.rs) could not compile a re-entrant call at all. Callers: grep of `.emit(` in torrent.rs, blocklist.rs (:1274, :1289, :1408), peer_mgr.rs (2308-2563) shows no emit call inside an observer closure; the observers registered in peer_mgr.rs:2219-2225 call on_torrent_done/on_torrent_doomed/on_got_bad_piece/on_got_metainfo, and I did not trace those bodies for an emit of the same signal. Not proven absent, so the panic must be recorded.
- RefCell borrow across observer calls: YES, the per-handle `borrow_mut` is held during the call (:248). The outer `inner_` borrow is NOT held (the temporary borrows at :237 and :243 end before the call), so observe/remove from inside an observer works (tests 1 and 3).

## 3. Records
- DEVIATIONS observable.007 (DEVIATIONS.md, new row): consistent with the code for the snapshot, removal and Weak-tag parts. MISSING: (a) re-entrant emit panics (upstream allows it); (b) observer added during emit is not called in the current emit (upstream UB). Add both to the row.
- observable.001-006 WITHDRAWN rows: consistent (their anchors are gone from observable.rs; grep confirms no `[deviation: observable.00x]` left).
- UPSTREAM_BUGS UB-observable-001 "Fixed in audit (BUG-46, D-1300)": consistent with the deleted operator_move_assign. Minor: the rust-side anchor `// [upstream-bug: UB-observable-001]` named in UPSTREAM_BUGS is now gone; note that in the entry.
- DECISIONS D-1300: consistent with the code, but it does not mention the re-entrant emit panic. Add it.
- docs/audit/batches/B04/BUG-46.md "Known limit" line is accurate; the records above must carry the same limit.

## 4. Tests
- No test removed or weakened: the diff touches only observable.rs (cfg(test) module is new, :~255-end), no file under crates/libtransmission/src/tests/ or tests/ changed (`git diff --stat` on tests paths is empty).

## Must-fix
1. DEVIATIONS.md observable.007: add "re-entrant emit of the same observable panics (RefCell borrow); upstream recurses" and "observer added during emit is not invoked in that emit".
2. DECISIONS.md D-1300: add the same re-entrancy limit.
3. UPSTREAM_BUGS.md UB-observable-001: note the rust anchor is removed with the deleted operator_move_assign.
