# RW-19 code review, stage S3 (A88, worker 88-R6 opus; no build)

Reviewed: code commit 930b3d29 (parent 35138a48) and evidence/note commit 9b49b8e5, branch A88-RW19 (rebased onto
`port` d5807140; `git merge-base --is-ancestor d5807140 930b3d29` ok). `git diff 35138a48 9b49b8e5`: DECISIONS.md,
DEVIATIONS.md, ci-logs/A88-S3-miri.log, ci-logs/A88-S3-mutations.log, blocklist.rs, session.rs,
session_alt_speeds.rs, tests/rw18_regress.rs, docs/audit/batches/A88/RW-19-code-note.md. Against: RW-19-design.md
stage 3 (r3), RW-19-design-review-r3.md (M3, L1, L2, L3, L5), the "Stage 3" section of RW-19-code-note.md, all at
9b49b8e5. Lines are of 930b3d29, `crates/libtransmission/src/` unless named.

## Verdict: ACCEPT

0 BLOCKER, 0 HIGH, 0 MEDIUM, 1 LOW (comment only; may go with S6).

## Checks

### 1. S3 matches the design
- Files: exactly the S3 list (session.rs, session_alt_speeds.rs, blocklist.rs, tests/rw18_regress.rs) plus records.
  rpcimpl.rs is not touched: its blocklist row (rpcimpl.rs:1845) stays on the wrapper until S6, as design item 9 and
  sec. 4 S6 state.
- initImpl (review r2 M3): `initImpl_head(&mut self, data) -> crate::shim::RecursiveRawGuard` (session.rs:5227) keeps
  lock, asserts, SIGPIPE, log queue, blocklists load and version log, and returns `lock` (:5274). The caller
  (session.rs:4940-4945), in the one existing block on `session = session_p.get()` (the Box::into_raw root of :4918):
  `let lock = (*session).initImpl_head(&data); tr_session::setSettings(session, &data.settings, true);
  tr_utp_init(session); drop(lock);` then `done` is sent (:4947). Same steps, same order, same lock span as the old
  single `lock`; `done` still after the guard drops (session.501).
- setSettings (session.rs:5312): `pub unsafe fn setSettings(this: *mut tr_session, ..)`; setSettings__2(this, ..),
  `tr_session_alt_speeds::load(addr_of_mut!((*this).alt_speeds_), ..)`, then the rpc server load/start through the
  pre-existing `(*this).rpc_server_.as_deref_mut().unwrap()`, all in the one block. Callers: init closure (:4942),
  tr_sessionSet closure (:5718), rw18_regress.rs:95; no other caller in crates/ (git grep).
- Blocklist: blocklist.rs:1228 `set_enabled_quiet(&mut self)` (loop), :1238 `emit_changed(&self)` right after it.
  session.rs:2290 `set_blocklist_enabled_quiet` = settings write + `set_enabled_quiet`; wrapper :2279 = quiet + emit
  (callers rpcimpl.rs:1845, session_test.rs:382 only). setSettings__2 (:5539-5542) and tr_blocklistSetEnabled
  (:7507-7510) call quiet then `(*this).blocklists_.emit_changed()` in their existing blocks; the rw18 trace line
  stays after both (:5543).
- Alt load (session_alt_speeds.rs:557): `pub(crate) unsafe fn load(this: *mut Self, settings)`; order
  `settings_ = settings`, update_scheduler, set_active__2 kept; `let this = self` gone. Narrowing `pub` -> `pub(crate)`
  breaks no caller (no use outside libtransmission; named in the DEV row).
- L1: `git diff 35138a48 930b3d29 -- crates | grep -E '^[-+]\s*//\|'` prints nothing: no `//|` line added, removed or
  moved. initImpl's `//| setSettings(settings, true);` and `//| tr_utp_init(this);` stay in the head (:5264, :5266)
  with a session.610 pointer; `//| changed_.emit();` stays before `//| void Blocklists::load`.
- L2: no assert, unwrap or panic added on the session thread or in an `extern "C"` callback. The TR_ASSERTs in
  setSettings and initImpl_head are upstream's; the rpc_server_ unwrap is the pre-existing one. The init closure gains
  no check. The only test edits are three call lines (sec. 5).
- L5: item 35 (initImpl_head `&mut self` across the blocklists load emit) recorded in the note and D-9430, home RW-19b.
- Commit messages of 930b3d29 and 9b49b8e5 carry no co-author line and no signature.

### 2. Soundness (no `&mut` live across a re-entering call)
- tr_blocklistSetEnabled / setSettings__2: the quiet call's `&mut tr_session` ends with its statement; across the
  emit only `&Blocklists` (the blocklists_ field, shared) is live. Observer peer_mgr `on_blocklists_changed`
  (peer_mgr.rs:3807, registered :3696) takes `&self` of the manager, reads `&*self.blocklists_` (shared: compatible),
  `(*self.torrents_)` (a different session field) and the torrents/swarms/peers (separate heap objects); it forms no
  reference to the session or to blocklists_ as `&mut`. The G1 observers read `blocklist_enabled()` (`&tr_session`,
  shared: compatible with the shared field borrow). setSettings__2 holds only owned copies of the settings (session.300)
  across the emit.
- setSettings: every access is a raw place or a statement-scoped borrow; across setSettings__2, alt load and the rpc
  server calls no `&mut tr_session` is live. The `&mut tr_rpc_server` from `as_deref_mut()` points into the box's heap
  allocation, not the session; `start_server` reading `(*self.session).event_base()` does not touch it (pre-existing,
  and less aliasing than before, when the whole `&mut self` was live).
- Alt-speeds mediator path (session_alt_speeds.rs:557-566 -> set_active__2 :668-684 -> session.rs:6207
  `tr_session__AltSpeedMediator::is_active_changed` -> inline `run_in_session_thread` -> `(*session).update_bandwidth`
  `&mut tr_session` + `alt_speed_active_changed_func_`): before S3, load's protected `&mut tr_session_alt_speeds` was
  live while update_bandwidth formed `&mut tr_session` over the inline field (the UB the Miri test reproduces). After
  S3, no protected reference to the alt-speeds object or the session is live: load's `this` is a raw field pointer of
  the root (`addr_of_mut!`, no retag), set_active__2 borrows only the owned mediator box (heap). Remaining
  `(*this).update_scheduler()` `&mut self` across check_scheduler -> set_active is item 32, LEFT (RW-19b), as recorded
  in session_alt_speeds.008.
- initImpl: the head's `&mut` ends with its statement; setSettings gets the root; tr_utp_init stores the root
  (provenance C3 holds for the utp user data read back by the accept callback). The head's own `&mut self` across the
  blocklists load emit is item 35 (LEFT, recorded).
- Not fixed in S3 by design: the wrapper `set_blocklist_enabled(&mut self)` still holds `&mut tr_session` across
  `emit_changed` for the RPC row and session_test.rs:382 (S6). See LOW-1.

### 3. No behaviour change
- Emit order: settings write, every setEnabled, one emit, then the rw18 trace: same at all three sites.
- Alt-speed callback values: load's statement order unchanged; G2 `rw19_session_set_alt_callback_sees_new_limit_old_rpc`
  passes on 930b3d29 in each mutation run (ci-logs/A88-S3-mutations.log: 11 ok outside the killed golden).
- Site mutations (ci-logs/A88-S3-mutations.log): M1c at session.rs:7509, M1e at :5541, M1f at :2286; I checked each
  line on 930b3d29 is exactly the `emit_changed()` of the named site. Each rc 101 with exactly one failure: M1c only
  G1a (`[]`), M1e only G1b, M1f only G1c; the other 11 rw19 tests (incl. both Miri tests) pass. Kill-by-own-golden holds.
- Filter set 274/0 before and after with identical name lists (note); no log committed for that run, the mutation
  log's 11 passes confirm the unmutated rw19 goldens on this commit.

### 4. Miri
- Base (ci-logs/A88-S0-miri-base.log, 35138a48): both tests fail with "strongly protected" Stacked Borrows UB whose
  stack runs through exactly the S3 call lines (rw18_regress.rs:1128 `set_enabled(&mut self)`, :1174 `load(&mut self)`).
- S3 (ci-logs/A88-S3-miri.log): `failing rows=0 known=0 xargs_rc=0`, which is miri.sh's exit condition
  (scripts/miri.sh:99), so rc 0; the summary's new rows are the 2 `clean` (the 4 UB rows are the two earlier base runs
  in the appended results file). The tests exercise the UB S3 removes: the observer/mediator read the owner through a
  raw root while the emit/forced set_active runs; only the receiver form of the call line changed.

### 5. Changed existing test lines (D-697)
All three are listed in the note with before/after and reason, and are the lines the design names (sec. 3, S3 bullet):
- rw18_regress.rs:95 `(*sp.get()).setSettings(..)` -> `tr_session::setSettings(sp.get(), ..)`: forced by the raw
  receiver; same call, existing block.
- rw18_regress.rs:1128 `(*bl).set_enabled(true)` -> `set_enabled_quiet(true); emit_changed()` (rustfmt spreads it over
  :1128-1131): the S3 call line of the Miri test; same block.
- rw18_regress.rs:1174 `(*p).load(settings)` -> `tr_session_alt_speeds::load(p, settings)`: the S3 call line; same
  block. No assertion or expectation changed; no test removed. Justified.

### 6. Unsafe (count-unsafe.sh read; run on `git archive` copies of both commits, no build)
| commit | total | production | tests | rc |
|---|---|---|---|---|
| 35138a48 | 1824 | 1228 | 596 | 0 |
| 930b3d29 | 1825 | 1229 | 596 | 0 |
Only per-file change: session_alt_speeds.rs 7 -> 8 (load `unsafe fn`, its one block replacing the old set_active__2
block). session.rs 268 -> 268: setSettings `unsafe fn` +1 (its block = the old setSettings__2 block), initImpl's utp
block -1 (call merged into the caller's existing block). Booked per D-685/C5: +1 +1 + merge 0 = **+2**, measured **+1**
(review r3 L3 predicted it); tests 0. Every new keyword is counted; no merge booked as removal. Within the design row
(+2 / 0..+1). Confirmed. Every `unsafe` has its SAFETY line (rc 0).

### 7. Records
- DEV blocklist.107 (blocklist.rs:1225, :1237; blocklist.cc:505, :512), session.609 (session.rs:2282, :2289, :5536,
  :7504; session.h:739, session.cc:839, :1858), session.610 (:4936, :5224, :5267; session.cc:613, :754, :778),
  session.611 (:5307; session.cc:784), session_alt_speeds.008 (session_alt_speeds.rs:552; session-alt-speeds.cc:22):
  every Rust line is the row's `[deviation: ..]` tag on 930b3d29, every upstream line is the named statement, each id
  occurs once, text matches the code. Accurate.
- D-9430: in COORD 88's range, once; figures (p 1228 -> 1229 measured, booked +2; 3/3 killed; Miri rc 0), L2 reading
  and L5 item 35 match the logs and the code. Accurate.

## Findings

### LOW-1. The kept wrapper does not say it is still the unsound form
session.rs:2282-2284: the comment says the raw callers avoid a live `&mut tr_session` across the emit, but not that
the wrapper itself still holds `&mut self` (the whole session, protected) across `self.blocklists_.emit_changed()`,
while the peer manager observer reads `(*self.torrents_)` through its stored pointer (the D-19008 shape, reached from
rpcimpl.rs:1845 and session_test.rs:382). Required change (comment only; may land with S6, which removes the wrapper):
add "its own `&mut self` is still live across the emit (item 9, RPC part, fixed in S6)" to that comment.

## Notes (no change required)
- The mutation driver `target/s3/mut3.py` is not committed; the log shows each mutated line number and diffstat, and
  the lines were checked on 930b3d29 (sec. 3), so the evidence stands.
