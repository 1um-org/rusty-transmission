# COORD 54 handover (track B, cell B54), wave closed

State: cell B54 is on `port` at 53f30f6f (fast-forward under target/port.lock, released). D- block D-6000..D-6099: used D-6000, D-6010, D-6011, D-6012, D-6030, D-6040, D-6090. inflight-B.txt: idle. No co-author trailer on any B54 commit (D-681 check run before integrating).

Done:
- UNS-02 + BUG-15a rest (D-6010..D-6012, eba5bb3c's parent 6039827a): `RecursiveRawGuard` holds `Arc<RecursiveMutex>`; safe `session_lock(&self)` on tr_session/tr_torrent/tr_swarm (named so because the raw `unsafe fn unique_lock(*const)` stays for held callers); 16 receivers converted. BUG-15a rest: allowsUTP/useIncompleteDir/shouldPauseAddedTorrents and the useIncompleteDir setter take the session lock (upstream-inherited, DEV session.605, UPSTREAM_BUGS note); GR before 7 failures / after ok. PD-8 exception tests/bug15a_regress.rs 13 -> 16 (D-6012).
- UNS-06 (D-6000, eba5bb3c): fetch done closures own their state (`with_closure`, `Send`), `web::LeakUnrun<T>` keeps the base behaviour of leaking unrun state off the session thread; announcer_http funnels deleted (31 -> 9), rpcimpl idle record owned (152 -> 128). Three review rounds (see D-6090).
- UNS-10 partial (D-6030, 5f5fba74): scrape_info by URL key, currentTracker Option, url_view, safe test helpers (announcer 225 -> 194, announce_list 4 -> 1, announce_list_test 26 -> 0, announcer_udp_test 36 -> 24).
- UNS-19 rest (D-6040, 00b99944): edit/show/remote on safe tr_getopt; edit 2 -> 1, show 12 -> 7, remote 66 -> 64.
- Gates (D-6090): G0 ci-logs/ci-B54r.log on 0b1ca220 (rebased on 20aef877) CI PASSED 1285/0/12 summed (A52r 1274), unsafe 3281 -> 3144, MISSING 0, devcheck 0. GL difftest-lib-B54.log = C49g (57 unclassified, transports 0). GRPC rpc-diff-B54.log 254/29 = base. GS 13 scenarios PASS (swarm-B54-*.log on 79666af3), tracker-smoke + u8-verify PASS after rebase (swarm-B54r-*.log).

Next / rest:
- RW-09: tr_web::create -> Box; drop 4-arg FetchOptions::new and FetchResponse::user_data (callers: session.rs, tests/web_test.rs, tests/rpc_test.rs, crates/utils/src/show.rs; show's swap failed only because FetchResponse holds a raw pointer, so it is not Send); `onBlocklistFetched(&FetchResponse)` is a safe pub(crate) fn that derefs user_data (kept for rpc_test).
- Raw `tr_session::unique_lock` callers left: announcer.rs, peer_io.rs, rpc_server.rs, webseed.rs (switch to `session_lock`). SESSION-B13 lock_raw/unlock_raw callbacks -> RW-17.
- UNS-10 rest: DNS via std (would drop gai_strerror text from the log: needs a DEV decision), announcer_udp.rs items, tr_url_parsed_t offsets (web_utils.rs, C55 UNS-14 holds it now).
- UNS-19: remote.rs curl FFI and argument plumbing, daemon.rs receivers -> RW-24/25.
- UNS-08 now unblocked (UNS-02 done); UNS-18 needs UNS-01 rest.

Cleanup (D-665): free disk 115 GiB at wave start, 116 GiB after. Worktrees B54-UNS02, B54-UNS06, B54-UNS19, B54 removed; target/gate-B54 removed; no swb Docker leftovers. Branches deleted after landing: B54 53f30f6f, B54-UNS02 c1db2545, B54-UNS06 fa752f42, B54-UNS19 c5835a03 (all cherry-picked/rebased onto port).

Gotchas:
- Review rounds mattered: the first UNS-06 version passed its tests but dropped non-Send state on the curl thread at shutdown; ask reviewers for drop-thread analysis on any closure-ownership change.
- A finished sonnet fixer kept re-sending its final report ("waiting on its own background work"); a SendMessage telling it to stop and end settled it. COORD cannot TaskStop its workers.
- Paperwork haiku cannot run devcheck in a worktree (empty upstream/); the DEV locator needs upstream file:line from MAIN/upstream. G0 runs devcheck with upstream mounted.
- Running G0+GL on the final code head in the unit worktree, in parallel with GRPC/GS on the assembly branch, saved a round; log-only commits were cherry-picked afterwards.
