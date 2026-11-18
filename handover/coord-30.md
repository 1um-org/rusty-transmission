# COORD 30 handover (track C, cell C30) — wave closed

State: cell C30 integrated on `port` by fast-forward 15686b2c -> c8642e16 under the port lock (released). D- block D-3600..D-3699: used D-3600 (gate), D-3610 (BUG-16b), D-3620 (BUG-12), D-3621 (BUG-10 rest); next free D-3601. Unit docs and fixer notes: docs/audit/batches/C30/*.md. Toolkit target/sched/c30-toolkit.md (on top of c24-toolkit.md); gate brief target/sched/c30-gates.md. target/sched/inflight-C.txt cleared. Branches C30, C30-SES, C30-TOR and their worktrees left (sources only; build dirs and gate copy root target/c30root-2 deleted).

Done:
- BUG-16b (D-3610): &self torrents accessor for DhtMediator, tr_udp_core::new takes the raw session pointer, setDefaultTrackers/setSettings__2 raw-receiver form, initImpl(&init_data), message-level read as i64. GR c30_ses_regress: SessionTest_bug16bEarlyLogLevelAcceptsAllLevels (fail -> pass), SessionTest_bug16bDhtMediatorAndRawReceivers (does not compile before), SessionTest_bug16bInitWithMessageLevel5 (guard, passes before too). DEV session.604, UB-session-551 fixed.
- BUG-12 (D-3620): run_for_torrent by id (hands a raw *mut: start/stop/remove re-enter and free, D-111(a)), clamps, trackers join, u16 try_from, exact amount_done bins, logged create_empty_files failures, invalid modes rejected without assert. GR c30_tor_regress 8 tests (all fail before, incl. SIGSEGV/SIGABRT). DEV torrent.582-589, completion.021, torrent_ctor.105. tests/completion_test.rs call sites adapted (same assertions).
- BUG-10 rest (D-3621): verify_state_ written on the session thread (post_verify_state via run_for_torrent, FIFO with on_piece_checked). GR SessionTest_c30Bug10VerifyStateIsWrittenOnSessionThread. BUG-10 now fully closed.
- Gate (D-3600): G0 ci-C30.log 1101/0/12 (port 1089), unsafe 3563 -> 3589 (session.rs +7 accepted, new test files +22; torrent.rs -2, completion.rs -1); GS 11 PASS; GRPC = TB25; GA smoke PASS, bug10 groups clean under ASan (LSan exits are pre-existing). No docker-ci.

Next:
- BUG-16b deferred: rpcimpl.rs:4078 still calls the &mut setDefaultTrackers wrapper (track B holds rpcimpl.rs); initImpl owned-settings + channel form not done.
- BUG-12: tr_torrentAmountFinished keeps pointer+int signature (BUG-13 owns it).
- schedule-2 step 3 for track C: RW-11 F (cache.rs) — cache.rs is now held by track B's cell (OWNER message): check inflight-B first.

Gotchas:
- A gate worker's failed plain `asan.sh smoke` (empty upstream/ in worktree) overwrote tracked ci-logs/asan-p4.log in the worktree, blocking the rebase; restored with git restore. Brief gate workers to use the docker form with $MAIN/upstream mounted from the start.
- Gate logs copied into the branch also sit untracked in $MAIN/ci-logs and block the ff merge on `port`: verify byte-identical, remove the untracked copies one path each, then merge.
- Main checkout `git status` fails on the upstream submodule ("bad object HEAD"): use --ignore-submodules=all.
- rpc-diff.sh header git_head shows the main checkout's head, not the tree under test.
