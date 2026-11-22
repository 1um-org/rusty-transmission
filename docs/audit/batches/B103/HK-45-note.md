# HK-45 owned records and Rec in the RW-19 / RW-19b / RW-31c goldens; ASan no longer accepts harness leaks

OWNER ruling option B, D-647 grant for the lines below only. Branch B103-r111. Worker 111-F1.

## Cause
The goldens kept their test records alive by leaking them: `Box::leak(Box::default())` for the callback record (rw18_regress.rs G2 :847, G7 :1091, G32a-d :1269, :1294, :1322, :1359), `rw19_state()` leaking an `AtomicI32` (:958, used by G5 :968 and G5b :988), and `Rec::new()` leaking a `Rec` (rw31c_peer_io.rs, 10 call sites). The callback receives the raw pointer as `user_data`, so the test never knew when to free. LeakSanitizer reports each as a `harness-test` leak; `scripts/asan.sh` accepted that class, so the `peer_io` ASan group (whose filter `peer_io::` also matched `tests::rw31c_peer_io::`) ended LEAK-EXIT and was counted as a pass (D-10032).

## Changed test lines (old -> new; line numbers of the new file)
No assertion line changed (`git diff -U0` shows no `assert*`/`EXPECT_*` line among the removed lines).

rw18_regress.rs
- :613 and :1215 (new): one dated marking line each (the RW-19 and RW-19b golden headers).
- :824, :1095, :1229 comments "user_data is the test's leaked record" -> "...the test's record, alive until the callback is unset" (three alt/rpc callbacks).
- G2 :848-850 `let rec: &'static Rw19AltRecords = Box::leak(Box::default());` -> `rec_box: Box<..> = Box::default(); let rec: &.. = &rec_box;` (comment line + 2). :877 new `drop(rec_box);` after `tr_sessionSetAltSpeedFunc(.., None, ..)` (:876).
- G7 :1112-1114 same form (`Rw19RpcRecords`); :1127 new `drop(rec_box);` after `tr_sessionSetRPCCallback(.., None, ..)` (:1126).
- `rw19_state()` :961-973: returns `Arc<AtomicI32>`; new `unsafe fn rw19_state_ref(&Arc<AtomicI32>) -> &'static AtomicI32` (the production `tr_torrent__LocationState` is `Option<&'static AtomicI32>`, so the test lends the Arc's content as `&'static`). G5 :983-985 and G5b :1006-1008 `let state = rw19_state();` -> `state_own = rw19_state();` + SAFETY comment + `let state = unsafe { rw19_state_ref(&state_own) };`. New `drop(state_own);` after `rw19_stop(fx, saved);` at :996 (G5) and :1045 (G5b).
- G32a-d :1294-1296, :1322-1324, :1353-1355, :1393-1395 `let rec: &'static Rw19bAltRecords = Box::leak(..)` -> `rec_own: Arc<..> = Arc::default(); let rec = rec_own.clone();` (comment + 2; the closure, which must be 'static, owns the clone). In each closure `rw19b_alt_install(s, rec)` -> `(s, &rec)` (:1301, :1329, :1361, :1409) and `rw19b_snapshot(rec)` -> `(&rec)` (:1303, :1332, :1368, :1412). `rw19b_alt_install` :1253 signature `rec: &'static Rw19bAltRecords` -> `rec: &Rw19bAltRecords`. New `drop(rec_own);` after `rw19_stop(fx, saved);` (:1313, :1342, :1383, :1422).

rw31c_peer_io.rs
- :4 (new): dated marking line in the file header (this file's header carries the D-697 "pass unmodified" statement).
- 10 call sites `Rec::new()` -> `Rec::owned()` (Box) lent as `&'static` by new `unsafe fn Rec::lend` (:866-872): read_is_one_shot :302-304, write_is_one_shot :371-373, both_ready :436-441 (returns `Box<Rec>`: return type :436, `(rec.log(), rec_own, peer)` :457), reconnect_inside_read_cb :539-541, fd_number_reused :598-600 (two Recs), more_ready_than_initial_nevent :635-637, write_only (reset) :709-711, write_only (refused) :757-759. Each with one drop line: :360, :427, (both_ready callers) :471, :476, :492, :516, :588, :624 (tuple of both), :661, :726, :769. Each placed after the last `drop_on_session`/io drop of the test, i.e. after the io that can call back into the Rec is gone.
- :853 comment: "the goldens' Rec::new leaks by design, D-697" -> "the goldens used the leaking Rec::new until HK-45".
- `Rec::new` now has no caller and is kept: the crate has `#![allow(dead_code)]` (lib.rs:5), so the compiler gives no dead-code warning (native build log ci-logs/B111-hk45-native-rw31c.log), and the condition was "delete only if the compiler warns".

Scripts and records: `scripts/asan.sh` (comment header; `detail` awk now skips only `c-library` and `intentional-static`, so `harness`, `harness-test`, `rust-project` and `other` need an asan-allow row; group filter `--skip ::<g>:: --skip _<g>::` for a top-level module group, so `peer_io` no longer matches `tests::rw31c_peer_io::`), `scripts/asan-leaks.py` (docstring), `docs/audit/asan-allow.txt` lines 4-6. `peer_io` group tests 15 -> 3 (`ci-logs/B111-hk45-peer_io-list.log`). New `scripts/tests/asan-harness-leak-selftest.sh` (rc 0, `ci-logs/B111-hk45-selftest.log`): planted harness-test and harness records FAIL (UNALLOWED), c-library passes, an allow row for the group still allows, a row for another group does not. `asan-leaks-selftest.sh` still passes (87 cases).

## Lifetime argument per owned object
- G2/G7 `rec_box` (Box on the test thread): the callback (`rw19_alt_cb`, `rw19_rpc_cb`) is registered on the live session and uses `rec` only while registered; the test unsets it (`SetAltSpeedFunc(None)`, `SetRPCCallback(None)`) and only then drops the Box. `rec` is a plain `&` borrowed from the Box; the borrow ends at its last use before the drop.
- G32a-d `rec_own` (Arc): the session-thread closure holds a clone (`rec`), registers the callback and unsets it with `rw19b_alt_remove` before returning; the test's Arc is dropped after `rw19_stop` (session closed). If the wait times out the clone keeps the allocation alive; nothing outlives it.
- G5/G5b `state_own` (Arc<AtomicI32>): the production signature needs `&'static AtomicI32`, lent by `rw19_state_ref` (unsafe, contract: the Arc outlives every use). Users: the test thread, the move closure on the session thread. Both are finished or the session is closed (`rw19_stop` joins the session thread) before `drop(state_own)`.
- rw31c `rec_own` (Box<Rec>, lent `&'static` by `Rec::lend`, same contract): Rec is `user_data` of the io's three callbacks and the target of `Action`/`holder`. The io (Held) is dropped on the session thread by `drop_on_session` / `on_session(.. drop(helds))`, joining the closure that ran its last callback; the Box is dropped after that. `both_ready` returns the Box so the caller drops it after the io it parked in `rec.holder` is dropped. The goldens that free the io inside a callback (`FreeIo`) drop the Box after `peer_sees_eof`, i.e. after the io's destructor ran.
- Non-fatal EXPECT_* continue to the drop lines, so a failed expectation does not skip the drop.

## D-10032 ("kept on purpose")
D-10032 kept the goldens' leak because the goldens had to pass unmodified on the libevent events and the mio bridge (D-697): changing them during the migration would have weakened the evidence that the new io source behaves as the old one. That reason is gone. The RW-31c migration has landed (the goldens passed unmodified on both sources), the RW-19/RW-19b goldens were pinned and green over their stages, and the goldens are our own tests, written test-first, not translated upstream tests (no line-format, no ledger row). The owned form has existed since fb5dc42b (`Rec::owned()` for the two new-code tests). OWNER option B granted the D-647 lines; with them the leak no longer has a purpose, so `scripts/asan.sh` stops accepting `harness` and `harness-test` leaks (a test now owns and frees what it allocates), and the `peer_io` group no longer hides behind the accepted class.

## Evidence
- Native (container): `tests::rw18_regress::` 45 passed rc 0 (ci-logs/B111-hk45-native-rw18.log, .rc); `tests::rw31c_peer_io::` 12 passed rc 0 (ci-logs/B111-hk45-native-rw31c.log).
- ASan (container, `scripts/asan.sh test <group>`): tests::rw18_regress 45 passed, rc 0 `clean`; tests::rw31c_peer_io 12 passed, rc 0 `clean`; peer_io 3 passed, rc 0 `clean`; no LEAK class line (ci-logs/B111-hk45-asan-{rw18_regress,rw31c_peer_io,peer_io}.log, .rc; .p4.log = asan-p4.log copies).
- Mutations: docs/audit/batches/B103/HK-45-mutations.md (15 of 16 killed; M5b equivalent on the current code, unchanged by this unit).
- fmt rc 0 (ci-logs/B111-hk45-fmt.log), devcheck rc 0 (ci-logs/B111-hk45-devcheck.log).
- Not run (COORD gates): ci.sh, full asan.sh test. The scripts now reject harness and harness-test leaks in every group; the full ASan gate shows whether any other group leaks in those classes.
