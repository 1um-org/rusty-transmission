# RW-19b S7b code review (95-RS7b): commit e95bd18f

Reviewer 95-RS7b (read-only, no builds). Inputs: `git show e95bd18f`; design `RW-19b-S7-design.md` r3 (sec. 0, 2 rows
3/6/7/8/9/12, sec. 2.1, sec. 3, sec. 4 row S7b and F9, sec. 5 G24c/G24f/G24g/MB86, sec. 6); note `RW-19b-S7b-note.md`;
S7a review `RW-19b-code-review-S7a.md` (branch A95-RS7a, 32040efe) N1 and N3; DECISIONS D-19045, D-19050; logs
`ci-logs/A95-S7b-{before,after,checks,fmt,mutations}.log`. Lines are of e95bd18f, `crates/libtransmission/src/`.

## Verdict: FIX (two findings, both text in the note / SAFETY comment, or a 0-unsafe gone check; no code defect found)

## Findings
- **F1 (S7a N3 not addressed).** torrent.rs:4842 `start_by_id(..)` in `on_metainfo_completed`, then `false` (:4853);
  both callers touch the torrent after a `false` return: init_start_decision_ :5121 (`(*this).is_done()`, `date_done_`)
  and set_metainfo_raw :5216 (`on_announce_list_changed`). The fn's `# Safety` (:4796-4797: "the caller does not touch
  it after a `true` return") and body SAFETY (:4800-4802: "none is live at .. start_by_id") imply the torrent is live
  after `false`, but neither the SAFETY text nor the note gives the trace, and no gone check was added. The task (S7a
  review N3) asked S7b to do one of the two. Fix, either:
  (a) record the trace (SAFETY at :4800 and the note): the `start_by_id` branch is only reached in the seed branch right
  after the inlined recheck set `completeness_` from `completion_.status()`; `start_in_session_thread` runs only
  `create_empty_files` before its own recheck (torrent.rs:4366ff), so that recheck sees no change and runs no
  completeness callback (no free); the verify branch (`tr_torrentVerify` -> `verify_by_id`: stop + verify queue, a
  removed queued verify does not recheck, K4) frees nothing; upstream has the same shape; or
  (b) add the gone check (0 unsafe, inside the existing block, no new effect): `let reg = (*this).registration();
  tr_torrent::start_by_id(..); if tr_torrent::registered_torrent_gone(reg) { return true; }`, with a torrent.590 tag
  and one line in the CORRECTION torrent.590 row.
- **F2 (S7a N1 status not stated).** The note does not say which N1 paths S7b closes and which stay open; the batch
  gate depends on it (S7a review N1: "the batch must not land with S7a alone"). Add one line to the note: closed by S7b
  are `on_metainfo_completed` (raw; whole caller chain raw: init_start_decision_ :5097, set_metainfo_raw :5212 <-
  set_metainfo :5188 <- tr_torrentSetMetainfoFromFile :3376 and torrent_magnet.rs:639) and tr_torrentSetDownloadDir
  (:5521, was a protected `&mut` across verify_by_id's table writes and the BUG-86 free); left for S7d:
  tr_torrentStart :6103 and tr_torrentStartNow :6117 (`tor: &mut tr_torrent` -> `start_by_id`); for S7e:
  tr_torrentSetFileDLs; for S8: `stop_mut` (inout.rs:578) and `do_idle_work`.

## N1 / N3 status
- N1: closed for on_metainfo_completed (and, beyond N1's list, tr_torrentSetDownloadDir); open for tr_torrentStart /
  tr_torrentStartNow (S7d), SetFileDLs (S7e). Checked: no `&mut tr_torrent` caller of the changed fns remains (grep:
  only :5097, :5212, :5355, :5536 and the two test lines).
- N3: not recorded, no gone check (F1). My trace (F1 (a)) finds it not reachable on a traced path, so it is a record
  gap, not a use after free.

## Soundness (accepted apart from F1)
- set_download_dir (:7494, `pub(crate) unsafe fn`, `# Safety`, one body block): every `(*this)` / `&mut *this`
  (`set_local_error_if_files_disappeared`, :7540, no re-entry) is statement-scoped; nothing is live at
  `tr_torrentVerify(this)`, `recheck_completeness_queued(this)`, `emit_pending_signals(this)`; after
  `registered_torrent_gone(reg)` only `return`. Callers: tr_torrentSetDownloadDir :5536 (raw, `tr_isTorrent_ptr`
  passed), set_location_in_session_thread :5355 (table pointer, `is_new_torrent` false: no verify, no recheck, no free).
- on_metainfo_completed (:4799): same pattern; `callScriptIfEnabled(&*this, ..)` ends with its statement; gone ->
  `return true` before the `date_done_` store.
- set_metainfo_raw tail (:5205-5219): set_dirty, mark_edited statement-scoped; nothing after `return true`.
- tr_torrentSetDownloadDir (:5521): block-local `tr_isTorrent` over `tr_isTorrent_ptr` (null tor or null session ->
  logged return, as tr_torrentStop / tr_torrentVerify); the `operator_ne__2` reborrow ends before the call.
- No `Box` / `&mut` parameter remains protected across a path that may free on set_download_dir, on_metainfo_completed,
  set_metainfo_raw's tail, the inlined recheck or tr_torrentSetDownloadDir.

## Order of effects and structure (accepted)
- set_download_dir: assign, mark_edited, set_dirty, refresh_current_dir, then verify | (set_has_all, registration,
  recheck_queued, gone, drain, date_done_) | files-disappeared + clear: same statements, same order as the base;
  verify_mut -> tr_torrentVerify has the same steps (`tr_isTorrent`, then `verify_by_id`).
- on_metainfo_completed: refresh_current_dir, script, verify | (set_has_all, inlined recheck, date_done_,
  start_by_id | stop_soon): unchanged. set_metainfo_raw: install, emit, session step, set_dirty, mark_edited,
  on_metainfo_completed, on_announce_list_changed: unchanged.
- D-19045/D-19050: upstream fns kept (set_download_dir, on_metainfo_completed, tr_torrentSetDownloadDir keep their names
  and bodies, `//|` lines intact, line-check OK 4171 lines); the removed fns are port helpers: `recheck_completeness`
  as a `&mut` wrapper (upstream's member body is recheck_completeness_queued + drain, still present), RW-27's
  `set_metainfo_finish_` (inlined back into upstream's set_metainfo tail) and RW-19 S6's `verify_mut`. Nothing split.

## Unsafe counts and SAFETY (accepted)
- My count from the diff: set_download_dir +2, on_metainfo_completed +2, tr_torrentSetDownloadDir +2,
  recheck_completeness -1 (its block), set_metainfo_raw 0 (block replaced), set_location 0, verify_mut 0: torrent.rs
  179 -> 184. Matches checks.log (TOTAL 1830 -> 1840, SAFETY 1887 -> 1897): production 1173 -> 1178 (+5 m, +6 booked,
  design S7b row), tests 657 -> 662 (rw18 +3, bug86 +1, torrents_test +1; design Δt +5). Every new block has a SAFETY
  line; each raw fn has `# Safety`.

## Goldens and mutations (accepted)
- G24c (rw18_regress.rs:2360), G24f (:2410), G24g (:2469) follow the hygiene rules (own statics, callback reset in the
  closure, ctor freed, dirs in the fixture dir); all three in before and after logs (586 passed, 3 ignored both; name
  lists identical, 589).
- 10/10 killed for the right reason (mutations.log): M24c/M24d base and S7b fail G24c `Some(false)` at :2374 (no verify
  queued on return); M24f base/S7b `(false, 1)` at :2443 (the head overwrote `date_done_`); M24g base/S7b
  `(true, false, 1)` at :2523 (cited :2527 after the rustfmt wrap, explained); MB86 base heap-use-after-free in
  set_download_dir :7509 (the `date_done_` store), at S7b in emit_pending_signals <- set_download_dir (the drain
  after the removed gone-return). The applied text is in the log for each run. Clean stage ASan: 9 LSan records, all
  `shim::gtest::begin` (harness class), goldens alone rc 0.

## Changed existing test lines and records (accepted)
- bug86_regress.rs:234-236 (comment text, SAFETY line, `unsafe { tr_torrentSetDownloadDir(tor, ..) }`) and
  torrents_test.rs:149-150 (SAFETY line, `&mut *orphan as *mut tr_torrent`, same form as the SetLocation line :144)
  are the only changed existing lines; both listed with reasons in the note. No test removed.
- DEVIATIONS: `CORRECTION torrent.557` matches the `[deviation: torrent.557]` tags at :4792 (on_metainfo_completed),
  :5517 (tr_torrentSetDownloadDir), :7489 (set_download_dir); `CORRECTION torrent.590` matches the tags at :4825 and
  :7525 (inlined recheck) and :5201 (set_metainfo_raw tail).

## Notes (non-blocking)
- torrent.rs:4794: "tr_torrentSetMetainfoFromFile runs on any thread without the session lock" contradicts that fn's
  own `# Safety` (:3373-3374, "the caller is on the session thread, as upstream"); the by-id argument for
  on_metainfo_completed rests on design (c). Align the wording (e.g. "its public entries carry no session lock") when
  touching F1.
- bug86_regress.rs:326 still names `set_metainfo_finish_` (stale comment in an existing test, left as the note says).
