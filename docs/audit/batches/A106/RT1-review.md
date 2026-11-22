# RT1 review: fdbc0fde test change (bug100_regress.rs, bug102b_regress.rs) after RS-05 item 1

Reviewer: worker 110-RT1 (opus). Read-only: no build, no run. Base: branch A106 at d63a4dee.
Compared with: `fdbc0fde^` (= A106-C100 versions of both files; `git diff A106-C100 fdbc0fde` on the two files is the same
two hunks), and RS-05 item 1 = a3fa8f6d (`timer_maker_: Option<Box<dyn TimerMaker>>` -> `Box<dyn TimerMaker>`).

## Verdict: ACCEPT WITH CHANGES

The two read/write pairs are sound today and the tests test what they tested before. The one change asked for is the
SAFETY text: it leaves out the one condition the soundness rests on (no unwind point between `ptr::read` and
`ptr::write`). A smaller form with no `ptr::read`/`ptr::write` exists (SHOULD-1) and makes that condition unnecessary.

## (a) Do the tests still test the same thing

Only the setup closure changed (bug100_regress.rs:338-347, bug102b_regress.rs:137-146); no assertion, helper or wrapper
type changed. The state after the setup is the same as before: `timer_maker_` holds a Box of the wrapper, the wrapper owns
the session's original maker (same heap object, same address), and dropping the field runs the wrapper's Drop.
Before: `Some(Box<wrapper>)`; now: `Box<wrapper>`. Dropping `Some(b)` and dropping `b` run the same code, in the same
field slot (48, `with_tr_session_fields!` order), so the per-field drop in tr_sessionClose sees the same panic / signal.

bug100_regress.rs, `SessionTest_bug100_second_panicking_field_aborts` (T3):
- `child_dies_of_sigabrt(...)` (parent, :324): meaning holds. The first panic is still `PanicOnDropTimerMaker::drop`
  ("bug100-T3-maker", after it frees the inner maker), the second is session_thread_'s join; two panics -> abort.
  If the wrapper were not installed there would be one panic and no abort, so the pass also shows the wrapper was in place.
  Note: a double free would also end in SIGABRT (glibc), so T3's pass alone does not exclude a double drop; the
  reasoning in (b) does, and bug102b's T6 (no abort expected) plus the cell's ASan run cover the same pattern.
- `ack_rx.recv_timeout(...).expect("session thread did not run the closure")` (:353): unchanged.
- `panic!("tr_sessionClose returned ... instead of aborting ...")` (:362, child): unchanged.
- T0 `bug100_field_list_is_the_struct_declaration_order`: field name and count (54) unchanged; still parses
  `    pub timer_maker_:`. T1, T1b, T2 do not touch timer_maker_.

bug102b_regress.rs, `SessionTest_bug102b_late_callback_post_is_refused_after_close` (T6): `td_tx` still fires from
`DropSignalTimerMaker::drop` when the closer drops field timer_maker_ (after settings_), so W's 4 s wait is gated the same.
- `!w_ran` (:218), `!during_drops` (:222): hold (the drop signal timing is unchanged).
- `calls == 1` (:226), `thread == Some(sid)` (:231), `did_timeout` (:236): unchanged (not related to the maker).
- probe received once (:240), not twice (:243), on the session thread (:247), before H1 (:252): unchanged.
- The old `.expect("timer_maker_")` (panic on a None field) is gone; with a non-Option field there is no None case, so no
  check was lost.

Evidence that the tests pass after the change: docs/audit/batches/A106/I5-t-bug100.log:569-575 (5 passed) and
I5-t-bug102b.log:558-562 (3 passed). These session tests are not Miri cases (I5-miri-*.log rows are bug100_miri_model
only), so no Miri evidence covers the swap itself.

## (b) Soundness of each read/write pair

Both pairs have the same shape:

    let inner = std::ptr::read(&(*sp.get()).timer_maker_);              // bitwise copy of the Box
    std::ptr::write(&mut (*sp.get()).timer_maker_, Box::new(W { inner ... }));

- Owner after the read: `inner` owns the old allocation; the field holds a bitwise duplicate that must never be dropped
  or used. Nothing reads the field between the two lines (argument evaluation is: the `&mut` place, then
  `Box::new(W {..})`, then the write; none reads the old Box through the field).
- The duplicate is overwritten by `ptr::write` with no drop. From then on the old allocation is owned once: by `inner`
  inside W inside the new Box in the field. It is dropped once, when the closer drops field 48 (bug100: `drop(self.inner.take())`
  in W::drop; bug102b: W's field drop after `W::drop` sends). No path drops it twice.
- Unwind / early return between read and write: none possible. The window holds only `sp.get()` (returns a field,
  session.rs:1637), a struct literal of moves (`Some(inner)`; `inner, tx: td_tx`) and `Box::new`, whose allocation failure
  calls `handle_alloc_error`, which aborts (no unwind on stable; `-Zoom=panic` is not used). There is no `?`/return.
  If a panic could happen there, `inner` would be dropped during unwind and the field would keep a dangling duplicate:
  a double free at close. So the soundness rests on "no panic point in the window" -- true today, but not written down
  (see MUST-1) and fragile under a later edit (e.g. a `.expect()` or a computed field put into W's literal).
- Threads: the closure runs on the session thread (run_in_session_thread). The test thread is blocked on `ack_rx`
  until after the write; tr_sessionClose (closer thread) starts only after that. All `timerMaker()` callers
  (announcer, peer_io, peer_mgr, peer_msgs, session timers, tr_lpd, tr_utp, webseed) run on the session thread, which is
  busy running this closure. No other thread can read the field between read and write. `tr_peerMgr` keeps a
  `*const dyn TimerMaker` to the old maker's heap object (peer_mgr.rs:3999, 1554); that object keeps its address inside W,
  so the stored pointer stays valid -- the same as before RS-05.
- Aliasing: `&mut (*sp.get()).timer_maker_` is a unique reborrow of one field through the raw pointer; the old code
  formed the same `&mut` (`Option::take(&mut self)`), so nothing new here.

Result: no double drop, no use of the moved-out value, the field's duplicate is never dropped, no thread can see the window.

## (c) SAFETY text

Text (both files): "on the session thread, the only user of timer_maker_, with the live session; the old maker moves into
the wrapper whole (its heap object keeps its address); timer_maker_ is not an Option since RS-05, so the old Box is read
out and the wrapper written over it with no drop of the old value".
- Every clause is true.
- Missing: the reason the read/write pair is not a double free, i.e. nothing between the two calls can unwind, so the
  duplicate left in the field is always overwritten. Rule 11 asks the SAFETY line to say what actually holds there; the
  property the `ptr::read` depends on is exactly this one.
- "the only user of timer_maker_" is true because the test thread waits on `ack_rx` and the closer has not started;
  saying so would make it checkable.

## (d) Smaller form without ptr::read / ptr::write

Exists. `std::mem::replace` with a placeholder maker, then a plain assignment:

    unsafe {
        let tm = &mut (*sp.get()).timer_maker_;
        let inner = std::mem::replace(tm, Box::new(NoTimerMaker));
        *tm = Box::new(PanicOnDropTimerMaker { inner: Some(inner) });   // bug102b: DropSignalTimerMaker { inner, tx: td_tx }
    }

with, once per file (cfg linux like the wrappers):

    // the placeholder that mem::replace leaves in timer_maker_ until the wrapper is stored; makes no timers
    #[cfg(target_os = "linux")]
    struct NoTimerMaker;
    #[cfg(target_os = "linux")]
    impl TimerMaker for NoTimerMaker {
        fn create(&self) -> Option<Box<dyn Timer>> {
            None
        }
    }

Cost: about 8 lines per file (or one shared type, if the COORD allows a line in test_fixtures.rs, a track-B file).
The `unsafe` block stays (the raw `*sp.get()` deref needs it), so the unsafe count does not change; what goes away is the
hidden invariant: the field always holds a valid owned Box, so a panic anywhere in the block can no longer double free.
`Box::new(NoTimerMaker)` is a zero-sized Box (no allocation) and its drop at `*tm = ...` runs no code. Behaviour of both
tests unchanged. There is no stub in scope today (`IPCacheTest__MockTimerMaker`, ip_cache_test.rs:62, is a track-B file and
its `create` returns a mock timer, not None; reusing it works but couples the files).

## MUSTs

- MUST-1 (bug100_regress.rs:338-340 and bug102b_regress.rs:137-139): the SAFETY comment must state the condition the
  read/write pair depends on. Exact change: append to the existing text
  "; nothing between ptr::read and ptr::write can unwind (only moves and Box::new, whose allocation failure aborts), so
  the bitwise duplicate left in the field is always overwritten, never dropped: the old maker is owned and dropped once,
  by the wrapper; the test thread waits on ack_rx, so no other thread touches the field in between".
  Taking SHOULD-1 instead satisfies MUST-1 (the invariant is then gone; SAFETY text as in SHOULD-1).

## SHOULDs

- SHOULD-1 (same lines): replace the `ptr::read`/`ptr::write` pair with the `mem::replace` form of (d), and the SAFETY
  text with: "on the session thread, the only user of timer_maker_ (the test thread waits on ack_rx), with the live
  session; mem::replace keeps a valid owned Box in the field at every step; the old maker moves into the wrapper whole
  (its heap object keeps its address, which tr_peerMgr holds)". Preferred over MUST-1's text-only fix.
- SHOULD-2: record in the unit's record (OWNER rule: every changed line of an existing test listed with its reason) the
  two hunks of fdbc0fde with reason "RS-05 item 1: timer_maker_ non-Option; setup only, no assertion changed".
- SHOULD-3: T3's pass cannot tell its intended abort from a double-free abort (child stderr is nulled). Not a defect of
  this change; worth a note that the full ASan cell run (bug102b T6 shares the setup) is the evidence against a double free.
