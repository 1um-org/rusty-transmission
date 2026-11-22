# RS-05 G4: session callback slots as Copy pairs

Six slots in `tr_session` (queue_start, idle_limit_hit, ratio_limit_hit, got_metadata, completeness, alt_speed_active_changed) now hold `Option<(fn type, *mut c_void)>` (aliases `SessionTorrentCallback`, `SessionCompletenessCallback`, `SessionAltSpeedCallback` in session.rs): one Copy field per (fn, user_data) pair instead of two fields. The six `*_user_data_` fields are gone. The C-style setters keep their signatures and store `(f, user_data)`. No caller or test line changed. RPC pair and BoundSocket pair untouched (rests). transmission.rs untouched.

Invoke sites: `if let Some((cb, ud)) = unsafe { (*this).slot } { cb(.., ud) }` (the slot is copied out in one read; the borrow of the field ends before the call). The `is_some()`/`unwrap()` pairs (incl. on_queue_timer) are gone. Same call order and arguments; unset = no call. No Rc, no Mutex: exactly the old fn-pointer semantics (a racing setter write frees nothing; MF-1 resolved by the COORD ruling).

Re-entry (as with fn pointers): the call runs with no borrow of the field held, so a callback may set or unset its own slot (effective for the next event) and may cause the same event again.

Unsafe count in session.rs: 268 before G4, 258 after (also 258 with the Copy slots). Per site: the four on* sites (onIdleLimitHit, onRatioLimitHit, onMetadataCompleted, onTorrentCompletenessChanged) each have one unsafe read (was a three-part unwrap path, merged); the queue_start site in on_queue_timer has one read; the alt-speed site sits inside an existing unsafe block (no unsafe of its own). Nothing added.

Rests: item 5 closure storage (closures in the slots) needs the setters confined to the session thread or a lock that upstream does not take; not done, the Copy-pair form is the fix instead. The remaining cross-thread slot race is upstream's own (word-sized fn-pointer write vs read).

DEV ids used in session.rs (rows to be added by the paperwork worker):
- DEV session.556: each callback slot holds its (fn, user_data) pair in one Copy field, read once at the invoke site (session.rs ~2122).
- DEV session.557: local helper for the two limit reads: the limit is saved as a double (Speed::count), so a real is accepted too (~3509).
- DEV session.558: queue positions can tie, so the full sort stays; one Ordering from the two comparator calls, (b<a).cmp(a<b) (~4675).
(stats.rs:156 and transmission.rs:1007 RS-05 tags are outside this unit's files; still unregistered.)

SF-3: the make_subdir comment now says "three".
Evidence: lib tests (session_test, settings_test, move_test, rw18_regress, rw15e_regress, bug86_regress, torrent_queue_test, session_alt_speeds_test, tests::rpc): 165 passed, 0 failed, 2 ignored at G4; 176 passed, 0 failed, 2 ignored with the Copy slots (same filters, as at 2ea427c5).
