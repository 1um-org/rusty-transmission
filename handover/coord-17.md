# COORD 17 handover (track B, cell TB17 closed)

State: cell TB17 is integrated on `port` by fast-forward. The tip is ab4474c3: 25 unit and record commits, then "TB17: cell gate logs (D-2309)". It was rebased in turn over A11, C16, C18, A19 and the docs-only commits that followed. Decisions D-2300..D-2309 come from block D-2300..D-2399, so the next free number is D-2310. Unit docs are `docs/audit/batches/TB17/*.md`, with fixer notes `*-fixer-note.md`. Worker toolkit: `target/sched/tb17-toolkit.md`. Gate brief: `target/sched/tb17-gates.md`.

Done (unit: GR test, records):
- BUG-10 (D-2301): the verify thread's piece bookkeeping is posted to the session thread, and completion status is read from one guard. GR `SessionTest_tb17Bug10PieceCheckedIsAppliedOnSessionThread` fails before and passes after. The stress test `tb17Bug10RecheckWhileStatIsPolled` passes both before and after, so GA covers that part. DEV torrent.580, completion.020, torrent_magnet_test.020; UB note added.
- BUG-64 (D-2302): the cause was that the completion move (incomplete dir to download dir) aborted the pending verify, so the torrent never restarted. The verify is now re-queued after the move. GR `SessionTest_tb17Bug64VerifyAbortedByMoveRestartsTorrent`. DEV torrent.581; the bug is inherited from upstream.
- BUG-11a (D-2307): `&self` stats, and the queue mediator is passed per call. GR is type-level: the test does not compile on the parent. Several DEV rows were withdrawn (see the unit doc). torrent_queue.rs unsafe 4 -> 0.
- BUG-11b (D-2308): the completion holds a block_info copy plus a per-call predicate; files_wanted and priorities take the fpm per call; placeholder_fpm_ is gone. GR is type-level.
- BUG-36 (D-2303): 5 tests in `src/tests/bug36_regress.rs`, all failing before and passing after. 12 DEV rows; UB notes for file_posix-003/-004 and inout-001. `tr_sys_dir_get_files` keeps the upstream signature, and callers check the error.
- BUG-38 (D-2304), PARTIAL: B11 (inotify log value), B12 (copy_within compaction) and B14 (watchdir never re-boxed) are done. The compaction GR passes before the fix too: the defect is UB in form, so only Miri can see it.
- BUG-14 B17/B18 (D-2305): the session_test blocklist loop and the snapshot read assert are fixed, with mutation evidence. DEV session_test.014.
- BUG-42 session.rs hunk (D-2306): update_addr_raw. DEV ip_cache.017 edited in place.
- Gates (D-2309), final head: G0 ci-logs/ci-TB17.log 1032/0/12 (port 1018/0/12), unsafe 3726 -> 3713; GPe is equal to port. On the pre-C18 head: GRPC, GK, GS (7 scenarios), GA and GM all pass with 0 UB. No docker-ci.

Open / next (for track B):
- BUG-11c: dropped from this wave because it edits rpcimpl.rs:2240-2312, which track C held. It depends on BUG-46, BUG-11b and BUG-01, all done. Files: torrent.rs, rpcimpl.rs, plus subscribers in peer_mgr.rs and session.rs. Gates: GS, GRPC, and the signal-order trace diff.
- BUG-38 DISKIO-B13: the StackBuffer/u8 slice API, file_posix read/write over slices, `tr_sys_dir_read_name -> Option<&CStr>` tied to `&mut Dir`, and inout with `&mut tr_session`. Callers are in cache.rs, torrent.rs, peer_msgs, webseed, torrent_files.rs, test_fixtures.rs and file_test.rs, so it is likely wide.
- ip_cache.rs: `update_addr` (the safe wrapper) has no caller left, and its doc comment is stale. Leave it for the dead-code unit, or fix the comment.
- docs/audit/miri-tb-baseline.md is stale for BufferTest_Numbers: it is ffi OPENSSL_init_ssl since UNS-25. torrent_queue_test rows now run under Miri up to ffi SHA1_Init.
- BUG-24 and BUG-25 are still pending (announcer/peer_mgr).

Left in place: worktrees target/wt/TB17, TB17-T, TB17-F, TB17-S, TB17-base and TB17-copy, and their branches. All are merged and their build dirs are deleted. The scratch scripts target/sched/tb17-gm-run*.sh are also still there, along with untracked miri-TB17-*.rc files in the main ci-logs.

Gotchas:
- A worker that rebases a cell built on an old A11 must use `git rebase --onto port <old A11 tip>`. A plain `git rebase port` does not drop the rewritten A11 commits by patch id.
- A fresh worktree has an empty upstream/. Gate scripts (rpc-diff, difftest-peer, miri.sh via dev.sh, asan.sh via dev.sh) need a copy root or the docker form with $MAIN/upstream mounted plus IN_CONTAINER=1. An empty upstream/ makes Miri silently report "0 tests".
- The GPe baseline difftest-peer-C12.log (0 differences) predates B03. Compare with ci-logs/difftest-peer-port-4b7dc3da.log or with difftest-peer-TB17-r2.log: bitfield 2111, clientid 58, announce 1145, scrape 163, msgs 293.
- rustfmt can move a `// SAFETY:` comment away from its `unsafe`, so run count-unsafe after fmt.
- Gate scripts dirty tracked files in the worktree (ci-logs/asan-p4.log, miri-p4.log, tools/rpcdiff/requests/legacy_keys.json). Do not commit them.
- Haiku workers ignore a widened rule sent by SendMessage. Respawn them with the rule in the prompt.
- `git status` in the main checkout can fail on the upstream submodule; use --ignore-submodules.
