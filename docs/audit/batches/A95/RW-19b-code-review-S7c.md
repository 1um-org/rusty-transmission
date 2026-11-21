# RW-19b S7c code review (A95, reviewer 95-RS7c, read-only, no builds)

Commit reviewed: 68084724 (A95-RW). Against: `RW-19b-S7-design.md` r3 (sec. 2 row 13, sec. 3 Remove row, sec. 4 S7c
row, sec. 5 G36/G36b, sec. 6 S7c list), `RW-19b-S7c-note.md`, OWNER D-19045 / D-19050 (form B, upstream structure,
order of effects, rpcimpl.rs only the caller line ~469, test unsafe "listed by pattern in the record").

## Verdict: FIX (paperwork only, F1). The code is accepted as is.

## Soundness
- `tr_torrentRemove` (torrent.rs:4625): `pub unsafe fn(tor: *mut tr_torrent, ..)` with `# Safety` (null or live,
  unreferenced, may be freed before return). Block-local `tr_isTorrent` over `tr_isTorrent_ptr` (torrent.rs:3034: null
  and null-session checks, a statement-scoped `&*tor`). One block stores `is_deleting_` and reads `session` / `id()`;
  the reborrows end with the block. After the block only `SendPtr::new(delete_user_data)` (wraps the user pointer, no
  torrent access) and `run_for_torrent_with(session, id, ..)`, which resolves the torrent by id; `tor` is never touched
  after the call that may free it. No `&mut tr_torrent` parameter is protected across the free. Upstream structure and
  order of effects kept (tr_isTorrent test, `is_deleting_ = true`, run_in_session_thread); moving the `(session, id)`
  read into the block before `SendPtr::new` has no effect.
- Production callers (grep of crates/ and tools/, `//|` excluded): exactly three.
  - rpcimpl.rs:471: `tor` comes from `find_live_torrent` (rpcimpl.rs:385, `tr_torrentFindFromId(..) -> Option<&mut>`
    cast to `*mut`, the temporary ends with the statement) on the line above, after the BUG-86c re-find; nothing reads
    `tor` after the call (the loop moves to the next id). Only this caller line changed in rpcimpl.rs (diff: 1 hunk,
    +3/-1).
  - announcer.rs:4167 (uns03 golden): last statement of the closure; the earlier `torr`/`torr_mut`/`bug23_announcer`
    references are statement temporaries.
  - tools/difftest .../session_modes.rs:197-203: the `&mut *tor_ptr.get()` is gone; the info-hash read is a
    statement-scoped reborrow before the call; only `h2` (a copy) is read afterwards.

## Tests: mechanical
- `git show 68084724 --stat`: 18 test files touched + rw18 goldens; no file deleted. Diff scan of the tests/ hunks
  (-U0): 63 removed `tr_torrentRemove` call lines, 65 added `// SAFETY:` lines (63 call sites + 2 golden closures);
  the only other removed lines are 7 (c37_regress.rs:209 closure head, rw27_regress.rs:429-435 the multi-line call),
  i.e. the call form itself. No `assert`/`EXPECT` line removed or changed; no `#[test]`/`TEST_F!` removed. Everything
  else added is the two appended goldens.
- Counts match the note: P1 60 (peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, 10 files x1
  incl. rw18:2264), P2 1 (torrents_test:139), P3 1 (rw27), P4 1 (c37) = 63. c30_tor_regress.rs:61 untouched (already
  in an `unsafe` block). Every call site checked: the removal is the last use of the pointer (end of test, Drop of
  `RemoveTorrentGuard(*mut)` in rpc_test.rs:52-56, or later by-id lookups only, rw15a:150/165).
- rw18_regress.rs:2264: the G24k completeness callback S7a added after the design's grep (e0d5c7b0); same pattern P1;
  explains tests +65 vs design +64. Listed in the note's DEVIATIONS section.

## Counts
Production +4 exact (torrent.rs 184 -> 186, rpcimpl.rs 23 -> 24, announcer.rs 64 -> 65; 1178 -> 1182; design +4
booked). Tests 662 -> 727 = +65 (63 lines + G36 + G36b); `ci-logs/A95-S7c-checks.log` before block reports 664 with
the goldens, consistent.

## Goldens and mutations (`ci-logs/A95-S7c-mutations.log`)
- M36 (queued removal), tip and stage: G36 `Some(false)` (not removed on return), G36b `(true, true, false)` (resume
  file not yet deleted, torrent still in the table): killed by the inline property, the right reason.
- M36b (late `is_deleting_` store), tip and stage (stage diff in the log, lines 180-225: store removed from the block,
  one late store after `run_for_torrent_with`): G36b `(true, true, true)`: the free ran with `is_deleting_` false, so
  `set_dirty(!is_deleting_)` kept and re-saved the resume file; the assertion fails independently of the late write.
  G36 passes (does not test the order), as designed.
- M36b under container ASan, tip and stage: heap-use-after-free in tr_torrentRemove (torrent.rs:4638 tip, :4650
  stage), freed by the inline removal: the late store on freed memory, the right reason. Unmutated ASan runs rc 0 on
  both trees. 6/6 killed.

## Findings
- **F1 (FIX, paperwork) DEVIATIONS.md:2325**: the S7c `CORRECTION torrent.557` row names the production callers but
  not the 63 changed test call lines. The task's OWNER requirement (D-19050: the test `unsafe` calls "listed by pattern
  in the record") wants DEVIATIONS and the note to list them by pattern with counts per file. The note (sec. "Changed
  lines of existing tests") does; DEVIATIONS does not, nor does it mention the extra rw18_regress.rs:2264 line. Add
  to the row (or a companion row): "Tests: 63 call lines (+65 test unsafe with G36/G36b): P1 `tr_torrentRemove(
  torr_mut(X), ..)` -> SAFETY + `unsafe { tr_torrentRemove(X, ..) }` 60 (peer_msgs_test 27, announcer_test 12, rw15a 6,
  rw20b 3, move_test 2, bug86, c40, peer_mgr_wishlist_test, rename_test, rpc_test, rs06, rs07b, rw15b, rw20c,
  rw18:2264 1 each); P2 torrents_test 1; P3 rw27 1; P4 c37 1; c30:61 unchanged; no assertion changed".

## Notes (no action)
- N1: torrents_test.rs:139 passes the null-session `orphan` where upstream passes `nullptr` (pre-existing, same form
  as S7b's SetDownloadDir line); with the raw parameter the upstream `nullptr` is now expressible. Not this stage.
- N2: design sec. 6 lists rw18_regress.rs as "(append)"; the one in-place line (2264) is the documented deviation.
