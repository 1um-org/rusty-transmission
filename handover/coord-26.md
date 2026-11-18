# COORD 26 handover (track C, cell C26) — wave closed

State: cell C26 integrated on `port` by fast-forward 9db9481b -> 4cfad0f0 under the port lock (released). D- block D-3200..D-3299: used D-3200..D-3202, D-3210..D-3212, D-3220..D-3222, D-3230..D-3231 (next free D-3203). Unit docs and fixer notes: docs/audit/batches/C26/*.md. Toolkit target/sched/c26-toolkit.md (on top of c24-toolkit.md); gate brief target/sched/c26-gates.md. target/sched/inflight-C.txt cleared. Branches C26, C26-{SES,PEER,CACHE} and their worktrees left (sources only; all build dirs deleted).

Done (each unit its own commits + records):
- BUG-15a (D-3210): Send-bound session-thread queue, SessionPtr, pex/peer-port settings under the session lock, pre-checks inside closures, web proxy/bind snapshot (NW-B3), is_idle takes tasks_mutex_ (UB-web-002), daemon report_status on the session thread. GR bug15a_regress (3) + compile_fail doctest on tr_session_thread::queue. DEV session.602/.603, daemon.253, web.027/.028.
- BUG-40 (D-3211): tasks with no easy handle complete at once (status 0, did_connect false); null curl_multi_init fails all queued tasks. GR bug40_unparsable_url_completes_at_once_with_status_0.
- BUG-54 (D-3212): defect, upstream too (UB-session-553): WebMediator::now() read the cached tr_time(), frozen once closeImplPart1 drops now_timer_, so the 10 s web deadline never came. now() uses the wall clock. GR SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker (15.55 s -> 10.05 s). Docker case (d): ~16 s -> 10.9 s. docs/phase6/shutdown-timing.md §3 answered. Separate from D-3301 (UPnP close deadlock).
- BUG-07 PARTIAL (D-3220): saturating window (UB-bandwidth-001), full-chain cycle check (UB-bandwidth-002), &self allocate/notify, phase4_regress scoped threads. GR bug07_regress (3).
- BUG-43b utils_ev (D-3221): EvOwned::new/reset unsafe fn, safe clear(). GR compile_fail doctest.
- BUG-38 deferred hunks (D-3222): announcer_udp, peer_socket, peer_io, webseed, verify on the slice APIs; raw tr_sys_file_read_at removed. GR compile_fail doctest + bug38b_regress. BUG-38c (D-3230): tr_ioRead/tr_ioWrite take slices; GR bug38c_regress (type-level).
- UNS-13c (D-3231): cache takes &tr_torrents per call, read_block_slice/write_block_in, watchdir local copy + set_retry_duration, watchdir_inotify io::Error; disk tests on std fs.
- Gates (D-3202): G0 ci-C26b.log 1081/0/12, after rebase on port d2c469a1 ci-C26c.log 1082/0/12, unsafe 3618 -> 3571; GPe/GK = C24b; GS 19 PASS; GRPC = A22; GW 0 failures; GA smoke PASS; GM buffer_test clean, p6_bandwidth_tests 2 UB rows unchanged. No docker-ci.

Next (deferred, all need BUG-31's files or later units):
- BUG-07 Arc/Weak owner tree: peer_mgr.rs:4242, :6659 pass `*mut tr_bandwidth`; owners torrent.rs/session.rs/peer_io.rs/webseed.rs. GM p6_bandwidth_tests stays UB until then.
- BUG-38 in peer_msgs.rs (BUG-31 holds it): callers at 2288, 2300, 3492, 3895, 3917, 4140-4145; then make tr_buffer add/reserve_space/data/to_buf unsafe or drop them. announcer_udp raw sendto/maybe_send_request/handle_message signatures.
- UNS-13c rest: cache raw write_block/read_block + stored torrents_ pointer (callers peer_msgs.rs:4003, :4536, webseed.rs:1011); safe fixture accessors need tests/test_fixtures.rs (BUG-31); move_test, watchdir_test, rename_test rest, copy/remove tests.
- BUG-15a rest: settings getters allowsUTP/useIncompleteDir/shouldPauseAddedTorrents read settings_ unlocked; SESSION-B13 lock_unlock unlock_raw (conc.rs rewrite). New lock order: session lock, then tasks_mutex_.
- GA: asan.sh test reports an unallowed leak in the gtest shim TestInfo box (bug01_doomed_swarm_tests::CountingAlloc frame) for any test group: add to asan-allow.txt or fix the shim (HK).

Gotchas:
- Parallel parts on the same files (session.rs, torrent.rs, peer_io.rs, ...) in different hunks assembled by cherry-pick with only record-file and tests/mod.rs conflicts (D-3201). Every rebase over DECISIONS.md re-inserted D-2800/D-2801 duplicates: grep `^- D-` for dups after each rebase.
- Paperwork workers must be allowed to add `// [deviation: id]` anchor comments, or devcheck fails (c-anchor).
- count-unsafe: a `// SAFETY:` above `let p = SessionPtr::new(..)` does not count for the `unsafe` on the next line.
- Gate scripts need a copy root with upstream/ (worktree upstream/ is empty); gate workers made target/c26w3root (deleted).
- The SES fixer used `git stash push`/`pop` once (shared stash list); it restored its own tree, but stash use is to be avoided.
