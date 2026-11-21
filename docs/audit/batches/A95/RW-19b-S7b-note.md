# RW-19b S7b (A95, coder 95-S7b)

Design: `RW-19b-S7-design.md` r3 (accepted by `RW-19b-S7-design-review-r3.md`), sec. 2 rows 3, 6, 7, 8, 9, 12, sec. 2.1
(set_download_dir, on_metainfo_completed, set_metainfo_raw), sec. 3 (SetDownloadDir), sec. 4 row S7b, sec. 5 G24c/G24f/G24g
(+ MB86), sec. 6 S7b list. OWNER ruling D-19050 (form B: no F5 split of set_download_dir, no new lock; upstream's function
structure and order of effects kept; no function dropped or split beyond the design's inlines of private helpers). Base
2dceb5d6 (A95-RW = S7a). Files, all inside the S7b list (torrent.rs re-located by content after S5, S6, S7a):
`torrent.rs`, `tests/bug86_regress.rs` (one call, :235), `tests/torrents_test.rs` (one call, :149), `tests/rw18_regress.rs`
(goldens appended). No file outside the list was needed: `scripts/dev.sh cargo check --workspace --tests` rc 0, no
warning (rpcimpl.rs, session.rs, inout.rs untouched; no caller of the changed fns outside torrent.rs and the two tests).

## Forms (lines of this commit)
- **set_download_dir** (torrent.rs:7494, `pub(crate) unsafe fn set_download_dir(this: *mut tr_torrent, path, is_new_torrent)`,
  `# Safety`, one body block): upstream's statements on `(*this)` in the same order; `tr_torrentVerify(this)` for
  `verify_mut()`; the recheck inlined as `let reg = (*this).registration(); tr_torrent::recheck_completeness_queued(this);
  if tr_torrent::registered_torrent_gone(reg) { return; } tr_torrent::emit_pending_signals(this);` (the removed wrapper's
  body, same order), then `date_done_ = date_added_`; `set_local_error_if_files_disappeared(&mut *this, None)`
  statement-scoped. Not by id (design (c)): the public entry runs on any thread without the session lock.
- **on_metainfo_completed** (:4799, `pub(crate) unsafe fn on_metainfo_completed(this: *mut tr_torrent) -> bool`, `# Safety`,
  one body block): refresh_current_dir, callScriptIfEnabled(`&*this`), `tr_torrentVerify(this)`, or set_has_all + the
  recheck inline as above (gone -> `return true`), `date_done_ = date_added_`, `start_by_id((*this).session, (*this).id(),
  ..)` / `stop_soon()`. Callers: init_start_decision_ :5097 and set_metainfo_raw :5212 pass `this`.
- **recheck_completeness(&mut self)** removed (the `&mut` wrapper; :2921 comment names where it went). Its only callers
  were the two fns above.
- **set_metainfo_finish_(&mut self)** removed; its statements (with their `//|` lines) are set_metainfo_raw's last block
  (:5195-5218): set_dirty, mark_edited, `if tr_torrent::on_metainfo_completed(this) { return true; }`,
  on_announce_list_changed, `false`.
- **verify_mut(&mut self)** removed (:6146 comment); its last callers were set_download_dir and on_metainfo_completed.
- **tr_torrentSetDownloadDir** (:5521, `pub unsafe fn(tor: *mut tr_torrent, path)`, the tr_torrentStop form): block-local
  `tr_isTorrent` over `tr_isTorrent_ptr` (keeps the logged `tr_isTorrent(tor)` text), then one block: the
  `download_dir_ != path` test and `tr_torrent::set_download_dir(tor, path, true)`.
- set_location_in_session_thread :5355: `tr_torrent::set_download_dir(tor, path, false)` (inside its existing block).
- Order of effects: unchanged on every path (same statements, same order; only receivers and the inlined bodies).

## SAFETY reasoning per site
- set_download_dir / on_metainfo_completed: contract (`# Safety`): live torrent, no reference to it live; every `(*this)`
  / `&*this` / `&mut *this` reborrow ends with its statement, none is live at tr_torrentVerify (re-enters by id, inline on
  the session thread), recheck_completeness_queued (may free through the completeness callback), emit_pending_signals or
  start_by_id; after the BUG-86 gone check reports the torrent freed, nothing of it is touched. Callers: the public entries
  (user pointer, `tr_isTorrent` passed), set_location_in_session_thread (table pointer, `is_new_torrent` false: no free,
  K4), init_start_decision_ (the init root), set_metainfo_raw (raw caller pointer, no reference live).
- set_metainfo_raw tail block: the same; nothing after a `true` return.
- tr_torrentSetDownloadDir: `tr_isTorrent` passed, so `tor` is a live torrent with a session; the comparison's reborrow
  ends with its statement.

## Goldens (tests/rw18_regress.rs, appended; filter `rw19b`)
Same rules and fixture as S7a (`rw19b_s7_torrent`; one session-thread closure each, one `unsafe` block, snapshot returned,
asserts on the test thread; own statics; the completeness callback set and reset to None in the closure; paths owned by
the closure; ctor freed; session closed by `rw19_stop`; dirs inside the fixture's own dir).
| golden | line | steps | expected |
|---|---|---|---|
| G24c `rw19b_set_download_dir_verifies_inline` | 2360 | partial torrent (a corrupt), `tr_torrentSetDownloadDir` to an empty new dir (not a seed) | `verify_state_ != None`: true |
| G24f `rw19b_set_download_dir_date_done_after_recheck` | 2410 | complete torrent; data moved to a new dir, mtimes now-7200 (`rw19b_age_files`); `date_added_ = tr_time()-3600`, `completeness_ = TR_LEECH`, counting callback; `tr_torrentSetDownloadDir(new dir)` | (date_done_ == date_added_, hits) = (true, 1) |
| G24g `rw19b_metainfo_completed_date_done_after_recheck` | 2469 | two-file zero data, mtimes now-7200; magnet torrent of its info hash (`metainfo.base.magnet()`), paused; `date_added_ = tr_time()-3600`, counting callback; `tr_torrentSetMetainfoFromFile` (call line only) | (returned true, date_done_ == date_added_, hits) = (true, true, 1) |
All three pass on 2dceb5d6 (before log) and on this commit (after log); under the container ASan (scripts/asan.sh's
flags, `target/s7scratch/asan1.sh`) they are clean (rc 0) on both trees.

## Mutations (`ci-logs/A95-S7b-mutations.log`; Linux dev container; killed 10/10)
| run | tree | mutation | result |
|---|---|---|---|
| M24c | base | set_download_dir: `verify_mut()` removed | killed: G24c false, rc 101 |
| M24d | base | set_download_dir: the verify queued (`queue_session_thread`) | killed: G24c false, rc 101 |
| M24f | base | set_download_dir: `date_done_ = date_added_` above the recheck | killed: G24f (false, 1), rc 101 |
| M24g | base | on_metainfo_completed: the same store above the recheck | killed: G24g (true, false, 1), rc 101 |
| MB86 | base, ASan | set_download_dir: the BUG-86 gone-return after recheck_completeness removed | killed: bug86_set_download_dir heap-use-after-free in set_download_dir |
| M24d | S7b | `tr_torrentVerify(this)` queued | killed: G24c false, rc 101 |
| M24c | S7b | `tr_torrentVerify(this)` removed | killed: G24c false, rc 101 |
| M24f | S7b | store above the inlined recheck in set_download_dir | killed: G24f (false, 1), rc 101 |
| M24g | S7b | store above the inlined recheck in on_metainfo_completed | killed: G24g (true, false, 1), rc 101 |
| MB86 | S7b, ASan | the gone-return of the inlined recheck removed | killed: heap-use-after-free in emit_pending_signals <- set_download_dir |
Each mutation was applied by `target/s7scratch/mut7b.py` (exact text); base runs restored with `git checkout --
torrent.rs`, stage runs from the saved stage copy `target/s7scratch/torrent.rs.s7b` (`cmp` equal). The assert lines the
log cites (rw18_regress.rs:2443, :2523) are :2443 and :2527 in this commit: one assert of G24f was re-wrapped by rustfmt
after the runs (text only). The clean stage ASan run of the goldens with the three bug86 SetDownloadDir / SetMetainfo /
TorrentNew tests reports only LeakSanitizer records, all 9 allocated in `shim::gtest::begin` (gtest.rs:640-642, harness
class, as in S7a); the goldens alone are clean (rc 0, log end).

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 bug86 torrents bug01 rw10 rw20 c30 c40 rename announcer rpc rs06 rs07b magnet peer_msgs handshake`
(the task's set plus the design's filter set; `rw19b` is inside `rw19`):
- before (2dceb5d6 + the three goldens): `test result: ok. 586 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered
  out` (`ci-logs/A95-S7b-before.log`).
- after (this commit): `test result: ok. 586 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered out` (`ci-logs/A95-S7b-after.log`). Sorted name lists identical, 589 each (586 ok + 3
  ignored).

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S7b-fmt.log`; one rustfmt wrap of a G24f assert, applied by hand);
`python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1879 DEV rows, 295 WITHDRAWN, active 1584, findings
0`); line-check torrent.rs OK (2 sections, 4171 lines: every `//|` line kept); `scripts/count-unsafe.sh` rc 0. Output:
`ci-logs/A95-S7b-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 2dceb5d6 -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 179 -> 184 (SAFETY 174 -> 179): set_download_dir `unsafe fn` + body block +2; on_metainfo_completed `unsafe
  fn` + body block +2; tr_torrentSetDownloadDir `unsafe fn` + block +2; recheck_completeness removed -1 (its block);
  set_metainfo_finish_ inline 0 (set_metainfo_raw's last block widened); verify_mut removed 0.
- Production 1173 -> 1178: **+5 measured, +6 booked** (design S7b +6 booked, +5 m).
- rw18_regress.rs 75 -> 78 (three golden closures), bug86_regress.rs 27 -> 28, torrents_test.rs 18 -> 19 (the two call
  lines). Tests 657 -> 662 (design Δt +5). TOTAL 1830 -> 1840 (SAFETY 1887 -> 1897).

## Records
- DEVIATIONS.md (appended): `CORRECTION torrent.557` (set_download_dir and on_metainfo_completed raw, verify_mut gone,
  tr_torrentSetDownloadDir raw), `CORRECTION torrent.590` (recheck_completeness wrapper inlined at its two callers,
  set_metainfo_finish_ inlined into set_metainfo_raw). Existing code comments that named the removed fns updated (the
  removed fns' places carry a one-line pointer).
- No DECISIONS line (COORD).

## Changed lines of existing tests (D-697)
- tests/bug86_regress.rs:234-236 (`bug86_set_download_dir_completeness_callback_removes_torrent`): the comment "The public
  API takes `&mut tr_torrent`" -> "takes the raw torrent"; `tr_torrentSetDownloadDir(torr_mut(tor), Some(..));` -> `// SAFETY:
  ..` + `unsafe { tr_torrentSetDownloadDir(tor, Some(..)) };`: the public fn takes `*mut tr_torrent` (design sec. 3); same
  torrent, same path, same thread.
- tests/torrents_test.rs:149-150 (`TorrentsTest`-null-session block): `tr_torrentSetDownloadDir(&mut orphan, None);` ->
  `// SAFETY: ..` + `unsafe { tr_torrentSetDownloadDir(&mut *orphan as *mut tr_torrent, None) };` (the tr_torrentSetLocation
  line above it has the same form): same orphan torrent, the null-session check still logs once.
- rw18_regress.rs: additions only; inside the new G24c/G24f closures `tr_torrentSetDownloadDir(&mut *t, ..)` (as written and
  run on the base) -> `tr_torrentSetDownloadDir(t, ..)` at this stage (design sec. 5: the entry call changes text at its
  sub-stage, Δ0). No test removed. The stale comment bug86_regress.rs:326 (names set_metainfo_finish_) is left unchanged.

## Review fixes (95-RS7b F1, F2; comments and records only, no code change)
- **F1 (S7a review N3, trace form)**: on_metainfo_completed leaves the torrent live after a `false` return (both callers,
  init_start_decision_ and set_metainfo_raw, touch it then). start_by_id is reached only in the seed branch, right after the
  inlined recheck set `completeness_` from `completion_.status()`; start_in_session_thread runs only create_empty_files
  before its own recheck, so that recheck sees no change and runs no completeness callback: nothing is freed. The verify
  branch (tr_torrentVerify -> verify_by_id: stop and verify queue; a removed queued verify does not recheck, K4) frees
  nothing. Upstream has the same shape. The trace is in the body SAFETY comment of on_metainfo_completed; no gone check added.
  Its deviation comment no longer says tr_torrentSetMetainfoFromFile "runs on any thread" (that fn's `# Safety` requires the
  session thread): it now says the public entries carry no session lock.
- **F2 (S7a review N1 status)**: closed by S7b: on_metainfo_completed (raw; whole caller chain raw: init_start_decision_,
  set_metainfo_raw <- set_metainfo <- tr_torrentSetMetainfoFromFile and torrent_magnet.rs) and tr_torrentSetDownloadDir;
  still open: tr_torrentStart / tr_torrentStartNow (`&mut tr_torrent` -> start_by_id) -> S7d, tr_torrentSetFileDLs -> S7e,
  `stop_mut` (inout.rs) and `do_idle_work` -> S8.
