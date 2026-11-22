# RS-05 G4: session callbacks as closures

Six slots in `tr_session` (queue_start, idle_limit_hit, ratio_limit_hit, got_metadata, completeness, alt_speed_active_changed) now hold `Option<Box<dyn FnMut(..)>>` (aliases `SessionTorrentCallback`, `SessionCompletenessCallback`, `SessionAltSpeedCallback` in session.rs). The six `*_user_data_` fields are gone. The C-style setters (`setQueueStartCallback`, ..., `tr_sessionSetAltSpeedFunc`, and the `tr_sessionSet*Callback` wrappers) keep their signatures and capture (fn, user_data) in the closure. No caller or test line changed. RPC pair and BoundSocket pair untouched (rests). transmission.rs untouched.

Invoke sites: `if let Some(mut cb) = slot.take() { cb(..); if slot.is_none() { slot = Some(cb) } }`. The `is_some()`/`unwrap()` pairs (incl. on_queue_timer) are gone. Same call order and arguments; unset = no call.

Re-entry: a callback may call a setter on its own slot. Taking the closure out for the duration keeps a running closure from being dropped by that setter (sound). A closure set during the call wins; otherwise the old one is put back. Difference from the fn-pointer form: if a callback UNSETS its own slot (setter with None) during the call, the old closure is restored. No caller or test does this. Nested re-entry of the same slot (the callback causes the same event again) finds the slot empty and makes no call; before, it would have called again. No code path does this today (the callbacks are the app's notifications and do not trigger themselves).

Unsafe count in session.rs: 268 before, 263 after (the unwrap-path unsafe blocks merged; none added). No existing test line changed.
Evidence: lib tests (session_test, settings_test, move_test, rw18_regress, rw15e_regress, bug86_regress, torrent_queue_test, session_alt_speeds_test, tests::rpc): 165 passed, 0 failed, 2 ignored before and after.
