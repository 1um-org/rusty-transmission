# RS-05 G4: session callbacks as closures

Six slots in `tr_session` (queue_start, idle_limit_hit, ratio_limit_hit, got_metadata, completeness, alt_speed_active_changed) now hold `Option<Rc<dyn Fn(..)>>` (aliases `SessionTorrentCallback`, `SessionCompletenessCallback`, `SessionAltSpeedCallback` in session.rs). The six `*_user_data_` fields are gone. The C-style setters (`setQueueStartCallback`, ..., `tr_sessionSetAltSpeedFunc`, and the `tr_sessionSet*Callback` wrappers) keep their signatures and capture (fn, user_data) in the closure. No caller or test line changed. RPC pair and BoundSocket pair untouched (rests). transmission.rs untouched.

Invoke sites: `if let Some(cb) = slot.clone() { cb(..) }` (the Rc is cloned out of the slot; the clone ends the borrow of the session field before the call). The `is_some()`/`unwrap()` pairs (incl. on_queue_timer) are gone. Same call order and arguments; unset = no call.

Re-entry (exactly the fn-pointer semantics, no difference): the call runs with no borrow of the field held, so a callback may set or unset its own slot (takes effect for the next event, as before) and may cause the same event again (the nested event reads the slot and calls again, as before). The running closure stays alive through its own Rc clone even if a setter drops the slot's Rc. Rc is not Send/Sync, which compiles because tr_session is only used on its session thread (no unsafe impl added).

Unsafe count in session.rs: 268 before, 258 after (the unwrap-path unsafe blocks merged; none added). No existing test line changed.
Evidence: lib tests (session_test, settings_test, move_test, rw18_regress, rw15e_regress, bug86_regress, torrent_queue_test, session_alt_speeds_test, tests::rpc): 165 passed, 0 failed, 2 ignored before and after.
