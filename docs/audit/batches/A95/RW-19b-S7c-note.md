# RW-19b S7c (A95, coder 95-S7c)

Design: `RW-19b-S7-design.md` r3 (accepted by `RW-19b-S7-design-review-r3.md`), sec. 2 row 13 (item 36), sec. 3
(Remove body, the call-line table, the changed-line form), sec. 4 row S7c, sec. 5 G36/G36b, sec. 6 S7c list. OWNER ruling
D-19050 (form B; upstream structure kept; rpcimpl.rs: only the caller line at ~469). Base 93d07ce8 (A95-RW = S7a + S7b +
S7a review). Files, all inside the S7c list (re-located by content): `torrent.rs` (tr_torrentRemove), `rpcimpl.rs` (the
one caller line, :469), `announcer.rs` (the uns03 golden call, :4166), `tools/difftest/src/bin/difftest_peer/
session_modes.rs` (remove_torrent, :197-200), the Remove call lines of 18 test files (c30_tor_regress.rs:61 not touched),
`tests/rw18_regress.rs` (goldens appended). No file outside the list was needed: `scripts/dev.sh cargo check --workspace
--tests` rc 0, no warning (tools/difftest is a workspace member; `cargo check -p difftest --all-targets` rc 0).

## Form (lines of this commit)
- **tr_torrentRemove** (torrent.rs:4625, `pub unsafe fn tr_torrentRemove(tor: *mut tr_torrent, delete_flag, delete_func,
  delete_user_data)`, `# Safety`: null or live, unreferenced; may be freed before return): the tr_torrentStop form. A
  block-local `tr_isTorrent(*const tr_torrent)` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text (the
  null-session orphan of torrents_test still logs once); then one block `let (session, id) = unsafe { (*tor).is_deleting_
  = true; ((*tor).session, (*tor).id()) };` (design sec. 3); the SendPtr line and the `run_for_torrent_with` call are
  unchanged. The former `let (session, id) = (tor.session, tor.id());` line is merged into the block (it read the same
  two fields after the store; reading them inside the block before `SendPtr::new` changes no effect: SendPtr::new only
  wraps the user pointer). Order of effects unchanged: tr_isTorrent test, is_deleting_ store, the removal (inline on the
  session thread, queued elsewhere).
- **rpcimpl.rs:471** torrentRemove: `unsafe { tr_torrentRemove(tor, delete_flag, None, null) }` with a `// SAFETY:` line;
  `tor` is the pointer `find_live_torrent` returned on the line above (BUG-86c re-find unchanged). Nothing else in
  rpcimpl.rs changed.
- **announcer.rs:4167** (in the `#[cfg(test)] mod uns03_golden`, counted as production, K8): the same block form.
- **difftest session_modes.rs:194-203** remove_torrent: the `&mut *tor_ptr.get()` reference is gone; one block holds the
  info-hash read `*(*tor).info_hash()` (statement-scoped) and `tr_torrentRemove(tor, ..)`. One block for one block
  (difftest is not counted by count-unsafe.sh).

## SAFETY reasoning
- tr_torrentRemove: `tor` passed `tr_isTorrent` (non-null, with a session) and the contract says it is live with no
  reference live; the block's reborrows end with the block, before `run_for_torrent_with`, which on the session thread
  runs tr_torrentRemoveInSessionThread inline and frees the torrent; nothing of `tor` is touched after that call (the
  closure gets the table pointer by id).
- Callers: rpcimpl (found live by id on the session thread, nothing read after), the announcer golden and every test
  line (a live fixture torrent, no reference to it live across the call; afterwards only by-id lookups), difftest (the
  info-hash reborrow ends before the call).

## Goldens (tests/rw18_regress.rs, appended; filter `rw19b_remove`)
Same rules and fixture as S7a/S7b (`rw19b_s7_torrent`; one session-thread closure each, one `unsafe` block, snapshot
returned, asserts on the test thread; the removed torrent only looked up by id; nothing leaked; session closed by
`rw19_stop`). The call line inside each closure was `tr_torrentRemove(&mut *t, ..)` on the tip and is
`tr_torrentRemove(t, ..)` at this stage (design sec. 5: changes text at its sub-stage, Δ0).
| golden | line | steps | expected |
|---|---|---|---|
| G36 `rw19b_remove_on_session_thread_is_inline` | 2545 | id, `tr_torrentRemove(t, false, ..)` in the closure | `torrents_.get(id).is_null()` = true |
| G36b `rw19b_remove_marks_deleting_before_inline_free` | 2567 | `set_dirty(true)`, `save_resume_file()`, resume path (`resume_file()`), exists before, `tr_torrentRemove(t, false, ..)` | (before, after, gone) = (true, false, true) |
Both pass on the tip (93d07ce8 + goldens; `ci-logs/A95-S7c-before.log`) and on this commit (`ci-logs/A95-S7c-after.log`);
under the container ASan (scripts/asan.sh's flags, `target/s7scratch/asan1.sh`) they are clean (rc 0) on both trees
(`ci-logs/A95-S7c-mutations.log`).

## Mutations (`ci-logs/A95-S7c-mutations.log`; Linux dev container; killed 6/6)
| run | tree | mutation | result |
|---|---|---|---|
| M36 | tip | tr_torrentRemove: `run_for_torrent_with` queued (`queue_session_thread`) | killed: G36 false, G36b (true, true, false); rc 101 |
| M36b | tip | the `is_deleting_` store moved below `run_for_torrent_with` | killed: G36b (true, true, true); rc 101 |
| M36b | tip, ASan | as above | killed: heap-use-after-free in tr_torrentRemove (the late store) |
| M36 | S7c | as M36 tip | killed: G36 false, G36b (true, true, false); rc 101 |
| M36b | S7c | the store moved out of the block below `run_for_torrent_with` | killed: G36b (true, true, true); rc 101 |
| M36b | S7c, ASan | as above | killed: heap-use-after-free in tr_torrentRemove (torrent.rs:4650, the late store) |
Applied by `target/s7scratch/mut7c.py` (exact text); tip runs restored with `git checkout -- torrent.rs`, stage runs from
the saved stage copy `target/s7scratch/torrent.rs.s7c` (`cmp` equal). The tip ASan runs used the tip tree (stage edits
saved as a patch, the 22 files checked out, the goldens re-appended in their tip form, the patch re-applied; `cmp` equal).
The assert lines the log cites (rw18_regress.rs:2556/2586 on the tip, 2557/2587 at the stage) are 2557 and 2587 in this
commit.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 bug86 torrents bug01 rw10 rw20 rw20b c30 c40 rename announcer rpc rs06 rs07b magnet peer_msgs
handshake` (the task's set plus the design's filter set; `rw19b` is inside `rw19`, peer_mgr_wishlist inside `peer_mgr`):
- before (93d07ce8 + the two goldens): `test result: ok. 588 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered out`
  (`ci-logs/A95-S7c-before.log`).
- after (this commit): `test result: ok. 588 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered out` (`ci-logs/A95-S7c-after.log`). Sorted name lists identical, 591 each (588 ok + 3
  ignored).
- difftest: `scripts/dev.sh cargo check -p difftest --all-targets` rc 0 (`ci-logs/A95-S7c-checks.log`).

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S7c-fmt.log`; one rustfmt wrap of the c37 closure applied by hand);
`python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1879 DEV rows, 295 WITHDRAWN, active 1584, findings
0`); line-check torrent.rs OK (2 sections, 4171 lines: every `//|` line kept); `scripts/count-unsafe.sh` rc 0. Output:
`ci-logs/A95-S7c-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 93d07ce8 -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 184 -> 186 (tr_torrentRemove `unsafe fn` + block, +2); rpcimpl.rs 23 -> 24 (+1); announcer.rs 64 -> 65 (+1).
- Production 1178 -> 1182: **+4 measured, +4 booked** (design S7c +4 booked, +4 m).
- Tests 662 -> 727: +65 = 63 changed call lines + 2 golden closures (design Δt +64: 62 call lines + G36 + G36b; the extra
  line is rw18_regress.rs:2264, the G24k completeness callback S7a added after the design's grep, see DEVIATIONS below).
  Per file: peer_msgs_test 8 -> 35, announcer_test 5 -> 17, rw15a 4 -> 10, rw20b 2 -> 5, move_test 16 -> 18, rw18 80 ->
  81 + 2 goldens, and +1 each in torrents_test, rw27, rw20c, rw15b, rs07b (0 -> 1), rs06 (0 -> 1), rpc_test, rename_test,
  peer_mgr_wishlist_test, c40, c37, bug86. TOTAL 1842 (tip + goldens) -> 1909.

## Records
- DEVIATIONS.md (appended): `CORRECTION torrent.557` (tr_torrentRemove raw; callers; difftest).
- No DECISIONS line (COORD).

## Changed lines of existing tests (D-697; OWNER: by pattern with counts and files)
Reason for every line: `tr_torrentRemove` takes `tor: *mut tr_torrent` as a `pub unsafe fn` (design sec. 3, item 36); the
same torrent is removed with the same arguments on the same thread, and nothing else in the test changes. No test
removed, no assertion changed. Line numbers are the tip's (93d07ce8).
- **Pattern P1** (60 lines): `[crate::torrent::]tr_torrentRemove(torr_mut(X), A, None, std::ptr::null_mut());` ->
  `// SAFETY: X is a live torrent of the test with no reference to it live across the call (the fn's contract)` +
  `unsafe { [crate::torrent::]tr_torrentRemove(X, A, None, std::ptr::null_mut()) };` (applied by
  `target/s7scratch/stage7c.py`, one regex):
  peer_msgs_test.rs 27 (131, 368, 379, 393, 405, 417, 429, 454, 468, 552, 564, 573, 586, 602, 624, 637, 703, 734, 765,
  799, 822, 840, 857, 873, 891, 906, 939); announcer_test.rs 12 (495, 515, 532, 549, 570, 587, 683, 736, 787, 817, 850,
  877); rw15a_regress.rs 6 (108, 147, 161, 177, 184, 268); rw20b_regress.rs 3 (125, 176, 210); move_test.rs 2 (306, 407);
  1 each: bug86_regress.rs 90, c40_regress.rs 171, peer_mgr_wishlist_test.rs 4169, rename_test.rs 78, rpc_test.rs 55
  (`self.0`, RemoveTorrentGuard::drop), rs06_rpcimpl_golden.rs 227, rs07b_trackerstats_golden.rs 158, rw15b_regress.rs
  108, rw20c_regress.rs 207, rw18_regress.rs 2264 (S7a's G24k completeness callback; see DEVIATIONS).
- **Pattern P2** (1 line): torrents_test.rs:138 `tr_torrentRemove(&mut orphan, ..);` -> `// SAFETY: orphan is a live
  local torrent with a null session (..)` + `unsafe { tr_torrentRemove(&mut *orphan as *mut tr_torrent, ..) };` (the S7b
  SetDownloadDir form of the same test): the null-session check still logs once.
- **Pattern P3** (1 call, 6 lines): rw27_regress.rs:429-436, the multi-line `on_session(session, move || {
  tr_torrentRemove(torr_mut(p as *mut tr_torrent), false, None, null) })` -> `// SAFETY: ..` + `on_session(session, move
  || unsafe { tr_torrentRemove(p as *mut tr_torrent, false, None, null) })`.
- **Pattern P4** (1 call): c37_regress.rs:209-211, `steps(Box::new(|t| { tr_torrentRemove(torr_mut(t), ..) }))` ->
  `// SAFETY: ..` + `steps(Box::new(|t| unsafe { tr_torrentRemove(t, ..) }))` (the tr_torrentStop step above it has the
  same form).
- Not touched: c30_tor_regress.rs:61 (already inside an `unsafe` block; `torr_mut(tor)` coerces to `*mut`). The `//|`
  upstream comment lines (move_test, rename_test, torrents_test, rpc_test) are unchanged.
- rw18_regress.rs: additions only besides 2264; inside the new G36/G36b closures `tr_torrentRemove(&mut *t, ..)` (as
  written and run on the tip) -> `tr_torrentRemove(t, ..)` at this stage (Δ0).

## DEVIATIONS from the design
- Test call lines 63, not 62 (Δt +65, not +64): rw18_regress.rs:2264 (`rw19b_g24k_completeness`, S7a's G24k golden, landed
  after the design's grep at e0d5c7b0) calls tr_torrentRemove and changes with pattern P1. rw18_regress.rs is in the S7c
  file list (append); production is unaffected.
- The design's sec. 3 count "63 (18)" incl. c30 matches the 62 changed lines + c30:61 at e0d5c7b0; the rw20b, rw15a,
  announcer_test and peer_msgs_test counts are as the design names.
